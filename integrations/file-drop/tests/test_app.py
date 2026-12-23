from __future__ import annotations

import importlib
import os
from pathlib import Path

import pytest
from fastapi.testclient import TestClient


API_KEY = "test-file-drop-key-32chars!!"
OWN_KEY = "test-own-file-drop-key-32chars!!"


@pytest.fixture()
def client(tmp_path: Path, monkeypatch: pytest.MonkeyPatch):
    monkeypatch.setenv("RELAY_API_KEY", API_KEY)
    monkeypatch.setenv("FILES_ROOT", str(tmp_path))
    monkeypatch.setenv("RELAY_BASE_URL", "http://relay.test")
    monkeypatch.setenv("MAX_FILE_BYTES", str(50 * 1024 * 1024))
    monkeypatch.delenv("FILE_DROP_API_KEY", raising=False)
    monkeypatch.delenv("FILE_DROP_ACCEPT_RELAY_KEY", raising=False)
    import app as file_drop

    importlib.reload(file_drop)
    file_drop.FILES_ROOT = tmp_path.resolve()
    file_drop.RELAY_API_KEY = API_KEY
    file_drop.MAX_FILE_BYTES = 50 * 1024 * 1024
    with TestClient(file_drop.app) as test_client:
        yield test_client, tmp_path, file_drop


def auth_headers() -> dict[str, str]:
    return {"Authorization": f"Bearer {API_KEY}"}


def test_health_is_unauthenticated(client):
    test_client, _, _ = client
    response = test_client.get("/health")
    assert response.status_code == 200
    assert response.json()["status"] == "ok"


def test_write_requires_token(client):
    test_client, _, _ = client
    response = test_client.post("/files", json={"path": "a.txt", "text": "hello"})
    assert response.status_code == 401


def test_write_text_and_suffix(client):
    test_client, root, _ = client
    first = test_client.post(
        "/files",
        headers=auth_headers(),
        json={"path": "Comprovantes/nota.txt", "text": "um"},
    )
    assert first.status_code == 200
    assert first.json() == {"path": "Comprovantes/nota.txt", "size": 2}
    second = test_client.post(
        "/files",
        headers=auth_headers(),
        json={"path": "Comprovantes/nota.txt", "text": "dois"},
    )
    assert second.status_code == 200
    assert second.json()["path"] == "Comprovantes/nota_1.txt"
    assert (root / "Comprovantes" / "nota.txt").read_text(encoding="utf-8") == "um"
    assert (root / "Comprovantes" / "nota_1.txt").read_text(encoding="utf-8") == "dois"


def test_path_traversal_rejected(client):
    test_client, _, _ = client
    response = test_client.post(
        "/files",
        headers=auth_headers(),
        json={"path": "../secret.txt", "text": "nope"},
    )
    assert response.status_code == 400


def test_windows_invalid_chars_rejected(client):
    test_client, _, _ = client
    response = test_client.post(
        "/files",
        headers=auth_headers(),
        json={"path": "bad:name.txt", "text": "nope"},
    )
    assert response.status_code == 400


def test_ledger_creates_header_and_appends(client):
    test_client, root, _ = client
    first = test_client.post(
        "/ledger",
        headers=auth_headers(),
        json={"file": "Comprovantes/ledger.csv", "row": {"data": "2026-12-22", "valor": "23.50"}},
    )
    assert first.status_code == 200
    second = test_client.post(
        "/ledger",
        headers=auth_headers(),
        json={"file": "Comprovantes/ledger.csv", "row": {"data": "2026-12-23", "valor": "10.00"}},
    )
    assert second.status_code == 200
    content = (root / "Comprovantes" / "ledger.csv").read_text(encoding="utf-8")
    assert content.splitlines()[0] == "data,valor"
    assert "2026-12-22,23.50" in content
    assert "2026-12-23,10.00" in content


def test_list_prefix(client):
    test_client, _, _ = client
    test_client.post(
        "/files",
        headers=auth_headers(),
        json={"path": "Comprovantes/a.txt", "text": "a"},
    )
    test_client.post(
        "/files",
        headers=auth_headers(),
        json={"path": "Outros/b.txt", "text": "b"},
    )
    response = test_client.get("/files", headers=auth_headers(), params={"prefix": "Comprovantes"})
    assert response.status_code == 200
    paths = [item["path"] for item in response.json()["files"]]
    assert paths == ["Comprovantes/a.txt"]


@pytest.mark.parametrize(
    ("own_key", "accept_relay", "relay_status", "own_status"),
    [
        ("", "false", 200, 401),
        (OWN_KEY, "true", 200, 200),
        (OWN_KEY, "false", 401, 200),
    ],
)
def test_key_cutover(client, own_key, accept_relay, relay_status, own_status):
    test_client, _, file_drop = client
    file_drop.FILE_DROP_API_KEY = own_key
    file_drop.FILE_DROP_ACCEPT_RELAY_KEY = accept_relay
    for key, expected in ((API_KEY, relay_status), (OWN_KEY, own_status), ("wrong-key", 401)):
        response = test_client.get("/files", headers={"Authorization": f"Bearer {key}"})
        assert response.status_code == expected


@pytest.mark.parametrize("own_key", ["short", API_KEY])
def test_invalid_own_key_is_refused(client, own_key):
    _, _, file_drop = client
    file_drop.FILE_DROP_API_KEY = own_key
    with pytest.raises(RuntimeError):
        file_drop._accepted_keys()


def test_media_download_uses_relay_key(client, monkeypatch):
    test_client, _, file_drop = client
    file_drop.FILE_DROP_API_KEY = OWN_KEY
    seen = {}

    async def fake_get(self, url, headers=None, **kwargs):
        seen["authorization"] = headers["Authorization"]
        return file_drop.httpx.Response(200, content=b"media")

    monkeypatch.setattr(file_drop.httpx.AsyncClient, "get", fake_get)
    response = test_client.post(
        "/files",
        headers={"Authorization": f"Bearer {OWN_KEY}"},
        json={"path": "Comprovantes/a.bin", "media_id": "med_1"},
    )
    assert response.status_code == 200
    assert seen["authorization"] == f"Bearer {API_KEY}"
