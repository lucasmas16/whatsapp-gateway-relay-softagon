"""Authenticated file-drop sidecar for Softagon Relay.

Writes receipts and ledger rows under FILES_ROOT. Never logs API keys or file
contents.
"""

from __future__ import annotations

import base64
import csv
import hmac
import logging
import os
import re
from contextlib import asynccontextmanager
from pathlib import Path
from typing import Any
from urllib.parse import quote

import httpx
from fastapi import Depends, FastAPI, Header, HTTPException, Query, Request
from fastapi.responses import JSONResponse
from pydantic import BaseModel, Field

logger = logging.getLogger("file_drop")
logging.basicConfig(level=logging.INFO, format="%(asctime)s %(levelname)s %(message)s")

WINDOWS_INVALID_CHARS = set('<>:"|?*')
WINDOWS_RESERVED_NAMES = {
    "CON",
    "PRN",
    "AUX",
    "NUL",
    *(f"COM{i}" for i in range(1, 10)),
    *(f"LPT{i}" for i in range(1, 10)),
}
MEDIA_ID_RE = re.compile(r"^[A-Za-z0-9._-]{1,128}$")
MAX_FILE_BYTES = int(os.environ.get("MAX_FILE_BYTES", str(50 * 1024 * 1024)))
FILES_ROOT = Path(os.environ.get("FILES_ROOT", "/files")).resolve()
RELAY_BASE_URL = os.environ.get("RELAY_BASE_URL", "http://softagon-relay:8080").rstrip("/")
RELAY_API_KEY = os.environ.get("RELAY_API_KEY", "")
FILE_DROP_API_KEY = os.environ.get("FILE_DROP_API_KEY", "")
FILE_DROP_ACCEPT_RELAY_KEY = os.environ.get("FILE_DROP_ACCEPT_RELAY_KEY", "false")


@asynccontextmanager
async def lifespan(_app: FastAPI):
    _require_api_key()
    logger.info("accepted keys: %s", ", ".join(name for name, _ in _accepted_keys()))
    FILES_ROOT.mkdir(parents=True, exist_ok=True)
    logger.info("file-drop ready root=%s max_bytes=%s", FILES_ROOT, MAX_FILE_BYTES)
    yield


app = FastAPI(
    title="Softagon file-drop",
    docs_url=None,
    redoc_url=None,
    openapi_url=None,
    lifespan=lifespan,
)


class FileWriteRequest(BaseModel):
    path: str
    media_id: str | None = None
    data_base64: str | None = None
    text: str | None = None
    overwrite: bool = False


class LedgerRequest(BaseModel):
    file: str
    row: dict[str, Any] = Field(default_factory=dict)


def _require_api_key() -> str:
    key = RELAY_API_KEY.strip()
    if len(key) < 16:
        raise RuntimeError("RELAY_API_KEY is missing or too short")
    return key


def _accepted_keys() -> list[tuple[str, str]]:
    """Keys callers may use. Without FILE_DROP_API_KEY the relay key keeps working."""
    relay_key = _require_api_key()
    own_key = FILE_DROP_API_KEY.strip()
    if not own_key:
        return [("relay", relay_key)]
    if len(own_key) < 16:
        raise RuntimeError("FILE_DROP_API_KEY is too short")
    if own_key == relay_key:
        raise RuntimeError("FILE_DROP_API_KEY must differ from RELAY_API_KEY")
    keys = [("file-drop", own_key)]
    if FILE_DROP_ACCEPT_RELAY_KEY.strip().lower() in {"1", "true", "yes"}:
        keys.append(("relay", relay_key))
    return keys


def require_bearer(authorization: str | None = Header(default=None)) -> None:
    if not authorization:
        raise HTTPException(status_code=401, detail="missing Authorization Bearer token")
    if not authorization.startswith("Bearer "):
        raise HTTPException(status_code=401, detail="Authorization header must use Bearer scheme")
    provided = authorization[7:].strip().encode("utf-8")
    matched = [
        name
        for name, key in _accepted_keys()
        if hmac.compare_digest(provided, key.encode("utf-8"))
    ]
    if not matched:
        raise HTTPException(status_code=401, detail="invalid API key")
    logger.info("authenticated with key=%s", matched[0])


@app.middleware("http")
async def limit_body_size(request: Request, call_next):
    content_length = request.headers.get("content-length")
    if content_length is not None:
        try:
            length = int(content_length)
        except ValueError:
            return JSONResponse(status_code=400, content={"detail": "invalid Content-Length"})
        # Base64 expands payloads by ~4/3; keep a small JSON overhead margin.
        if length > (MAX_FILE_BYTES * 2) + 65536:
            return JSONResponse(status_code=413, content={"detail": "payload too large"})
    return await call_next(request)


@app.get("/health")
def health() -> dict[str, str]:
    return {"status": "ok"}


def sanitize_relative_path(raw: str) -> Path:
    if raw is None:
        raise HTTPException(status_code=400, detail="path is required")
    value = raw.strip()
    if not value:
        raise HTTPException(status_code=400, detail="path is required")
    if "\x00" in value:
        raise HTTPException(status_code=400, detail="invalid path")
    if value.startswith(("/", "\\")) or re.match(r"^[A-Za-z]:", value):
        raise HTTPException(status_code=400, detail="absolute paths are not allowed")
    if "\\" in value:
        raise HTTPException(status_code=400, detail="invalid path")
    parts = value.split("/")
    cleaned: list[str] = []
    for part in parts:
        if part in ("", "."):
            raise HTTPException(status_code=400, detail="invalid path")
        if part == ".." or ".." in part:
            raise HTTPException(status_code=400, detail="path traversal is not allowed")
        if any(ord(ch) < 32 or ch in WINDOWS_INVALID_CHARS for ch in part):
            raise HTTPException(status_code=400, detail="path contains invalid characters")
        if part.endswith((" ", ".")):
            raise HTTPException(status_code=400, detail="invalid path")
        stem = part.split(".")[0].upper()
        if stem in WINDOWS_RESERVED_NAMES:
            raise HTTPException(status_code=400, detail="invalid path")
        cleaned.append(part)
    relative = Path(*cleaned)
    resolved = (FILES_ROOT / relative).resolve()
    try:
        resolved.relative_to(FILES_ROOT)
    except ValueError as exc:
        raise HTTPException(status_code=400, detail="path traversal is not allowed") from exc
    return relative


def unique_destination(relative: Path, overwrite: bool) -> Path:
    destination = FILES_ROOT / relative
    if overwrite or not destination.exists():
        return destination
    stem = destination.stem
    suffix = destination.suffix
    parent = destination.parent
    index = 1
    while True:
        candidate = parent / f"{stem}_{index}{suffix}"
        if not candidate.exists():
            return candidate
        index += 1


def ensure_parent(path: Path) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)


def relative_posix(path: Path) -> str:
    return path.resolve().relative_to(FILES_ROOT).as_posix()


async def download_media(media_id: str) -> bytes:
    if not MEDIA_ID_RE.fullmatch(media_id):
        raise HTTPException(status_code=400, detail="invalid media_id")
    url = f"{RELAY_BASE_URL}/v1/media/{quote(media_id, safe='')}"
    headers = {"Authorization": f"Bearer {_require_api_key()}"}
    try:
        async with httpx.AsyncClient(timeout=60.0) as client:
            response = await client.get(url, headers=headers)
    except httpx.HTTPError:
        logger.warning("media download failed media_id_len=%s", len(media_id))
        raise HTTPException(status_code=502, detail="failed to download media") from None
    if response.status_code == 404:
        raise HTTPException(status_code=404, detail="media not found")
    if response.status_code >= 400:
        logger.warning("media download status=%s", response.status_code)
        raise HTTPException(status_code=502, detail="failed to download media")
    data = response.content
    if len(data) > MAX_FILE_BYTES:
        raise HTTPException(status_code=413, detail="file exceeds 50 MB limit")
    return data


def decode_payload(body: FileWriteRequest) -> bytes:
    sources = [body.media_id is not None, body.data_base64 is not None, body.text is not None]
    if sum(1 for flag in sources if flag) != 1:
        raise HTTPException(
            status_code=400,
            detail="exactly one of media_id, data_base64, or text is required",
        )
    if body.text is not None:
        data = body.text.encode("utf-8")
    elif body.data_base64 is not None:
        try:
            data = base64.b64decode(body.data_base64, validate=True)
        except Exception as exc:
            raise HTTPException(status_code=400, detail="invalid data_base64") from exc
    else:
        raise HTTPException(status_code=400, detail="media_id must be downloaded")
    if len(data) > MAX_FILE_BYTES:
        raise HTTPException(status_code=413, detail="file exceeds 50 MB limit")
    return data


@app.post("/files")
async def write_file(body: FileWriteRequest, _: None = Depends(require_bearer)) -> dict[str, Any]:
    relative = sanitize_relative_path(body.path)
    if body.media_id is not None:
        sources = [body.media_id is not None, body.data_base64 is not None, body.text is not None]
        if sum(1 for flag in sources if flag) != 1:
            raise HTTPException(
                status_code=400,
                detail="exactly one of media_id, data_base64, or text is required",
            )
        payload = await download_media(body.media_id)
    else:
        payload = decode_payload(body)

    destination = unique_destination(relative, body.overwrite)
    ensure_parent(destination)
    destination.write_bytes(payload)
    size = destination.stat().st_size
    final_path = relative_posix(destination)
    logger.info("wrote file bytes=%s overwrite=%s", size, body.overwrite)
    return {"path": final_path, "size": size}


def csv_safe_header(name: str) -> str:
    value = str(name).strip()
    if not value:
        raise HTTPException(status_code=400, detail="ledger column names must be non-empty")
    if any(ord(ch) < 32 for ch in value):
        raise HTTPException(status_code=400, detail="invalid ledger column name")
    return value


def cell_value(value: Any) -> str:
    if value is None:
        return ""
    if isinstance(value, bool):
        return "true" if value else "false"
    if isinstance(value, (int, float)):
        return str(value)
    if isinstance(value, str):
        return value
    raise HTTPException(status_code=400, detail="ledger values must be scalars")


@app.post("/ledger")
def append_ledger(body: LedgerRequest, _: None = Depends(require_bearer)) -> dict[str, Any]:
    if not body.row:
        raise HTTPException(status_code=400, detail="row is required")
    relative = sanitize_relative_path(body.file)
    destination = FILES_ROOT / relative
    ensure_parent(destination)

    incoming = {csv_safe_header(key): cell_value(value) for key, value in body.row.items()}
    existing_rows: list[dict[str, str]] = []
    fieldnames: list[str] = []

    if destination.exists():
        with destination.open("r", encoding="utf-8", newline="") as handle:
            reader = csv.DictReader(handle)
            if reader.fieldnames:
                fieldnames = [csv_safe_header(name) for name in reader.fieldnames]
            existing_rows = list(reader)
        for key in incoming:
            if key not in fieldnames:
                fieldnames.append(key)
        existing_rows.append({name: incoming.get(name, "") for name in fieldnames})
        with destination.open("w", encoding="utf-8", newline="") as handle:
            writer = csv.DictWriter(handle, fieldnames=fieldnames, extrasaction="ignore")
            writer.writeheader()
            for row in existing_rows:
                writer.writerow({name: row.get(name, "") for name in fieldnames})
    else:
        fieldnames = list(incoming.keys())
        with destination.open("w", encoding="utf-8", newline="") as handle:
            writer = csv.DictWriter(handle, fieldnames=fieldnames)
            writer.writeheader()
            writer.writerow(incoming)

    size = destination.stat().st_size
    if size > MAX_FILE_BYTES:
        raise HTTPException(status_code=413, detail="file exceeds 50 MB limit")
    logger.info("appended ledger row bytes=%s columns=%s", size, len(fieldnames))
    return {"path": relative_posix(destination), "size": size, "columns": fieldnames}


@app.get("/files")
def list_files(
    prefix: str = Query(default=""),
    _: None = Depends(require_bearer),
) -> dict[str, Any]:
    prefix_value = prefix.strip()
    if prefix_value:
        sanitize_relative_path(prefix_value.rstrip("/"))
        base = (FILES_ROOT / prefix_value).resolve()
        try:
            base.relative_to(FILES_ROOT)
        except ValueError as exc:
            raise HTTPException(status_code=400, detail="path traversal is not allowed") from exc
    else:
        base = FILES_ROOT

    entries: list[dict[str, Any]] = []
    if base.exists():
        root_for_walk = base if base.is_dir() else base.parent
        for dirpath, dirnames, filenames in os.walk(root_for_walk):
            dirnames.sort()
            for filename in sorted(filenames):
                full = Path(dirpath) / filename
                rel = relative_posix(full)
                if prefix_value and not rel.startswith(prefix_value.rstrip("/")):
                    continue
                entries.append({"path": rel, "size": full.stat().st_size})
    logger.info("listed files count=%s", len(entries))
    return {"files": entries}
