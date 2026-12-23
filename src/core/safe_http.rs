//! SSRF-safe HTTP(S) fetch used by `media_url` downloads.
//!
//! Destinations are limited to public Internet addresses. Each hop resolves DNS,
//! rejects blocked ranges, pins the TCP connection to a validated IP (so a later
//! lookup cannot rebind to an internal address), and re-validates every redirect.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};
use std::time::{Duration, Instant};

use async_trait::async_trait;
use bytes::{Bytes, BytesMut};
use futures::StreamExt;
use thiserror::Error;
use url::{Host, Url};

const MAX_REDIRECTS: usize = 10;

#[derive(Debug, Error)]
pub enum SafeHttpError {
    #[error("{0}")]
    InvalidUrl(String),
    #[error("{0}")]
    Blocked(String),
    #[error("{0}")]
    Download(String),
    #[error("media_url returned HTTP {0}")]
    HttpStatus(u16),
    #[error("media_url payload exceeds max size of {0} bytes")]
    TooLarge(usize),
}

#[derive(Debug, Clone)]
pub struct FetchedHttp {
    pub bytes: Bytes,
    pub content_type: Option<String>,
    pub final_url: Url,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum DestinationPolicy {
    PublicInternet,
    #[cfg(test)]
    AllowLoopback,
}

#[async_trait]
trait DnsResolve: Send + Sync {
    async fn lookup(&self, host: &str, port: u16) -> Result<Vec<SocketAddr>, SafeHttpError>;
}

struct SystemDns;

#[async_trait]
impl DnsResolve for SystemDns {
    async fn lookup(&self, host: &str, port: u16) -> Result<Vec<SocketAddr>, SafeHttpError> {
        let addrs: Vec<SocketAddr> = tokio::net::lookup_host((host, port))
            .await
            .map_err(|e| SafeHttpError::Download(format!("DNS resolution failed: {e}")))?
            .collect();
        if addrs.is_empty() {
            return Err(SafeHttpError::Download(
                "DNS resolution returned no addresses".into(),
            ));
        }
        Ok(addrs)
    }
}

/// Download `raw_url` with SSRF checks, a total timeout, and a byte cap.
pub async fn fetch_public_url(
    raw_url: &str,
    timeout: Duration,
    max_bytes: usize,
) -> Result<FetchedHttp, SafeHttpError> {
    fetch_with_policy(
        raw_url,
        timeout,
        max_bytes,
        DestinationPolicy::PublicInternet,
        &SystemDns,
    )
    .await
}

async fn fetch_with_policy(
    raw_url: &str,
    timeout: Duration,
    max_bytes: usize,
    policy: DestinationPolicy,
    dns: &dyn DnsResolve,
) -> Result<FetchedHttp, SafeHttpError> {
    let deadline = Instant::now() + timeout;
    let mut current = parse_http_url(raw_url)?;

    for hop in 0..=MAX_REDIRECTS {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err(SafeHttpError::Download(
                "failed to download media_url: timed out".into(),
            ));
        }

        let pinned = resolve_and_validate(&current, policy, dns).await?;
        let client = build_pinned_client(&current, pinned, remaining)?;
        let resp =
            client.get(current.clone()).send().await.map_err(|e| {
                SafeHttpError::Download(format!("failed to download media_url: {e}"))
            })?;

        if resp.status().is_redirection() {
            if hop == MAX_REDIRECTS {
                return Err(SafeHttpError::Download(
                    "media_url exceeded redirect limit".into(),
                ));
            }
            let location = resp
                .headers()
                .get(reqwest::header::LOCATION)
                .and_then(|v| v.to_str().ok())
                .ok_or_else(|| {
                    SafeHttpError::Download("media_url redirect missing Location".into())
                })?;
            current = current.join(location).map_err(|e| {
                SafeHttpError::InvalidUrl(format!("invalid media_url redirect: {e}"))
            })?;
            current = parse_http_url(current.as_str())?;
            continue;
        }

        if !resp.status().is_success() {
            return Err(SafeHttpError::HttpStatus(resp.status().as_u16()));
        }

        if let Some(len) = resp.content_length()
            && len as usize > max_bytes
        {
            return Err(SafeHttpError::TooLarge(max_bytes));
        }

        let content_type = resp
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .map(|s| s.split(';').next().unwrap_or(s).trim().to_string())
            .filter(|s| !s.is_empty());

        let bytes = read_body_capped(resp, max_bytes).await?;
        return Ok(FetchedHttp {
            bytes,
            content_type,
            final_url: current,
        });
    }

    Err(SafeHttpError::Download(
        "media_url exceeded redirect limit".into(),
    ))
}

fn parse_http_url(raw: &str) -> Result<Url, SafeHttpError> {
    let parsed = Url::parse(raw.trim())
        .map_err(|e| SafeHttpError::InvalidUrl(format!("invalid media_url: {e}")))?;
    if !matches!(parsed.scheme(), "http" | "https") {
        return Err(SafeHttpError::InvalidUrl(
            "media_url must use http:// or https://".into(),
        ));
    }
    if parsed.host().is_none() {
        return Err(SafeHttpError::InvalidUrl(
            "media_url must include a host".into(),
        ));
    }
    Ok(parsed)
}

async fn resolve_and_validate(
    url: &Url,
    policy: DestinationPolicy,
    dns: &dyn DnsResolve,
) -> Result<SocketAddr, SafeHttpError> {
    let port = url.port_or_known_default().ok_or_else(|| {
        SafeHttpError::InvalidUrl("media_url must use http:// or https://".into())
    })?;

    let addrs = match url.host() {
        Some(Host::Ipv4(ip)) => vec![SocketAddr::new(IpAddr::V4(ip), port)],
        Some(Host::Ipv6(ip)) => vec![SocketAddr::new(IpAddr::V6(ip), port)],
        Some(Host::Domain(host)) => dns.lookup(host, port).await?,
        None => {
            return Err(SafeHttpError::InvalidUrl(
                "media_url must include a host".into(),
            ));
        }
    };

    if addrs.is_empty() {
        return Err(SafeHttpError::Download(
            "DNS resolution returned no addresses".into(),
        ));
    }

    for addr in &addrs {
        if !destination_allowed(addr.ip(), policy) {
            return Err(SafeHttpError::Blocked(
                "media_url destination is not a public Internet address".into(),
            ));
        }
    }

    Ok(addrs[0])
}

fn build_pinned_client(
    url: &Url,
    pinned: SocketAddr,
    timeout: Duration,
) -> Result<reqwest::Client, SafeHttpError> {
    let mut builder = reqwest::Client::builder()
        .timeout(timeout)
        .redirect(reqwest::redirect::Policy::none())
        .no_proxy();

    if let Some(Host::Domain(host)) = url.host() {
        builder = builder.resolve(host, pinned);
    }

    builder
        .build()
        .map_err(|e| SafeHttpError::Download(format!("http client error: {e}")))
}

async fn read_body_capped(
    resp: reqwest::Response,
    max_bytes: usize,
) -> Result<Bytes, SafeHttpError> {
    let mut stream = resp.bytes_stream();
    let mut buf = BytesMut::new();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk
            .map_err(|e| SafeHttpError::Download(format!("failed to read media_url body: {e}")))?;
        if buf.len().saturating_add(chunk.len()) > max_bytes {
            return Err(SafeHttpError::TooLarge(max_bytes));
        }
        buf.extend_from_slice(&chunk);
    }
    Ok(buf.freeze())
}

fn destination_allowed(ip: IpAddr, policy: DestinationPolicy) -> bool {
    if !is_blocked_ip(ip) {
        return true;
    }
    #[cfg(test)]
    if policy == DestinationPolicy::AllowLoopback && is_loopback_ip(ip) {
        return true;
    }
    let _ = policy;
    false
}

#[cfg(test)]
fn is_loopback_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => v4.is_loopback(),
        IpAddr::V6(v6) => v6.is_loopback() || ipv4_embedded(v6).is_some_and(|v4| v4.is_loopback()),
    }
}

pub fn is_blocked_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => is_blocked_ipv4(v4),
        IpAddr::V6(v6) => is_blocked_ipv6(v6),
    }
}

fn is_blocked_ipv4(ip: Ipv4Addr) -> bool {
    let octets = ip.octets();
    ip.is_loopback()
        || ip.is_private()
        || ip.is_link_local()
        || ip.is_unspecified()
        || ip.is_broadcast()
        || octets[0] == 0
        || is_cgnat(octets)
}

fn is_cgnat(octets: [u8; 4]) -> bool {
    octets[0] == 100 && (64..=127).contains(&octets[1])
}

fn is_blocked_ipv6(ip: Ipv6Addr) -> bool {
    if let Some(mapped) = ipv4_embedded(ip) {
        return is_blocked_ipv4(mapped);
    }
    ip.is_loopback() || ip.is_unspecified() || ip.is_unique_local() || ip.is_unicast_link_local()
}

fn ipv4_embedded(ip: Ipv6Addr) -> Option<Ipv4Addr> {
    if let Some(mapped) = ip.to_ipv4_mapped() {
        return Some(mapped);
    }
    let segments = ip.segments();
    if segments[..6] == [0, 0, 0, 0, 0, 0] {
        Some(Ipv4Addr::new(
            (segments[6] >> 8) as u8,
            (segments[6] & 0xff) as u8,
            (segments[7] >> 8) as u8,
            (segments[7] & 0xff) as u8,
        ))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use axum::Router;
    use axum::extract::State;
    use axum::http::header;
    use axum::response::{IntoResponse, Redirect, Response};
    use axum::routing::get;
    use tokio::net::TcpListener;

    struct StaticDns {
        addrs: Vec<SocketAddr>,
        lookups: AtomicUsize,
    }

    #[async_trait]
    impl DnsResolve for StaticDns {
        async fn lookup(&self, _host: &str, _port: u16) -> Result<Vec<SocketAddr>, SafeHttpError> {
            self.lookups.fetch_add(1, Ordering::SeqCst);
            Ok(self.addrs.clone())
        }
    }

    struct RebindDns {
        first: SocketAddr,
        later: SocketAddr,
        lookups: AtomicUsize,
    }

    #[async_trait]
    impl DnsResolve for RebindDns {
        async fn lookup(&self, _host: &str, _port: u16) -> Result<Vec<SocketAddr>, SafeHttpError> {
            let n = self.lookups.fetch_add(1, Ordering::SeqCst);
            if n == 0 {
                Ok(vec![self.first])
            } else {
                Ok(vec![self.later])
            }
        }
    }

    fn v4(s: &str) -> IpAddr {
        IpAddr::V4(s.parse().unwrap())
    }

    fn v6(s: &str) -> IpAddr {
        IpAddr::V6(s.parse().unwrap())
    }

    #[test]
    fn blocks_loopback_private_link_local_cgnat_and_unspecified() {
        for ip in [
            "127.0.0.1",
            "127.1.2.3",
            "10.0.0.1",
            "172.16.0.1",
            "172.31.255.255",
            "192.168.1.1",
            "169.254.0.1",
            "169.254.169.254",
            "100.64.0.1",
            "100.127.255.255",
            "0.0.0.0",
            "0.1.2.3",
        ] {
            assert!(is_blocked_ip(v4(ip)), "{ip} should be blocked");
        }
        for ip in ["::1", "fc00::1", "fd12:3456:789a::1", "fe80::1", "::"] {
            assert!(is_blocked_ip(v6(ip)), "{ip} should be blocked");
        }
        assert!(is_blocked_ip(v6("::ffff:127.0.0.1")));
        assert!(is_blocked_ip(v6("::ffff:169.254.169.254")));
        assert!(is_blocked_ip(v6("::ffff:10.0.0.1")));
        assert!(is_blocked_ip(v6("::127.0.0.1")));
    }

    #[test]
    fn allows_public_unicast_addresses() {
        for ip in [
            "1.1.1.1",
            "8.8.8.8",
            "100.63.255.255",
            "100.128.0.1",
            "9.9.9.9",
        ] {
            assert!(!is_blocked_ip(v4(ip)), "{ip} should be allowed");
        }
        assert!(!is_blocked_ip(v6("2001:4860:4860::8888")));
        assert!(!is_blocked_ip(v6("::ffff:8.8.8.8")));
    }

    #[test]
    fn rejects_non_http_schemes_and_missing_hosts() {
        let err = parse_http_url("file:///etc/passwd").unwrap_err();
        assert!(matches!(err, SafeHttpError::InvalidUrl(_)));
        let err = parse_http_url("ftp://example.com/a").unwrap_err();
        assert!(matches!(err, SafeHttpError::InvalidUrl(_)));
        let err = parse_http_url("http://").unwrap_err();
        assert!(matches!(err, SafeHttpError::InvalidUrl(_)));
    }

    #[tokio::test]
    async fn rejects_literal_blocked_destinations() {
        for url in [
            "http://127.0.0.1/secret",
            "http://[::1]/secret",
            "http://169.254.169.254/latest/meta-data/",
            "http://10.0.0.8/file",
            "http://192.168.0.10/file",
            "http://172.16.5.5/file",
            "http://100.64.1.2/file",
            "http://0.0.0.0/file",
            "http://[fc00::1]/file",
            "http://[fe80::1]/file",
            "http://localhost/file",
        ] {
            let err = fetch_public_url(url, Duration::from_secs(2), 1024)
                .await
                .unwrap_err();
            assert!(
                matches!(err, SafeHttpError::Blocked(_)),
                "{url} produced {err:?}"
            );
        }
    }

    #[tokio::test]
    async fn rejects_hostname_that_resolves_to_loopback() {
        let dns = StaticDns {
            addrs: vec!["127.0.0.1:80".parse().unwrap()],
            lookups: AtomicUsize::new(0),
        };
        let err = fetch_with_policy(
            "http://media.example/file.bin",
            Duration::from_secs(2),
            1024,
            DestinationPolicy::PublicInternet,
            &dns,
        )
        .await
        .unwrap_err();
        assert!(matches!(err, SafeHttpError::Blocked(_)));
        assert_eq!(dns.lookups.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn rejects_mixed_dns_answers_when_any_address_is_blocked() {
        let dns = StaticDns {
            addrs: vec![
                "1.1.1.1:80".parse().unwrap(),
                "127.0.0.1:80".parse().unwrap(),
            ],
            lookups: AtomicUsize::new(0),
        };
        let err = fetch_with_policy(
            "http://mixed.example/file.bin",
            Duration::from_secs(2),
            1024,
            DestinationPolicy::PublicInternet,
            &dns,
        )
        .await
        .unwrap_err();
        assert!(matches!(err, SafeHttpError::Blocked(_)));
    }

    async fn spawn_router(app: Router) -> SocketAddr {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        addr
    }

    #[tokio::test]
    async fn downloads_body_and_enforces_size_limit() {
        let app = Router::new().route(
            "/ok.bin",
            get(|| async {
                (
                    [(header::CONTENT_TYPE, "application/octet-stream")],
                    "abcdef",
                )
            }),
        );
        let addr = spawn_router(app).await;
        let url = format!("http://{addr}/ok.bin");

        let fetched = fetch_with_policy(
            &url,
            Duration::from_secs(2),
            16,
            DestinationPolicy::AllowLoopback,
            &SystemDns,
        )
        .await
        .unwrap();
        assert_eq!(&fetched.bytes[..], b"abcdef");
        assert_eq!(
            fetched.content_type.as_deref(),
            Some("application/octet-stream")
        );

        let err = fetch_with_policy(
            &url,
            Duration::from_secs(2),
            3,
            DestinationPolicy::AllowLoopback,
            &SystemDns,
        )
        .await
        .unwrap_err();
        assert!(matches!(err, SafeHttpError::TooLarge(3)));
    }

    #[tokio::test]
    async fn follows_redirects_and_revalidates_each_hop() {
        let app = Router::new()
            .route(
                "/start",
                get(|| async { Redirect::temporary("/final.bin") }),
            )
            .route("/final.bin", get(|| async { "redirected" }));
        let addr = spawn_router(app).await;
        let url = format!("http://{addr}/start");

        let fetched = fetch_with_policy(
            &url,
            Duration::from_secs(2),
            1024,
            DestinationPolicy::AllowLoopback,
            &SystemDns,
        )
        .await
        .unwrap();
        assert_eq!(&fetched.bytes[..], b"redirected");
        assert!(fetched.final_url.path().ends_with("/final.bin"));
    }

    #[tokio::test]
    async fn rejects_redirect_to_blocked_literal_ip() {
        let app = Router::new().route(
            "/start",
            get(|| async { Redirect::temporary("http://169.254.169.254/latest/meta-data/") }),
        );
        let addr = spawn_router(app).await;
        let url = format!("http://{addr}/start");

        let err = fetch_with_policy(
            &url,
            Duration::from_secs(2),
            1024,
            DestinationPolicy::AllowLoopback,
            &SystemDns,
        )
        .await
        .unwrap_err();
        assert!(matches!(err, SafeHttpError::Blocked(_)));
    }

    #[derive(Clone)]
    struct SlowState;

    async fn slow_handler(State(_): State<SlowState>) -> Response {
        tokio::time::sleep(Duration::from_secs(2)).await;
        "late".into_response()
    }

    #[tokio::test]
    async fn enforces_timeout() {
        let app = Router::new()
            .route("/slow", get(slow_handler))
            .with_state(SlowState);
        let addr = spawn_router(app).await;
        let url = format!("http://{addr}/slow");
        let err = fetch_with_policy(
            &url,
            Duration::from_millis(200),
            1024,
            DestinationPolicy::AllowLoopback,
            &SystemDns,
        )
        .await
        .unwrap_err();
        assert!(matches!(err, SafeHttpError::Download(_)));
    }

    #[tokio::test]
    async fn pins_first_dns_answer_against_rebinding() {
        let hits = Arc::new(AtomicUsize::new(0));
        let hits_clone = hits.clone();
        let app = Router::new().route(
            "/pin.bin",
            get(move || {
                let hits = hits_clone.clone();
                async move {
                    hits.fetch_add(1, Ordering::SeqCst);
                    "pinned"
                }
            }),
        );
        let addr = spawn_router(app).await;
        let dns = RebindDns {
            first: addr,
            later: "127.0.0.1:9".parse().unwrap(),
            lookups: AtomicUsize::new(0),
        };

        let url = format!("http://rebind.test:{}/pin.bin", addr.port());
        let fetched = fetch_with_policy(
            &url,
            Duration::from_secs(2),
            1024,
            DestinationPolicy::AllowLoopback,
            &dns,
        )
        .await
        .unwrap();
        assert_eq!(&fetched.bytes[..], b"pinned");
        assert_eq!(dns.lookups.load(Ordering::SeqCst), 1);
        assert_eq!(hits.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn public_policy_blocks_loopback_http_server() {
        let app = Router::new().route("/secret", get(|| async { "nope" }));
        let addr = spawn_router(app).await;
        let url = format!("http://{addr}/secret");
        let err = fetch_public_url(&url, Duration::from_secs(2), 1024)
            .await
            .unwrap_err();
        assert!(matches!(err, SafeHttpError::Blocked(_)));
    }
}
