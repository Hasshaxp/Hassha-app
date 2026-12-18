"""The hassha command against a fake site: the lines it prints, worded as the TypeScript CLI words them."""
from __future__ import annotations

import time

import pytest

import hassha.client as client
from hassha.cli import HELP, main, run

SITE = "https://hassha.example"
MINT = "2chu7TJy2if1R234kBUdXgwA5YYN1ku56QYzQG2Qpump"
DEV = "ETFtBzVzT4sYwJ2T2y7p9y5c3W5bH2k9qN1x8mQrqoGh"
NOW = 1_766_000_000_000
TERMS = {
    "venue": "pump.fun", "creatorFeeBps": 30, "protocolFeeBps": 95, "holderRewards": False, "createV2": True,
    "supply": 1000000000, "curveTokens": 793100000, "virtualSol": 30, "virtualTokens": 1073000000,
    "graduationSol": 85.005359057, "maxDevSol": 85, "at": NOW,
}


@pytest.fixture
def hassha(monkeypatch, fake):
    """hassha(argv, answer, ...) runs the command against a fake site and answers (exit code, lines, site)."""
    monkeypatch.setattr(time, "time", lambda: NOW / 1000)

    def go(argv, *answers):
        site = fake(*answers)
        monkeypatch.setattr(client, "urllib_transport", site)
        lines = []
        code = run(argv + ["--url", SITE], lines.append)
        return code, lines, site

    return go


def test_quote(hassha):
    code, lines, site = hassha(["quote", "1"], {"body": TERMS}, {"body": {"sol": 1, "tokens": 34199203.154141, "pct": 3.42}})
    assert code == 0
    assert lines == [
        "1 SOL at launch buys 34.20M tokens, 3.42% of the supply",
        "The curve math here gives 34199203.154141 tokens: the same as the site",
        "Fees on the curve: 0.95% to pump.fun, 0.30% to the creator. The coin graduates at 85.005359057 SOL.",
    ]
    assert site.urls == [f"{SITE}/api/launch?action=terms", f"{SITE}/api/launch?action=quote&sol=1"]


def test_quote_of_a_tenth_and_a_site_that_disagrees(hassha):
    _, lines, site = hassha(["quote", "0.1"], {"body": TERMS}, {"body": {"sol": 0.1, "tokens": 3520918.746848, "pct": 0.352}})
    assert lines[:2] == [
        "0.1 SOL at launch buys 3.52M tokens, 0.35% of the supply",
        "The curve math here gives 3520918.746848 tokens: the same as the site",
    ]
    assert site.urls[1] == f"{SITE}/api/launch?action=quote&sol=0.1"
    _, lines, _ = hassha(["quote", "1"], {"body": TERMS}, {"body": {"sol": 1, "tokens": 34199203.15, "pct": 3.42}})
    assert lines[1] == "The curve math here gives 34199203.154141 tokens: the site answered 34199203.15"


def test_quote_as_json(hassha):
    _, lines, _ = hassha(["quote", "1", "--json"], {"body": TERMS}, {"body": {"sol": 1, "tokens": 34199203.154141, "pct": 3.42}})
    assert lines == [
        '{\n  "site": {\n    "sol": 1,\n    "tokens": 34199203.154141,\n    "pct": 3.42\n  },\n'
        '  "local": {\n    "tokens": "34199203.154141"\n  }\n}'
    ]


def test_ticker(hassha):
    top = [{"mint": MINT, "name": "Hassha", "icon": None, "mcap": 45133}, {"mint": DEV, "name": "Hash", "icon": None, "mcap": None}]
    code, lines, site = hassha(["ticker", "HASH"], {"body": {"symbol": "HASH", "major": False, "sameTicker": 2, "top": top, "at": NOW}})
    assert code == 0
    assert lines == [
        "$HASH: 2 coins already trade under it",
        f"  {'Hassha':<24} {'$45.13K':>9}  {MINT}",
        f"  {'Hash':<24} {'—':>9}  {DEV}",
    ]
    assert site.urls == [f"{SITE}/api/launch?action=check&symbol=HASH"]
    top = [{"mint": MINT, "name": "Bitcoin", "icon": None, "mcap": 1204000}]
    _, lines, _ = hassha(["ticker", "BTC"], {"body": {"symbol": "BTC", "major": True, "sameTicker": 1, "top": top, "at": NOW}})
    assert lines[0] == "$BTC: 1 coin already trades under it, and it copies a major's ticker"


def test_coin_counts_and_the_creators_record(hassha):
    audit = {"devMints": 1, "devMigrations": None, "mintAuthorityOff": True, "freezeAuthorityOff": False, "topHoldersPct": 23.456, "devPct": None}
    coin = {
        "mint": MINT, "symbol": "HASH", "name": "Hassha", "mcap": 45133, "liquidity": 12345.6, "holders": 1234567,
        "change": {"h24": 224.4}, "createdAt": NOW - 525 * 86_400_000, "curvePct": None, "dev": DEV, "audit": audit,
    }
    day = {"priceChange": None, "buys": 98796, "sells": 98983}
    _, lines, _ = hassha(["coin", MINT], {"body": {"coin": coin, "day": day, "at": NOW}})
    assert lines == [
        "$HASH  Hassha  2chu7T…2Qpump",
        "Market cap $45.13K  24h +224%  liquidity $12.3K  holders 1,234,567",
        "Curve —  age 525d  buys 98,796  sells 98,983",
        "Creator ETFtB…rqoGh: 1 coin made, — graduated, holds — of this one",
        "Top 10 hold 23.46%  mint authority off  freeze authority ON",
    ]


def test_rows_measure_text_as_javascript_does(hassha):
    frogs = {"mint": MINT, "symbol": "FROG", "name": "🐸" * 12, "mcap": 999.5, "curvePct": 100, "createdAt": None}
    _, lines, _ = hassha(["board"], {"body": {"coins": [], "recent": [frogs], "graduated": [], "at": NOW}})
    # 12 frogs are 24 UTF-16 units: cut to 21, the half frog prints as U+FFFD, as Node prints it
    assert lines == ["Just launched on pump.fun", f"$FROG        {'🐸' * 10}�…     $1000 graduated     —  2chu7…Qpump"]


def test_help_and_unknown_commands(hassha, capsys):
    assert main(["help"]) == 0
    assert capsys.readouterr().out == HELP + "\n"
    code, lines, site = hassha(["launch"])
    assert (code, lines, site.calls) == (2, [HELP], [])


def test_refusals_print_one_line_and_exit_1(monkeypatch, fake, capsys):
    monkeypatch.setattr(client, "urllib_transport", fake({"status": 404, "body": {"error": "No coin was found at that address.", "code": "NOT_FOUND"}}))
    assert main(["coin", MINT, "--url", SITE]) == 1
    assert capsys.readouterr().err == "hassha: No coin was found at that address.\n"
    assert main(["quote", "abc", "--url", SITE]) == 1
    assert capsys.readouterr().err == "hassha: Give the SOL for the first buy, e.g. hassha quote 1\n"
