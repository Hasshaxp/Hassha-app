"""hassha: the Hassha board, coins, holders, trade tape, charts and launch quotes in a terminal.
  hassha board | filling | trending 24h | coin <mint> | holders <mint> | tape <mint> | chart <mint> 1h
  hassha quote 1 | ticker HASH | terms | tools | call <tool> '{"coin":"..."}'
  --url <site> (or HASSHA_URL) picks the Hassha site, --json prints the raw answer."""
from __future__ import annotations

import math
import sys
import time
import traceback
from typing import Any, Callable, Dict, List, Optional, Sequence

from . import _js
from .client import Hassha, HasshaError
from .curve import TOKEN_UNIT, buy_tokens, from_terms, units
from .format import DASH, ago, mc, pct, short, spark, tokens, usd

HELP = """hassha <command> [args] [--url <site>] [--json]

  board [new|graduated]     the newest pump.fun coins on their curve, or the newest graduates
  filling                   coins furthest along their curve, most sold first
  trending [5m|1h|6h|24h]   coins trending on Solana
  search <text>             coins by name, ticker or address
  coin <mint>               one coin, its last 24 hours and its creator's record
  holders <mint>            the top holders and wallets funded by the same wallet
  tape <mint>               the newest trades with their wallet tags
  chart <mint> [interval]   market cap candles (1s 15s 1m 5m 15m 30m 1h 4h 1d 1w)
  quote <sol>               what a first buy of <sol> gets at launch
  ticker <SYMBOL>           coins already trading under a ticker
  terms                     what a pump.fun launch pays right now
  tools                     the MCP tools Hassha offers agents
  call <tool> [json]        run one MCP tool

The site is https://hassha.fun, or the one --url or the HASSHA_URL environment variable names."""


# Column widths count UTF-16 code units, as JavaScript does, so a name with an emoji lines up the way the TypeScript
# CLI lines it up.
def _width(s: str) -> int:
    return len(s.encode("utf-16-le", "surrogatepass")) // 2


def _pad(s: str, n: int) -> str:
    w = _width(s)
    if w <= n:
        return s + " " * (n - w)
    # an emoji cut in half prints as U+FFFD, as Node prints it
    return s.encode("utf-16-le", "surrogatepass")[: 2 * (n - 1)].decode("utf-16-le", "replace") + "…"


def _lpad(s: str, n: int) -> str:
    return " " * (n - _width(s)) + s


def _count(v: Any) -> str:
    return DASH if v is None else _js.to_locale(v)


def _pct2(v: Any) -> str:
    return DASH if v is None else _js.to_fixed(v, 2) + "%"


def _bps(v: Any) -> str:
    return DASH if v is None else _js.to_fixed(v / 100, 2) + "%"


def _curve(v: Any) -> str:
    return DASH if v is None else "graduated" if v == 100 else pct(v, False)


def _switch(v: Any) -> str:
    return "off" if _js.truthy(v) else "ON" if v is False else DASH


def _one(v: Any) -> bool:
    return v == 1 and not isinstance(v, bool)


def _row(c: Dict[str, Any], now: int) -> str:
    return (
        f"{_pad('$' + _js.string(c.get('symbol')), 12)} {_pad(_js.string(c.get('name')), 22)} "
        f"{_lpad(mc(c.get('mcap')), 9)} {_lpad(_curve(c.get('curvePct')), 9)} "
        f"{_lpad(ago(c.get('createdAt'), now), 5)}  {short(c.get('mint'), 5)}"
    )


def run(argv: Sequence[str], out: Callable[[str], Any] = print) -> int:
    """Run one command and answer its exit code. Lines go to `out`; a refusal raises HasshaError."""
    args: List[str] = list(argv)

    def flag(name: str) -> Optional[str]:
        if name not in args:
            return None
        i = args.index(name)
        v = args[i + 1] if i + 1 < len(args) else None
        del args[i : i + 2]
        return v

    as_json = "--json" in args
    if as_json:
        args.remove("--json")
    url = flag("--url")
    cmd, a1, a2 = (args + [None, None, None])[:3]
    if not cmd or cmd in ("help", "--help", "-h"):
        out(HELP)
        return 0
    api = Hassha(base_url=url)
    now = int(time.time() * 1000)

    def show(v: Any) -> int:
        out(_js.stringify(v, 2))
        return 0

    if cmd == "board":
        b = api.board()
        if as_json:
            return show(b)
        coins = b.get("graduated") if a1 == "graduated" else b.get("recent")
        out("Newest graduates" if a1 == "graduated" else "Just launched on pump.fun")
        for c in (coins or [])[:20]:
            out(_row(c, now))
        return 0

    if cmd == "filling":
        f = api.filling()
        if as_json:
            return show(f)
        out("Filling the curve, most sold first")
        for c in (f.get("coins") or [])[:20]:
            out(_row(c, now))
        return 0

    if cmd == "trending":
        t = api.trending(a1 or "1h")
        if as_json:
            return show(t)
        out(f"Trending on Solana, {_js.string(t.get('window'))}")
        for c in (t.get("coins") or [])[:20]:
            out(_row(c, now))
        return 0

    if cmd == "search":
        if not a1:
            raise HasshaError("Give a name, a ticker or an address.", 0, "USAGE")
        s = api.search(" ".join(args[1:]))
        if as_json:
            return show(s)
        for c in s.get("coins") or []:
            out(_row(c, now))
        return 0

    if cmd == "coin":
        r = api.coin(a1)
        if as_json:
            return show(r)
        c = r.get("coin") or {}
        a = c.get("audit") or {}
        day = r.get("day") or {}
        change = day.get("priceChange")
        if change is None:
            change = (c.get("change") or {}).get("h24")
        mints = a.get("devMints")
        out(f"${_js.string(c.get('symbol'))}  {_js.string(c.get('name'))}  {short(c.get('mint'), 6)}")
        out(
            f"Market cap {mc(c.get('mcap'))}  24h {pct(change)}  liquidity {usd(c.get('liquidity'))}  "
            f"holders {_count(c.get('holders'))}"
        )
        out(
            f"Curve {_curve(c.get('curvePct'))}  age {ago(c.get('createdAt'), now)}  buys {_count(day.get('buys'))}  "
            f"sells {_count(day.get('sells'))}"
        )
        out(
            f"Creator {short(c.get('dev'), 5)}: {_count(mints)} coin{'' if _one(mints) else 's'} made, "
            f"{_count(a.get('devMigrations'))} graduated, holds {_pct2(a.get('devPct'))} of this one"
        )
        out(
            f"Top 10 hold {_pct2(a.get('topHoldersPct'))}  mint authority {_switch(a.get('mintAuthorityOff'))}  "
            f"freeze authority {_switch(a.get('freezeAuthorityOff'))}"
        )
        return 0

    if cmd == "holders":
        h = api.holders(a1)
        if as_json:
            return show(h)
        out(f"Top 10 hold {_pct2(h.get('top10Pct'))}, {_count(h.get('total'))} holders")
        for i, x in enumerate((h.get("holders") or [])[:15]):
            out(
                f"{_lpad(str(i + 1), 2)}  {short(x.get('address'), 5)}  {_lpad(tokens(x.get('amount')), 9)}  "
                f"{_lpad(_pct2(x.get('pct')), 7)}  funded by {short(x.get('funder'), 4)}"
            )
        clusters = h.get("clusters") or []
        if clusters:
            groups = (
                f"{_js.string(c.get('count'))} wallets from {short(c.get('funder'), 4)} hold {_pct2(c.get('pct'))}"
                for c in clusters
            )
            out("Clusters: " + "; ".join(groups))
        elif _js.truthy(h.get("fundersKnown")):
            out("No two of these holders share a first funder.")
        else:
            out("First funders are unknown for these holders.")
        return 0

    if cmd == "tape":
        t = api.trades(a1)
        if as_json:
            return show(t)
        for x in (t.get("trades") or [])[:25]:
            sol = x.get("sol")
            tags = " ".join("" if g is None else _js.string(g) for g in x.get("tags") or [])
            out(
                f"{_lpad(ago(x.get('t'), now), 4)}  {_pad('Buy' if x.get('side') == 'buy' else 'Sell', 4)}  "
                f"{_lpad(usd(x.get('usd')), 7)}  {_lpad(DASH if sol is None else _js.to_fixed(sol, 3), 8)} SOL  "
                f"{short(x.get('wallet'), 4)}  {tags}"
            )
        return 0

    if cmd == "chart":
        k = api.chart(a1, a2 or "5m", 120)
        if as_json:
            return show(k)
        candles = k.get("candles") or []
        if not candles:
            out("No candles yet.")
            return 0
        closes = [c.get("close") for c in candles]
        low, high = min(c.get("low") for c in candles), max(c.get("high") for c in candles)
        out(f"Market cap, {_js.string(k.get('interval'))} candles: {mc(low)} to {mc(high)}, now {mc(closes[-1])}")
        out(spark(closes) or "One candle so far.")
        return 0

    if cmd == "quote":
        sol = _js.number(a1)
        if not math.isfinite(sol) or sol <= 0:
            raise HasshaError("Give the SOL for the first buy, e.g. hassha quote 1", 0, "USAGE")
        t = api.terms()
        q = api.quote(sol)
        curve, fees = from_terms(t)
        mine = units(buy_tokens(_js.math_round(sol * 1e9), curve, fees), TOKEN_UNIT)
        if as_json:
            return show({"site": q, "local": {"tokens": mine}})
        site = _js.string(q.get("tokens"))
        same = "the same as the site" if mine == site else "the site answered " + site
        out(
            f"{_js.number_string(sol)} SOL at launch buys {tokens(q.get('tokens'))} tokens, "
            f"{_pct2(q.get('pct'))} of the supply"
        )
        out(f"The curve math here gives {mine} tokens: {same}")
        out(
            f"Fees on the curve: {_js.to_fixed(fees.protocol_bps / 100, 2)}% to pump.fun, "
            f"{_js.to_fixed(fees.creator_bps / 100, 2)}% to the creator. "
            f"The coin graduates at {_js.string(t.get('graduationSol'))} SOL."
        )
        return 0

    if cmd == "ticker":
        if not a1:
            raise HasshaError("Give a ticker, e.g. hassha ticker HASH", 0, "USAGE")
        c = api.ticker_check(a1)
        if as_json:
            return show(c)
        same = c.get("sameTicker")
        major = ", and it copies a major's ticker" if _js.truthy(c.get("major")) else ""
        trade = " already trades" if _one(same) else "s already trade"
        out(f"${_js.string(c.get('symbol'))}: {_js.string(same)} coin{trade} under it{major}")
        for x in c.get("top") or []:
            out(f"  {_pad(_js.string(x.get('name')), 24)} {_lpad(mc(x.get('mcap')), 9)}  {_js.string(x.get('mint'))}")
        return 0

    if cmd == "terms":
        t = api.terms()
        if as_json:
            return show(t)
        out(f"pump.fun: {_js.to_locale(t['supply'])} tokens, {_js.to_locale(t['curveTokens'])} on the curve")
        out(f"Fees: {_bps(t.get('protocolFeeBps'))} protocol, {_bps(t.get('creatorFeeBps'))} creator; Hassha adds none")
        out(
            f"A coin graduates at {_js.string(t.get('graduationSol'))} SOL. "
            f"A first buy at launch can be up to {_js.string(t.get('maxDevSol'))} SOL."
        )
        return 0

    if cmd == "tools":
        listed = api.tools()
        if as_json:
            return show(listed)
        for x in listed:
            out(f"{_pad(_js.string(x.get('name')), 16)} {_js.string(x.get('description')).split('. ')[0]}")
        return 0

    if cmd == "call":
        if not a1:
            raise HasshaError("Name a tool: hassha tools lists them.", 0, "USAGE")
        r = api.call(a1, _js.parse(a2) if a2 else {})
        if as_json:
            return show(r)
        for c in r.get("content") or []:
            if _js.truthy(c.get("text")):
                out(_js.string(c.get("text")))
        return 1 if _js.truthy(r.get("isError")) else 0

    out(HELP)
    return 2


def main(argv: Optional[Sequence[str]] = None) -> int:
    """The `hassha` command. Answers the exit code: 0 done, 1 refused or failed, 2 an unknown command."""
    try:
        return run(sys.argv[1:] if argv is None else argv)
    except HasshaError as e:
        print(f"hassha: {e.message}", file=sys.stderr)
        return 1
    except Exception:
        # anything else is a bug, so it keeps its traceback, as Node prints the error's stack
        traceback.print_exc()
        return 1
