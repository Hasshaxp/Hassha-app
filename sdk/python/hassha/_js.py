"""The JavaScript rules the TypeScript SDK writes with: String(number), toFixed, toLocaleString("en-US"), Math.round,
Number(), URLSearchParams and JSON.stringify. Following them keeps every URL, formatted figure and --json answer the
same, character for character, as the TypeScript SDK's."""
from __future__ import annotations

import json
import math
import re
from decimal import ROUND_HALF_UP, Context, Decimal
from typing import Any, Mapping, Optional
from urllib.parse import quote_plus

# What String.prototype.trim() and Number() strip: ECMAScript white space and line terminators. Python's own strip()
# differs (it strips \x1c to \x1f and \x85, and keeps the byte order mark).
SPACE = (
    "\t\n\v\f\r              "
    "    　﻿"
)

# Room for every digit of any double, so Decimal never rounds on its own.
_EXACT = Context(prec=1000)
_DECIMAL = re.compile(r"[+-]?(?:Infinity|(?:[0-9]+\.?[0-9]*|\.[0-9]+)(?:[eE][+-]?[0-9]+)?)")
_RADIX = {"x": (16, re.compile(r"[0-9a-fA-F]+")), "o": (8, re.compile(r"[0-7]+")), "b": (2, re.compile(r"[01]+"))}
_SURROGATE = re.compile("[\ud800-\udfff]")


def trim(s: str) -> str:
    return s.strip(SPACE)


def number(text: Optional[str]) -> float:
    """Number(text). None stands for undefined and gives NaN."""
    if text is None:
        return math.nan
    s = trim(text)
    if not s:
        return 0.0
    radix = _RADIX.get(s[1:2].lower()) if s[0] == "0" else None
    if radix and radix[1].fullmatch(s[2:]):
        try:
            return float(int(s[2:], radix[0]))
        except OverflowError:
            return math.inf
    # Python's float() also takes "inf", "nan" and "1_000", which Number() does not, so the pattern decides
    return float(s) if _DECIMAL.fullmatch(s) else math.nan


def number_string(x: Any) -> str:
    """String(x) for a number: the shortest digits that read back as x, no ".0", an exponent from 1e21 up and below
    1e-6."""
    if isinstance(x, int) and not isinstance(x, bool):
        if abs(x) <= 2**53:
            return str(x)
        try:
            x = float(x)  # JavaScript holds it as the nearest double
        except OverflowError:
            return "Infinity" if x > 0 else "-Infinity"
    if x != x:
        return "NaN"
    if math.isinf(x):
        return "Infinity" if x > 0 else "-Infinity"
    if x == 0:
        return "0"
    # repr() gives the same shortest digits as JavaScript; only the layout differs
    mantissa, _, exp = repr(abs(x)).partition("e")
    whole, _, frac = mantissa.partition(".")
    digits = whole + frac
    point = len(whole) + int(exp or 0)
    n = point - (len(digits) - len(digits.lstrip("0")))
    digits = digits.strip("0")
    k = len(digits)
    sign = "-" if x < 0 else ""
    if k <= n <= 21:
        return sign + digits + "0" * (n - k)
    if 0 < n <= 21:
        return sign + digits[:n] + "." + digits[n:]
    if -6 < n <= 0:
        return sign + "0." + "0" * -n + digits
    e = n - 1
    return sign + digits[0] + ("." + digits[1:] if k > 1 else "") + "e" + ("+" if e >= 0 else "-") + str(abs(e))


def string(v: Any) -> str:
    """String(v) for what JSON holds: null, booleans, numbers, text, arrays and objects."""
    if v is None:
        return "null"
    if isinstance(v, bool):
        return "true" if v else "false"
    if isinstance(v, (int, float)):
        return number_string(v)
    if isinstance(v, str):
        return v
    if isinstance(v, (list, tuple)):
        return ",".join("" if x is None else string(x) for x in v)
    if isinstance(v, Mapping):
        return "[object Object]"
    return str(v)


def truthy(v: Any) -> bool:
    """JavaScript truthiness: unlike Python, an empty list or dict counts as true and NaN as false."""
    if v is None or v is False:
        return False
    if isinstance(v, (int, float)):
        return v == v and v != 0
    if isinstance(v, str):
        return v != ""
    return True


def math_round(x: float) -> int:
    """Math.round: a half goes up, toward +infinity (Python's round() goes to the even neighbour)."""
    f = math.floor(x)
    return f + 1 if x - f >= 0.5 else f


def to_fixed(x: float, digits: int) -> str:
    """Number.prototype.toFixed: the exact binary value rounded half away from zero; String(x) from 1e21 up."""
    x = float(x)
    if x != x:
        return "NaN"
    if abs(x) >= 1e21:
        return number_string(x)
    d = Decimal(abs(x)).quantize(Decimal(1).scaleb(-digits), rounding=ROUND_HALF_UP, context=_EXACT)
    # -0.0 is not below zero, so it prints without a sign, as in JavaScript
    return ("-" if x < 0 else "") + f"{d:.{digits}f}"


def to_locale(x: float, max_fraction: int = 3) -> str:
    """Number.prototype.toLocaleString("en-US", { maximumFractionDigits }): thousands separators, at most
    `max_fraction` decimals, trailing zeros dropped."""
    x = float(x)
    if x != x:
        return "NaN"
    if math.isinf(x):
        return "∞" if x > 0 else "-∞"
    # ICU rounds the shortest decimal that reads back as x, not its binary expansion: 1.005 gives 1.01 here
    # where toFixed gives 1.00
    d = Decimal(repr(x)).quantize(Decimal(1).scaleb(-max_fraction), rounding=ROUND_HALF_UP, context=_EXACT)
    s = f"{d:,f}"
    return s.rstrip("0").rstrip(".") if "." in s else s


def _form(s: str) -> str:
    # URLSearchParams leaves only letters, digits and * - . _ as they are, writes a space as +, and turns an unpaired
    # surrogate into U+FFFD
    return quote_plus(_SURROGATE.sub("�", s), safe="*").replace("~", "%7E")


def search_params(params: Mapping[str, Any]) -> str:
    """new URLSearchParams(params).toString(), in the order the keys were given."""
    return "&".join(_form(k) + "=" + _form(string(v)) for k, v in params.items())


def _quote(s: str) -> str:
    # JSON.stringify escapes an unpaired surrogate; json.dumps would pass it through raw
    return _SURROGATE.sub(lambda m: "\\u%04x" % ord(m.group()), json.dumps(s, ensure_ascii=False))


def stringify(value: Any, indent: int = 0) -> str:
    """JSON.stringify(value, null, indent). Numbers are written as JavaScript writes them (1 not 1.0, 0.0000045 not
    4.5e-06), and NaN or Infinity become null."""
    return _json(value, "", " " * indent)


def _json(v: Any, at: str, step: str) -> str:
    if v is None:
        return "null"
    if isinstance(v, bool):
        return "true" if v else "false"
    if isinstance(v, (int, float)):
        s = number_string(v)
        return "null" if s in ("NaN", "Infinity", "-Infinity") else s
    if isinstance(v, str):
        return _quote(v)
    inner = at + step
    if isinstance(v, Mapping):
        items = [_quote(str(k)) + (": " if step else ":") + _json(x, inner, step) for k, x in v.items()]
        ends = "{}"
    elif isinstance(v, (list, tuple)):
        items = [_json(x, inner, step) for x in v]
        ends = "[]"
    else:
        raise TypeError(f"{type(v).__name__} is not JSON")
    if not items:
        return ends
    if not step:
        return ends[0] + ",".join(items) + ends[1]
    return ends[0] + "\n" + inner + (",\n" + inner).join(items) + "\n" + at + ends[1]


def _no_constant(name: str) -> Any:
    raise ValueError(f"{name} is not JSON")


def parse(text: str) -> Any:
    """JSON.parse: json.loads without Python's NaN and Infinity extensions."""
    return json.loads(text, parse_constant=_no_constant)
