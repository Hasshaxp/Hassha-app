"""The format helpers write what the TypeScript ones write, JavaScript's rounding included."""
from __future__ import annotations

from hassha import ago, mc, pct, short, spark, tokens, usd


def test_dollars():
    assert usd(None) == "—"
    assert usd(1.4) == "$1.4"
    assert usd(953.2) == "$953"
    assert usd(14545.1) == "$14.5K"
    assert usd(892672089.8) == "$892.7M"
    assert usd(5.36e9) == "$5.36B"


def test_market_caps_keep_four_figures():
    assert mc(1.4016) == "$1.40"
    assert mc(1553.58) == "$1.554K"
    assert mc(45133) == "$45.13K"
    assert mc(451300) == "$451.3K"
    assert mc(1204000) == "$1.204M"


def test_percent_tokens_addresses_ages_and_sparks():
    assert pct(3.4199) == "+3.4%"
    assert pct(-12) == "-12.0%"
    assert pct(224.4) == "+224%"
    assert pct(91.4, False) == "91.4%"
    assert tokens(34199203.154141) == "34.20M"
    assert short("2chu7TJy2if1R234kBUdXgwA5YYN1ku56QYzQG2Qpump", 5) == "2chu7…Qpump"
    assert ago(1_000, 61_000) == "1m"
    assert ago(0) == "—"
    assert spark([1, 2, 3]) == "▁▅█"
    assert spark([5]) == ""


def test_javascript_rounding_carries_over():
    # toFixed rounds the exact binary value: 1.005 sits just under the half, 0.125 is a true half and goes up
    assert mc(1.005) == "$1.00"
    assert mc(0.125) == "$0.13"
    # toLocaleString rounds the shortest decimal instead, and groups thousands
    assert usd(1.005) == "$1.01"
    assert usd(999.5) == "$1,000"
    assert pct(1234.5) == "+1,235%"
    # Math.round takes a half up, where Python's round() would take it to the even second
    assert ago(1_000, 3_500) == "3s"
    assert tokens(-0.0) == "0.00"


def test_unknown_stays_a_dash():
    for f in (usd, mc, pct, tokens):
        assert f(float("nan")) == "—"
        assert f(float("inf")) == "—"
        assert f(True) == "—"
    assert short(None) == "—"
    assert short("") == "—"
    assert ago(None) == "—"
    assert spark([1, None, float("nan"), 1]) == "▄▄"
