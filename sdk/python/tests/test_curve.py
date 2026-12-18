"""The curve against spec/curve-vectors.json, and the launch quotes the Hassha site answered on 2026-12-18."""
from __future__ import annotations

import json
from pathlib import Path

import pytest

from hassha import (
    LAMPORTS_PER_SOL,
    LAUNCH,
    LAUNCH_FEES,
    TOKEN_UNIT,
    Curve,
    Fees,
    after_buy,
    buy_cost,
    buy_tokens,
    fee,
    from_terms,
    graduated,
    market_cap,
    progress_bps,
    sell_proceeds,
    units,
)

# the vectors every SDK checks, two folders up from sdk/python
SPEC = Path(__file__).resolve().parents[1] / ".." / ".." / "spec" / "curve-vectors.json"
V = json.loads(SPEC.read_text(encoding="utf-8"))


def curve_of(c):
    return Curve(int(c["virtualSol"]), int(c["virtualTokens"]), int(c["realTokens"]), int(c["supply"]))


def fees_of(v):
    return Fees(int(v["protocolBps"]), int(v["creatorBps"]))


STATES = {s["name"]: curve_of(s["curve"]) for s in V["states"]}


def test_the_launch_curve_is_the_specs():
    assert curve_of(V["launch"]) == LAUNCH


@pytest.mark.parametrize("v", V["fee"], ids=lambda v: f"{v['amount']}@{v['bps']}")
def test_fees_round_up(v):
    assert fee(int(v["amount"]), int(v["bps"])) == int(v["fee"])


@pytest.mark.parametrize("s", V["states"], ids=lambda s: s["name"])
def test_market_cap_and_progress(s):
    c = curve_of(s["curve"])
    assert progress_bps(c) == int(s["progressBps"])
    if s["marketCap"] is not None:
        assert market_cap(c) == int(s["marketCap"])


def test_graduated():
    assert graduated(STATES["graduated"]) is True
    assert graduated(STATES["launch"]) is False


@pytest.mark.parametrize("v", V["afterBuy"], ids=lambda v: v["tokens"])
def test_the_curve_after_a_buy(v):
    assert after_buy(LAUNCH, int(v["tokens"])) == curve_of(v["curve"])


@pytest.mark.parametrize("v", V["buyTokens"], ids=lambda v: f"{v['lamports']}/{v['state']}/{v['fees']}")
def test_buys_by_sol(v):
    assert buy_tokens(int(v["lamports"]), STATES[v["state"]], fees_of(v)) == int(v["tokens"])


@pytest.mark.parametrize("v", V["buyCost"], ids=lambda v: f"{v['tokens']}/{v['state']}/{v['fees']}")
def test_buys_by_tokens(v):
    assert buy_cost(int(v["tokens"]), STATES[v["state"]], fees_of(v)) == int(v["lamports"])


@pytest.mark.parametrize("v", V["sellProceeds"], ids=lambda v: f"{v['tokens']}/{v['state']}/{v['fees']}")
def test_sales(v):
    assert sell_proceeds(int(v["tokens"]), STATES[v["state"]], fees_of(v)) == int(v["lamports"])


@pytest.mark.parametrize(
    "sol, want",
    [("0.1", "3520918.746848"), ("1", "34199203.154141"), ("5", "151660777.334045"), ("50", "667496111.968053")],
)
def test_the_sites_own_launch_quotes_2026_12_18(sol, want):
    lamports = round(float(sol) * 1e9)
    assert units(buy_tokens(lamports, LAUNCH, LAUNCH_FEES), TOKEN_UNIT) == want


def test_terms_from_the_site_become_the_launch_curve():
    terms = {"virtualSol": 30, "virtualTokens": 1073000000, "curveTokens": 793100000, "supply": 1000000000, "protocolFeeBps": 95, "creatorFeeBps": 30}
    assert from_terms(terms) == (LAUNCH, LAUNCH_FEES)
    # fractions go through their decimal text, so nothing is lost to binary floating point
    curve, _ = from_terms({**terms, "virtualSol": 30.000000001, "curveTokens": 0.000001})
    assert (curve.virtual_sol, curve.real_tokens) == (30_000_000_001, 1)
    with pytest.raises(ValueError):
        from_terms({"virtualSol": 30, "virtualTokens": 1, "curveTokens": 1, "supply": 1, "protocolFeeBps": None, "creatorFeeBps": 30})


def test_units_keeps_every_digit():
    assert units(34_199_203_154_141, 1_000_000) == "34199203.154141"
    assert units(1_500_000_000, LAMPORTS_PER_SOL) == "1.5"
    assert units(7, 1_000_000) == "0.000007"
    assert units(-2_000_000, 1_000_000) == "-2"


def test_whole_numbers_only():
    with pytest.raises(TypeError):
        buy_tokens(0.1 * LAMPORTS_PER_SOL)
    with pytest.raises(TypeError):
        units(1.5, TOKEN_UNIT)
    with pytest.raises(ValueError):
        market_cap(Curve(1, 0, 0, 1))
