#!/usr/bin/env python3
"""Live end-to-end validation of every REST endpoint and MCP tool against a
connected Softagon Relay session. Sends messages ONLY to the session's own
number (self chat).

Usage: RELAY_URL=http://127.0.0.1:8080 MCP_URL=http://127.0.0.1:8091/mcp \
       RELAY_API_KEY=... SESSION_ID=sess_... python3 scripts/e2e-live.py
"""
import base64, json, os, sys, time, urllib.parse, urllib.request, urllib.error

BASE = os.environ.get("RELAY_URL", "http://127.0.0.1:8080")
MCP = os.environ.get("MCP_URL", "http://127.0.0.1:8091/mcp")
KEY = os.environ["RELAY_API_KEY"]
SID = os.environ["SESSION_ID"]
RESULTS = []

PNG = base64.b64encode(bytes.fromhex(
    "89504e470d0a1a0a0000000d49484452000000010000000108060000001f15c489"
    "0000000d49444154789c6360f8cfc0f01f0005000201a5f645400000000049454e44ae426082")).decode()


def http(method, path, body=None, auth=True, base=None, raw=False, headers=None):
    req = urllib.request.Request((base or BASE) + path, method=method)
    for k, v in (headers or {}).items():
        req.add_header(k, v)
    if auth:
        req.add_header("Authorization", f"Bearer {KEY}")
    data = None
    if body is not None:
        data = json.dumps(body).encode()
        req.add_header("Content-Type", "application/json")
    try:
        with urllib.request.urlopen(req, data, timeout=90) as r:
            b = r.read()
            return r.status, (b if raw else (json.loads(b) if b and b[:1] in b"{[" else b.decode(errors="replace")))
    except urllib.error.HTTPError as e:
        b = e.read()
        try:
            return e.code, json.loads(b)
        except Exception:
            return e.code, b.decode(errors="replace")


def check(name, ok, detail=""):
    RESULTS.append((name, ok, detail))
    print(("PASS " if ok else "FAIL ") + name + ((" :: " + str(detail)[:200]) if (detail and not ok) else ""))


def rest(name, method, path, body=None, expect=(200, 201, 202, 204), **kw):
    s, r = http(method, path, body, **kw)
    check("REST " + name, s in expect, f"{s} {r}")
    return s, r


# ---- MCP over Streamable HTTP ----
_mcp = {"sid": None, "id": 0}


def mcp_rpc(method, params=None, notify=False):
    _mcp["id"] += 1
    msg = {"jsonrpc": "2.0", "method": method}
    if params is not None:
        msg["params"] = params
    if not notify:
        msg["id"] = _mcp["id"]
    req = urllib.request.Request(MCP, method="POST", data=json.dumps(msg).encode())
    req.add_header("Authorization", f"Bearer {KEY}")
    req.add_header("Content-Type", "application/json")
    req.add_header("Accept", "application/json, text/event-stream")
    if _mcp["sid"]:
        req.add_header("Mcp-Session-Id", _mcp["sid"])
    with urllib.request.urlopen(req, timeout=120) as r:
        sid = r.headers.get("Mcp-Session-Id")
        if sid:
            _mcp["sid"] = sid
        body = r.read().decode()
    if notify or not body.strip():
        return None
    if "data:" in body:
        for line in body.splitlines():
            if line.startswith("data:") and line[5:].strip():
                return json.loads(line[5:])
    return json.loads(body)


def mcp_call(name, args=None):
    try:
        r = mcp_rpc("tools/call", {"name": name, "arguments": args or {}})
    except Exception as e:  # noqa
        return False, str(e)
    res = r.get("result") or {}
    text = "".join(c.get("text", "") for c in res.get("content", []))
    return (not res.get("isError") and "error" not in r), text


def mcp(name, args=None, expect_ok=True):
    ok, text = mcp_call(name, args)
    check(f"MCP {name}", ok == expect_ok, text)
    try:
        return json.loads(text)
    except Exception:
        return text


def main():
    me = None
    # ---------- health / meta ----------
    s, h = http("GET", "/v1/health", auth=False)
    check("REST health", s == 200 and h.get("status") == "ok", h)
    print("version:", h.get("version"))
    s, m = http("GET", "/v1/metrics")
    check("REST metrics", s == 200 and "softagon_relay_messages_total" in str(m))
    check("REST auth enforced", http("GET", "/v1/sessions", auth=False)[0] == 401)
    check("console /", http("GET", "/console/", auth=False, raw=True)[0] == 200)
    check("console /mcp", http("GET", "/console/mcp", auth=False, raw=True)[0] == 200)
    check("openapi docs", http("GET", "/docs", auth=False, raw=True)[0] in (200, 301, 302, 307, 308, 401))

    # ---------- sessions ----------
    s, lst = rest("list sessions", "GET", "/v1/sessions")
    s, sess = rest("get session", "GET", f"/v1/sessions/{SID}")
    check("session connected", isinstance(sess, dict) and sess.get("status") == "connected", sess)
    me = (sess.get("phone_number") or "")
    s, st = rest("session status", "GET", f"/v1/sessions/{SID}/status")
    rest("qr (connected → no qr)", "GET", f"/v1/sessions/{SID}/qr", expect=(200, 404, 409))
    rest("pair-link", "POST", f"/v1/sessions/{SID}/pair-link", {}, expect=(200, 201, 409))
    rest("pair-code on connected → conflict", "POST", f"/v1/sessions/{SID}/pair-code", {"phone_number": me}, expect=(400, 409))
    rest("webhooks list", "GET", "/v1/webhooks")
    s, wh = rest("webhook create", "POST", "/v1/webhooks",
                 {"url": "http://127.0.0.1:9/hook", "events": ["message.received"], "secret": "e2e-secret-12345678"},
                 expect=(200, 201))
    if isinstance(wh, dict) and wh.get("id"):
        rest("webhook get", "GET", f"/v1/webhooks/{wh['id']}")
        rest("webhook delete", "DELETE", f"/v1/webhooks/{wh['id']}", expect=(200, 204))

    # ---------- messaging (self chat only) ----------
    tag = f"e2e-{int(time.time())}"
    s, t1 = rest("send text", "POST", f"/v1/sessions/{SID}/messages/text", {"to": me, "text": f"{tag} texto"})
    ext = (t1.get("external_id") or t1.get("external_message_id")) if isinstance(t1, dict) else None
    check("send text returns external id", bool(ext), t1)
    time.sleep(3)
    hd = {"Idempotency-Key": tag}
    s, t2 = rest("send text idempotent", "POST", f"/v1/sessions/{SID}/messages/text",
                 {"to": me, "text": f"{tag} idem"}, headers=hd)
    s, t3 = rest("send text idempotent replay", "POST", f"/v1/sessions/{SID}/messages/text",
                 {"to": me, "text": f"{tag} idem"}, headers=hd)
    check("idempotency returns same record", isinstance(t2, dict) and isinstance(t3, dict) and t2.get("id") == t3.get("id"), (t2, t3))
    rest("send text reply", "POST", f"/v1/sessions/{SID}/messages/text",
         {"to": me, "text": f"{tag} reply", "reply_to_message_id": ext or "ABC"})
    rest("send image", "POST", f"/v1/sessions/{SID}/messages/media",
         {"to": me, "media_type": "image", "data_base64": PNG, "mime_type": "image/png", "caption": tag})
    rest("send document", "POST", f"/v1/sessions/{SID}/messages/media",
         {"to": me, "media_type": "document", "data_base64": base64.b64encode(b"hello e2e").decode(),
          "mime_type": "text/plain", "filename": "e2e.txt", "caption": tag})
    rest("send sticker", "POST", f"/v1/sessions/{SID}/messages/media",
         {"to": me, "media_type": "sticker", "data_base64": PNG, "mime_type": "image/webp"})
    rest("send location", "POST", f"/v1/sessions/{SID}/messages/location",
         {"to": me, "latitude": -9.39, "longitude": -40.5, "name": tag, "address": "Petrolina"})
    rest("send contact", "POST", f"/v1/sessions/{SID}/messages/contact",
         {"to": me, "display_name": "E2E Contato", "phone_number": "5587999990001"})
    if ext:
        rest("send reaction", "POST", f"/v1/sessions/{SID}/messages/reaction",
             {"chat_jid": f"{me}@s.whatsapp.net", "message_id": ext, "emoji": "👍", "from_me": True},
             expect=(200, 201, 202, 400))
    rest("chat presence composing", "POST", f"/v1/sessions/{SID}/chats/presence",
         {"chat_jid": f"{me}@s.whatsapp.net", "state": "composing"})
    rest("chat presence paused", "POST", f"/v1/sessions/{SID}/chats/presence",
         {"chat_jid": f"{me}@s.whatsapp.net", "state": "paused"})
    time.sleep(3)

    # edit + revoke on a dedicated message
    s, t4 = rest("send text (to edit)", "POST", f"/v1/sessions/{SID}/messages/text", {"to": me, "text": f"{tag} editme"})
    m4 = t4.get("id") if isinstance(t4, dict) else None
    e4 = (t4.get("external_id") or t4.get("external_message_id")) if isinstance(t4, dict) else None
    time.sleep(3)
    if m4:
        rest("get message", "GET", f"/v1/messages/{m4}")
        rest("get transcription (non-audio)", "GET", f"/v1/messages/{m4}/transcription", expect=(200, 404, 409))
    if e4:
        chq = urllib.parse.quote(f"{me}@s.whatsapp.net")
        rest("edit message", "PATCH", f"/v1/sessions/{SID}/messages/{e4}", {"chat_jid": f"{me}@s.whatsapp.net", "text": f"{tag} edited"}, expect=(200, 202, 204))
        time.sleep(2)
        rest("revoke message", "DELETE", f"/v1/sessions/{SID}/messages/{e4}?chat_jid={chq}", expect=(200, 202, 204))
    rest("mark read", "POST", f"/v1/sessions/{SID}/chats/read", {"chat_jid": f"{me}@s.whatsapp.net"}, expect=(200, 202, 204, 400))

    # ---------- contacts / groups ----------
    rest("contacts list", "GET", f"/v1/sessions/{SID}/contacts?limit=5")
    rest("contact save (PUT)", "PUT", f"/v1/sessions/{SID}/contacts/{me}%40s.whatsapp.net", {"full_name": "Eu Mesmo E2E", "save_on_primary_addressbook": False}, expect=(200, 202, 204, 400, 409))
    rest("contacts sync", "POST", f"/v1/sessions/{SID}/contacts/sync", {}, expect=(200, 202))
    s, chk = rest("contacts check (self)", "POST", f"/v1/sessions/{SID}/contacts/check", {"phones": [me]})
    rest("contacts check (BR 9th digit)", "POST", f"/v1/sessions/{SID}/contacts/check", {"phones": ["5587999990001"]})
    rest("contact resolve", "GET", f"/v1/sessions/{SID}/contacts/{me}%40s.whatsapp.net")
    rest("profile picture", "GET", f"/v1/sessions/{SID}/contacts/{me}%40s.whatsapp.net/profile-picture", expect=(200, 404))
    rest("presence subscribe", "POST", f"/v1/sessions/{SID}/contacts/{me}%40s.whatsapp.net/presence-subscribe", {}, expect=(200, 202, 204))
    s, groups = rest("groups list", "GET", f"/v1/sessions/{SID}/groups")
    gl = groups.get("groups", groups) if isinstance(groups, dict) else groups
    if isinstance(gl, list) and gl:
        g = gl[0]
        check("groups list has participants", len(g.get("participants", [])) > 0 or g.get("participant_count", 0) > 0, g)
        rest("group info", "GET", f"/v1/sessions/{SID}/groups/{g['jid']}")

    # ---------- MCP ----------
    r = mcp_rpc("initialize", {"protocolVersion": "2025-06-18", "capabilities": {},
                                "clientInfo": {"name": "e2e", "version": "1"}})
    check("MCP initialize", bool(r and r.get("result")), r)
    mcp_rpc("notifications/initialized", notify=True)
    tl = mcp_rpc("tools/list")
    tools = [t["name"] for t in tl["result"]["tools"]]
    print("MCP tools:", len(tools))
    check("MCP 30 tools", len(tools) == 30, tools)
    chat = f"{me}@s.whatsapp.net"
    mcp("list_sessions")
    mcp("get_session_status", {"session_id": SID})
    mcp("create_pairing_link", {"session_id": SID})
    mcp("request_pair_code", {"session_id": SID, "phone_number": me}, expect_ok=False)
    mcp("list_chats", {"session_id": SID, "limit": 5})
    mcp("search_messages", {"session_id": SID, "query": tag})
    mcp("get_chat_messages", {"session_id": SID, "chat_jid": chat, "limit": 5})
    mt = mcp("send_text_message", {"session_id": SID, "to": me, "text": f"{tag} mcp"})
    mext = None
    if isinstance(mt, dict):
        mext = mt.get("external_id") or mt.get("external_message_id")
        mmid = mt.get("id") or mt.get("message_id")
        if mmid:
            mcp("get_message_transcription", {"message_id": mmid}, expect_ok=True)
    mcp("send_media_message", {"session_id": SID, "to": me, "media_type": "image", "data_base64": PNG,
                               "mime_type": "image/png", "caption": f"{tag} mcp"})
    mcp("send_location", {"session_id": SID, "to": me, "latitude": -9.4, "longitude": -40.5, "name": tag})
    mcp("send_contact", {"session_id": SID, "to": me, "display_name": "MCP Contato", "phone_number": "5587999990002"})
    if mext:
        mcp("send_reaction", {"session_id": SID, "chat_jid": chat, "message_id": mext, "emoji": "❤️", "from_me": True})
    mcp("send_chat_presence", {"session_id": SID, "chat_jid": chat, "state": "composing"})
    mcp("archive_chat", {"session_id": SID, "chat_jid": chat, "archived": True})
    rest("get chat archive state (archived)", "GET", f"/v1/sessions/{SID}/chats/{chat}/archive")
    mcp("archive_chat", {"session_id": SID, "chat_jid": chat, "archived": False})
    rest("get chat archive state (unarchived)", "GET", f"/v1/sessions/{SID}/chats/{chat}/archive")
    rest("list chats", "GET", f"/v1/sessions/{SID}/chats?limit=5")
    rest("get chat messages", "GET", f"/v1/sessions/{SID}/chats/{chat}/messages?limit=5")
    rest("search messages", "GET", f"/v1/sessions/{SID}/messages/search?q={tag}")
    mcp("subscribe_presence", {"session_id": SID, "jid_or_phone": chat})
    mcp("mark_read", {"session_id": SID, "chat_jid": chat})
    mcp("list_contacts", {"session_id": SID, "limit": 5})
    mcp("get_contact", {"session_id": SID, "jid_or_phone": me})
    mcp("check_whatsapp", {"session_id": SID, "phones": [me]})
    mcp("get_profile_picture", {"session_id": SID, "jid_or_phone": me})
    mcp("sync_contacts", {"session_id": SID})
    mcp("list_groups", {"session_id": SID})
    if isinstance(gl, list) and gl:
        mcp("get_group_info", {"session_id": SID, "group_jid": gl[0]["jid"]})
    mt2 = mcp("send_text_message", {"session_id": SID, "to": me, "text": f"{tag} mcp-edit"})
    time.sleep(3)
    e2 = (mt2.get("external_id") or mt2.get("external_message_id")) if isinstance(mt2, dict) else None
    if e2:
        mcp("edit_message", {"session_id": SID, "chat_jid": chat, "message_id": e2, "text": f"{tag} mcp-edited"})
        time.sleep(2)
        mcp("revoke_message", {"session_id": SID, "chat_jid": chat, "message_id": e2})
    mcp("save_contact", {"session_id": SID, "jid_or_phone": me, "full_name": "Eu Mesmo MCP", "save_on_primary_addressbook": False})
    mcp("delete_session", {"session_id": "sess_does_not_exist", "confirm": True}, expect_ok=False)
    mcp("logout_session", {"session_id": "sess_does_not_exist", "confirm": False}, expect_ok=False)

    # ---------- message store: edits/revokes/acks were ingested from live events ----------
    time.sleep(5)
    msgs = mcp("get_chat_messages", {"session_id": SID, "chat_jid": chat, "limit": 60})
    blob = json.dumps(msgs)
    check("store has e2e messages", tag in blob, blob[:200])
    check("store has edited text", "edited" in blob, blob[:200])
    check("store has location/contact/image types", all(k in blob for k in ("location", "contact", "image")), blob[:200])

    # ---------- throwaway session lifecycle (QR / pair-code / reconnect / logout / delete) ----------
    cs = mcp("create_session", {"name": "e2e-throwaway"})
    tid = (cs.get("id") or cs.get("session_id")) if isinstance(cs, dict) else None
    check("throwaway session created", bool(tid), cs)
    if tid:
        qr = None
        for _ in range(20):
            s_, q = http("GET", f"/v1/sessions/{tid}/qr")
            if s_ == 200 and isinstance(q, dict) and (q.get("code") or q.get("qr")):
                qr = q
                break
            time.sleep(1)
        check("throwaway QR generated (whatsapp-rust 0.8 handshake)", qr is not None)
        s_, svg = http("GET", f"/v1/sessions/{tid}/qr.svg", raw=True)
        check("qr.svg", s_ == 200 and b"<svg" in svg)
        s_, png = http("GET", f"/v1/sessions/{tid}/qr.png", raw=True)
        check("qr.png", s_ == 200 and png[:4] == b"\x89PNG")
        s_, pc = http("POST", f"/v1/sessions/{tid}/pair-code", {"phone_number": "5587999990001"})
        check("pair-code 8 chars", s_ == 200 and len(pc.get("code", "")) == 8, pc)
        s_, rc = http("POST", f"/v1/sessions/{tid}/reconnect", {})
        check("reconnect", s_ in (200, 202), rc)
        time.sleep(4)
        pl = mcp("create_pairing_link", {"session_id": tid})
        mcp("logout_session", {"session_id": tid, "confirm": True}, expect_ok=True)
        mcp("delete_session", {"session_id": tid, "confirm": True}, expect_ok=True)
        s_, gone = http("GET", f"/v1/sessions/{tid}")
        check("throwaway deleted", s_ == 404, gone)
    # save_contact / create_session / reconnect / logout are exercised separately

    bad = [r for r in RESULTS if not r[1]]
    print(f"\n==== {len(RESULTS) - len(bad)}/{len(RESULTS)} passed ====")
    for n, _, d in bad:
        print("FAILED:", n, "::", str(d)[:300])
    sys.exit(1 if bad else 0)


main()
