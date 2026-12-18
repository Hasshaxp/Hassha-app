"""pump.fun's bonding curve in whole numbers: SOL in lamports (1 SOL = 1,000,000,000) and tokens in raw units (6
decimals, 1 token = 1,000,000). Every function rounds the way pump.fun's program and its SDK round, so a quote here is
the quote the Hassha site shows for the same curve and fees."""
from __future__ import annotations

from dataclasses import dataclass
from typing import Any, Mapping, Tuple

from . import _js


@dataclass(frozen=True)
class Curve:
    """A curve's reserves. `real_tokens` is what is still for sale; when it reaches 0 the coin graduates into a
    pool."""

    virtual_sol: int
    virtual_tokens: int
    real_tokens: int
    supply: int


@dataclass(frozen=True)
class Fees:
    """Fees in basis points (1 bp = 0.01%). pump.fun takes `protocol_bps` and pays the coin's creator
    `creator_bps`."""

    protocol_bps: int
    creator_bps: int


LAMPORTS_PER_SOL = 1_000_000_000
TOKEN_UNIT = 1_000_000

#: A brand new pump.fun coin, as pump.fun's global account sets it (read live from `/api/launch?action=terms`).
LAUNCH = Curve(
    virtual_sol=30_000_000_000,
    virtual_tokens=1_073_000_000_000_000,
    real_tokens=793_100_000_000_000,
    supply=1_000_000_000_000_000,
)

#: The fees a launch pays today: 0.95% to pump.fun and 0.30% to the creator (read live from the same terms).
LAUNCH_FEES = Fees(protocol_bps=95, creator_bps=30)

_BPS = 10_000


def _div(a: int, b: int) -> int:
    # BigInt division truncates toward zero and Python's // floors; they part ways once a value is negative
    if not (isinstance(a, int) and isinstance(b, int)):
        raise TypeError("The curve works in whole numbers: pass lamports and raw token units as int, not float.")
    q = abs(a) // abs(b)
    return q if (a < 0) == (b < 0) else -q


def fee(amount: int, bps: int) -> int:
    """A fee on `amount`, rounded up the way the program rounds it."""
    return _div(amount * bps + _BPS - 1, _BPS)


def _bigint(v: Any) -> int:
    # BigInt(number) refuses a fraction instead of cutting it off
    if isinstance(v, float) and not v.is_integer():
        raise ValueError(f"{_js.number_string(v)} is not a whole number of basis points.")
    return int(v)


def from_terms(terms: Mapping[str, Any]) -> Tuple[Curve, Fees]:
    """The curve and fees from the terms the site answers (`Hassha.terms()`), whose figures are in SOL and whole
    tokens. Answers `(curve, fees)`."""

    def whole(v: Any, unit: int) -> int:
        # through the number's JavaScript text, so 0.1 SOL is exactly 100,000,000 lamports
        i, _, f = _js.string(v).partition(".")
        places = 9 if unit == LAMPORTS_PER_SOL else 6
        return int(i) * unit + int((f + "0" * places)[:places])

    if terms.get("protocolFeeBps") is None or terms.get("creatorFeeBps") is None:
        raise ValueError("The terms carry no fees, so no quote can be made.")
    curve = Curve(
        virtual_sol=whole(terms["virtualSol"], LAMPORTS_PER_SOL),
        virtual_tokens=whole(terms["virtualTokens"], TOKEN_UNIT),
        real_tokens=whole(terms["curveTokens"], TOKEN_UNIT),
        supply=whole(terms["supply"], TOKEN_UNIT),
    )
    return curve, Fees(protocol_bps=_bigint(terms["protocolFeeBps"]), creator_bps=_bigint(terms["creatorFeeBps"]))


def buy_tokens(lamports: int, curve: Curve = LAUNCH, fees: Fees = LAUNCH_FEES) -> int:
    """Tokens that `lamports` buys, fees included in the spend. Capped at what is left on the curve."""
    if lamports <= 0 or curve.virtual_tokens == 0:
        return 0
    spend = _div((lamports - 1) * _BPS, _BPS + fees.protocol_bps + fees.creator_bps)
    out = _div(spend * curve.virtual_tokens, curve.virtual_sol + spend)
    return out if out < curve.real_tokens else curve.real_tokens


def buy_cost(tokens: int, curve: Curve = LAUNCH, fees: Fees = LAUNCH_FEES) -> int:
    """Lamports it costs to buy exactly `tokens`, fees included. Capped at what is left on the curve."""
    if tokens <= 0 or curve.virtual_tokens == 0:
        return 0
    n = tokens if tokens < curve.real_tokens else curve.real_tokens
    sol = _div(n * curve.virtual_sol, curve.virtual_tokens - n) + 1
    return sol + fee(sol, fees.protocol_bps) + fee(sol, fees.creator_bps)


def sell_proceeds(tokens: int, curve: Curve, fees: Fees = LAUNCH_FEES) -> int:
    """Lamports a sale of `tokens` pays out, after fees."""
    if tokens <= 0 or curve.virtual_tokens == 0:
        return 0
    sol = _div(tokens * curve.virtual_sol, curve.virtual_tokens + tokens)
    return sol - fee(sol, fees.protocol_bps) - fee(sol, fees.creator_bps)


def after_buy(curve: Curve, tokens: int) -> Curve:
    """The curve after someone buys exactly `tokens` (the reserves move by the price, never by the fees)."""
    n = tokens if tokens < curve.real_tokens else curve.real_tokens
    if n <= 0:
        return curve
    sol = _div(n * curve.virtual_sol, curve.virtual_tokens - n) + 1
    return Curve(
        virtual_sol=curve.virtual_sol + sol,
        virtual_tokens=curve.virtual_tokens - n,
        real_tokens=curve.real_tokens - n,
        supply=curve.supply,
    )


def market_cap(curve: Curve) -> int:
    """The coin's market cap in lamports: the curve's price times the whole supply."""
    if curve.virtual_tokens == 0:
        raise ValueError("A curve with no virtual tokens has no price.")
    return _div(curve.virtual_sol * curve.supply, curve.virtual_tokens)


def progress_bps(curve: Curve, start: int = LAUNCH.real_tokens) -> int:
    """How far through the curve a coin is, in basis points (10,000 means graduated), against the launch's tokens for
    sale."""
    if start <= 0:
        return 0
    sold = start - curve.real_tokens
    return 0 if sold <= 0 else _div(sold * _BPS, start)


def graduated(curve: Curve) -> bool:
    """True once every token on the curve has sold."""
    return curve.real_tokens == 0


def units(raw: int, unit: int) -> str:
    """Whole SOL from lamports, or whole tokens from raw units, as a decimal string with every digit kept."""
    neg = raw < 0
    a = -raw if neg else raw
    places = len(str(unit)) - 1
    whole = _div(a, unit)
    frac = str(a - whole * unit).rjust(places, "0").rstrip("0")
    return ("-" if neg else "") + str(whole) + ("." + frac if frac else "")
