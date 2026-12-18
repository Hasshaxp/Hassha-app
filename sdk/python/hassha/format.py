"""How Hassha writes numbers: dollars short where a row is narrow, market caps to four figures, ages short, addresses
shortened. Unknown stays a dash."""
from __future__ import annotations

import math
import time
from typing import Any, Iterable, Optional

from . import _js

DASH = "—"
_BARS = "▁▂▃▄▅▆▇█"


def _finite(n: Any) -> Optional[float]:
    # the number to print, or None where JavaScript's Number.isFinite says no (null, NaN, Infinity, text, booleans)
    if isinstance(n, bool) or not isinstance(n, (int, float)):
        return None
    try:
        f = float(n)
    except OverflowError:
        return None
    return f if math.isfinite(f) else None


def usd(n: Optional[float]) -> str:
    """Dollars: $1.4, $953, $14.5K, $892.7M, $5.36B."""
    v = _finite(n)
    if v is None:
        return DASH
    s, a = ("-" if v < 0 else ""), abs(v)
    if a < 1000:
        return f"{s}${_js.to_locale(a, 2 if a < 10 else 0)}"
    if a < 1e6:
        return f"{s}${_js.to_fixed(a / 1e3, 2 if a < 1e4 else 1 if a < 1e5 else 0)}K"
    if a < 1e9:
        return f"{s}${_js.to_fixed(a / 1e6, 2 if a < 1e8 else 1)}M"
    return f"{s}${_js.to_fixed(a / 1e9, 2)}B"


def mc(n: Optional[float]) -> str:
    """A market cap with four figures: $45.13K, $1.204M."""
    v = _finite(n)
    if v is None:
        return DASH
    s, a = ("-" if v < 0 else ""), abs(v)
    if a < 1000:
        return f"{s}${_js.to_fixed(a, 2 if a < 10 else 0)}"
    d, u = (1e3, "K") if a < 1e6 else (1e6, "M") if a < 1e9 else (1e9, "B")
    x = a / d
    return f"{s}${_js.to_fixed(x, 3 if x < 10 else 2 if x < 100 else 1)}{u}"


def pct(n: Optional[float], signed: bool = True) -> str:
    """A percent to one decimal below 100 (+3.4%), whole from 100 up (+224%)."""
    v = _finite(n)
    if v is None:
        return DASH
    s = ("+" if v > 0 else "-" if v < 0 else "") if signed else ("-" if v < 0 else "")
    a = abs(v)
    return f"{s}{_js.to_locale(_js.math_round(a))}%" if a >= 100 else f"{s}{_js.to_fixed(a, 1)}%"


def tokens(n: Optional[float]) -> str:
    """A token amount: 950, 12.5K, 34.20M, 1.00B."""
    v = _finite(n)
    if v is None:
        return DASH
    a = abs(v)
    if a < 1e3:
        return _js.to_fixed(v, 2 if a < 10 else 0)
    if a < 1e6:
        return f"{_js.to_fixed(v / 1e3, 1)}K"
    if a < 1e9:
        return f"{_js.to_fixed(v / 1e6, 2)}M"
    return f"{_js.to_fixed(v / 1e9, 2)}B"


def short(a: Optional[str], n: int = 4) -> str:
    """An address cut to its first and last `n` characters: 2chu7…Qpump."""
    return f"{a[:n]}…{a[-n:]}" if a else DASH


def ago(t: Optional[float], now: Optional[float] = None) -> str:
    """How long ago a time in milliseconds was: 45s, 12m, 5h, 3d."""
    if not _js.truthy(t):
        return DASH
    if now is None:
        now = int(time.time() * 1000)  # Date.now() counts whole milliseconds
    s = max(0, _js.math_round((now - t) / 1000))
    if s < 60:
        return f"{s}s"
    m = s // 60
    if m < 60:
        return f"{m}m"
    h = m // 60
    return f"{h}h" if h < 48 else f"{h // 24}d"


def spark(values: Iterable[Any]) -> str:
    """A row of block characters for a series, low to high: ▁▂▃▄▅▆▇█."""
    v = [x for x in (_finite(x) for x in values) if x is not None]
    if len(v) < 2:
        return ""
    lo, hi = min(v), max(v)
    return "".join(_BARS[3 if hi == lo else _js.math_round((x - lo) / (hi - lo) * 7)] for x in v)
