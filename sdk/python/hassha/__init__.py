"""The Hassha API from Python: the pump.fun board, coin checks, holders and clusters, the trade tape, market cap charts,
launch quotes from pump.fun's curve math, and Hassha's MCP tools. Nothing here signs, sends or holds a key."""
from __future__ import annotations

from .client import Hassha, HasshaError
from .curve import (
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
from .format import ago, mc, pct, short, spark, tokens, usd

__version__ = "0.2.0"

__all__ = [
    "Hassha",
    "HasshaError",
    "Curve",
    "Fees",
    "LAUNCH",
    "LAUNCH_FEES",
    "LAMPORTS_PER_SOL",
    "TOKEN_UNIT",
    "fee",
    "buy_tokens",
    "buy_cost",
    "sell_proceeds",
    "after_buy",
    "market_cap",
    "progress_bps",
    "graduated",
    "units",
    "from_terms",
    "usd",
    "mc",
    "pct",
    "tokens",
    "short",
    "ago",
    "spark",
]
