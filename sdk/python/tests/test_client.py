"""The client against a fake site: the URLs it asks for, its errors, its retries and the MCP calls."""
from __future__ import annotations

import json
import pickle

import pytest

from hassha import Hassha, HasshaError

MINT = "2chu7TJy2if1R234kBUdXgwA5YYN1ku56QYzQG2Qpump"
SITE = "https://hassha.example"


def test_the_site_is_hassha_fun_unless_told_otherwise(fake):
    assert Hassha(transport=fake()).base_url == "https://hassha.fun"
    with pytest.raises(HasshaError) as e:
        Hassha(base_url="hassha.fun")
    assert (e.value.code, e.value.status) == ("NO_BASE_URL", 0)
    with pytest.raises(HasshaError) as e:
        Hassha(base_url="ftp://hassha.example")
    assert e.value.code == "NO_BASE_URL"


def test_the_address_can_come_from_hassha_url(monkeypatch, fake):
    monkeypatch.setenv("HASSHA_URL", " https://hassha.example/// ")
    assert Hassha(transport=fake()).base_url == SITE


def test_reads_go_to_the_right_op_with_the_right_query(fake):
    f = fake(
        {"body": {"coins": [], "recent": [], "graduated": [], "at": 1}},
        {"body": {"coin": {}, "day": {}, "at": 1}},
        {"body": {"mint": MINT, "interval": "1h", "unit": "mcap", "candles": [], "at": 1}},
        {"body": {"sol": 1, "tokens": 34199203.154141, "pct": 3.42}},
    )
    api = Hassha(base_url=SITE + "/", transport=f)
    api.board()
    api.coin(MINT)
    api.chart(MINT, "1h", 24)
    api.quote(1)
    assert f.urls == [
        "https://hassha.example/api/market?op=gems",
        f"https://hassha.example/api/market?op=coin&m={MINT}",
        f"https://hassha.example/api/market?op=chart&m={MINT}&i=1h&n=24",
        "https://hassha.example/api/launch?action=quote&sol=1",
    ]


def test_every_read_has_its_url(fake):
    f = fake(*[{"body": {}} for _ in range(16)])
    api = Hassha(base_url=SITE, transport=f)
    api.filling()
    api.trending()
    api.trending("24h")
    api.traded("5m")
    api.organic("6h")
    api.search("pepe the frog")
    api.holders(MINT)
    api.trades(MINT)
    api.launched()
    api.terms()
    api.quote(0.1)
    api.quote(5.0)
    api.ticker_check("HASH")
    api.license()
    api.chart(MINT)
    api.chart(f"  {MINT}\n", "1d", 500.0)
    assert f.urls == [
        SITE + path
        for path in (
            "/api/market?op=stretch",
            "/api/market?op=trending&w=1h",
            "/api/market?op=trending&w=24h",
            "/api/market?op=traded&w=5m",
            "/api/market?op=organic&w=6h",
            "/api/market?op=search&q=pepe+the+frog",
            f"/api/market?op=holders&m={MINT}",
            f"/api/market?op=trades&m={MINT}",
            "/api/market?op=launched",
            "/api/launch?action=terms",
            "/api/launch?action=quote&sol=0.1",
            "/api/launch?action=quote&sol=5",
            "/api/launch?action=check&symbol=HASH",
            "/api/license?action=check",
            f"/api/market?op=chart&m={MINT}&i=5m&n=150",
            f"/api/market?op=chart&m={MINT}&i=1d&n=500",
        )
    ]
    assert all(c["method"] == "GET" and c["body"] is None for c in f.calls)
    assert all(c["headers"] == {"accept": "application/json"} for c in f.calls)


def test_a_bad_address_never_leaves_the_machine(fake):
    f = fake()
    api = Hassha(base_url=SITE, transport=f)
    for bad in ("not-a-mint", "", None, MINT + "0", "0" + MINT[1:]):
        with pytest.raises(HasshaError) as e:
            api.coin(bad)
        assert (e.value.code, e.value.status) == ("INVALID_MINT", 0)
    for count in (0, 501, 1.5, "24", True):
        with pytest.raises(HasshaError) as e:
            api.chart(MINT, "5m", count)
        assert e.value.code == "INVALID_COUNT"
    assert f.calls == []


def test_a_refusal_carries_the_apis_message_and_code(fake):
    f = fake({"status": 404, "body": {"error": "No coin was found at that address.", "code": "NOT_FOUND"}})
    api = Hassha(base_url=SITE, transport=f)
    with pytest.raises(HasshaError) as e:
        api.coin(MINT)
    assert (e.value.status, e.value.code) == (404, "NOT_FOUND")
    assert "No coin" in e.value.message and str(e.value) == e.value.message


def test_a_refusal_without_a_json_body_is_named_by_its_status(fake):
    api = Hassha(base_url=SITE, transport=fake({"status": 400, "body": "<html>bad request</html>"}))
    with pytest.raises(HasshaError) as e:
        api.terms()
    assert (e.value.status, e.value.code, e.value.message) == (400, "HTTP_400", "The API answered 400.")


def test_an_answer_that_is_not_json(fake):
    for body in ("<html>", "", "NaN"):
        api = Hassha(base_url=SITE, transport=fake({"body": body}))
        with pytest.raises(HasshaError) as e:
            api.terms()
        assert (e.value.status, e.value.code) == (200, "NOT_JSON")


def test_429_and_5xx_are_asked_again_honouring_retry_after(fake, waits):
    f = fake(
        {"status": 429, "body": {"error": "Slow down", "code": "RATE_LIMITED"}, "headers": {"retry-after": "0"}},
        {"status": 502, "body": "bad gateway"},
        {"body": {"coins": [], "at": 2}},
    )
    api = Hassha(base_url=SITE, transport=f, retries=2)
    assert api.filling()["at"] == 2
    assert len(f.calls) == 3
    assert waits == [0, 1.0]  # Retry-After 0, then no header on the second try: 0.5 s doubled


def test_it_stops_asking_after_the_retries(fake):
    answer = {"status": 503, "body": {"error": "down", "code": "UPSTREAM"}, "headers": {"retry-after": "0"}}
    f = fake(answer, answer)
    api = Hassha(base_url=SITE, transport=f, retries=1)
    with pytest.raises(HasshaError) as e:
        api.terms()
    assert (e.value.status, e.value.code) == (503, "UPSTREAM")
    assert len(f.calls) == 2


def test_retry_after_is_capped_at_a_minute_and_a_date_falls_back(fake, waits):
    f = fake(
        {"status": 429, "headers": {"Retry-After": "120"}},
        {"status": 503, "headers": {"retry-after": "Wed, 21 Oct 2015 07:28:00 GMT"}},
        {"body": {"ok": True}},
    )
    assert Hassha(base_url=SITE, transport=f).terms() == {"ok": True}
    assert waits == [60, 1.0]


def test_network_failures_and_timeouts(fake, waits):
    refused = OSError("connection refused")
    with pytest.raises(HasshaError) as e:
        Hassha(base_url=SITE, transport=fake(refused, refused, refused)).terms()
    assert (e.value.status, e.value.code) == (0, "NETWORK")
    assert e.value.message == "Could not reach https://hassha.example: connection refused"
    assert waits == [0.5, 1.0]
    f = fake(TimeoutError("timed out"))
    with pytest.raises(HasshaError) as e:
        Hassha(base_url=SITE, transport=f, timeout=1.5, retries=0).terms()
    assert e.value.code == "TIMEOUT"
    assert e.value.message == "No answer from https://hassha.example within 1500 ms."
    assert f.calls[0]["timeout"] == 1.5
    assert Hassha(base_url=SITE, transport=fake(refused, {"body": {"ok": True}}), retries=1).terms() == {"ok": True}


def test_mcp_tools_are_json_rpc_posts_to_api_mcp(fake):
    f = fake(
        {"body": {"jsonrpc": "2.0", "id": 1, "result": {"tools": [{"name": "board", "description": "pump.fun right now", "inputSchema": {}}]}}},
        {"body": {"jsonrpc": "2.0", "id": 2, "result": {"content": [{"type": "text", "text": "ok"}]}}},
        {"body": {"jsonrpc": "2.0", "id": 3, "error": {"code": -32602, "message": "Unknown tool"}}},
    )
    api = Hassha(base_url=SITE, transport=f)
    assert api.tools()[0]["name"] == "board"
    assert api.call("dev_buy", {"sol": 1})["content"][0]["text"] == "ok"
    with pytest.raises(HasshaError) as e:
        api.call("nope")
    assert (e.value.code, e.value.status, e.value.message) == ("RPC_-32602", 200, "Unknown tool")
    sent = [json.loads(c["body"]) for c in f.calls]
    assert f.calls[1]["url"] == "https://hassha.example/api/mcp"
    assert f.calls[1]["method"] == "POST"
    assert f.calls[1]["headers"] == {"content-type": "application/json", "accept": "application/json"}
    assert sent[1]["params"] == {"name": "dev_buy", "arguments": {"sol": 1}}
    assert [s["id"] for s in sent] == [1, 2, 3]
    assert sent[0] == {"jsonrpc": "2.0", "id": 1, "method": "tools/list", "params": {}}
    assert sent[2]["params"] == {"name": "nope", "arguments": {}}
    # the same bytes JSON.stringify sends, with 1.0 written as 1
    f = fake({"body": {"jsonrpc": "2.0", "id": 1, "result": {"content": []}}})
    Hassha(base_url=SITE, transport=f).call("dev_buy", {"sol": 1.0})
    assert f.calls[0]["body"] == b'{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"dev_buy","arguments":{"sol":1}}}'


def test_icons_become_absolute(fake):
    api = Hassha(base_url=SITE, transport=fake())
    assert api.icon_url(f"/api/icon?m={MINT}") == f"https://hassha.example/api/icon?m={MINT}"
    assert api.icon_url(None) is None
    assert api.icon_url("") is None


def test_an_error_keeps_its_status_and_code_through_pickle():
    # a round trip of an object made right here, the way multiprocessing moves an error between processes
    e = pickle.loads(pickle.dumps(HasshaError("No coin was found at that address.", 404, "NOT_FOUND")))
    assert (e.message, e.status, e.code) == ("No coin was found at that address.", 404, "NOT_FOUND")
