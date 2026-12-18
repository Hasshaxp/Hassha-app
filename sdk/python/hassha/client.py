"""The Hassha API from Python: every public read the site itself runs on (the board, a coin, its chart, holders and
trade tape, launch terms and quotes, the ticker check, the launched shelf, the plans) and the site's MCP tools. Nothing
here signs, sends or holds a key. Launches and swaps are signed by the visitor's own wallet on the site."""
from __future__ import annotations

import math
import os
import re
import socket
import time
import urllib.error
import urllib.request
from typing import Any, Callable, Dict, List, Literal, Mapping, Optional, Tuple
from urllib.parse import urljoin

from . import _js

#: A trending, traded or organic window.
Window = Literal["5m", "1h", "6h", "24h"]
#: A candle interval.
Interval = Literal["1s", "15s", "1m", "5m", "15m", "30m", "1h", "4h", "1d", "1w"]

#: `transport(method, url, headers, body, timeout)` answers `(status, headers, body)` for every HTTP status, 4xx and
#: 5xx included. It raises TimeoutError when the site does not answer within `timeout` seconds, and any other
#: exception when the site cannot be reached.
Transport = Callable[[str, str, Dict[str, str], Optional[bytes], float], Tuple[int, Mapping[str, str], bytes]]

_MINT = re.compile(r"[1-9A-HJ-NP-Za-km-z]{32,44}")
_sleep = time.sleep  # a module name, so tests can skip the waits


class HasshaError(Exception):
    """An answer the API refused, with its HTTP status and its code (INVALID_MINT, RATE_LIMITED, NOT_FOUND, ...)."""

    def __init__(self, message: str, status: int, code: str) -> None:
        super().__init__(message)
        self.message = message
        self.status = status
        self.code = code

    def __reduce__(self) -> Tuple[Any, ...]:
        # without this a pickled error (multiprocessing, caches) comes back without its status and code
        return (type(self), (self.message, self.status, self.code))


def urllib_transport(
    method: str, url: str, headers: Dict[str, str], body: Optional[bytes], timeout: float
) -> Tuple[int, Mapping[str, str], bytes]:
    """The default transport, on urllib.request from the standard library."""
    req = urllib.request.Request(url, data=body, headers=headers, method=method)
    try:
        with urllib.request.urlopen(req, timeout=timeout) as res:
            return res.status, res.headers, res.read()
    except urllib.error.HTTPError as e:
        # urllib raises on 4xx and 5xx, but those answers carry the API's own message and code
        try:
            return e.code, e.headers, e.read()
        finally:
            e.close()
    except urllib.error.URLError as e:
        if isinstance(e.reason, (socket.timeout, TimeoutError)):
            raise TimeoutError(str(e.reason)) from e
        raise
    except socket.timeout as e:  # on Python 3.9 a timeout while reading is not yet a TimeoutError
        raise TimeoutError(str(e)) from e


# The Hassha site the SDK talks to unless told otherwise.
DEFAULT_BASE_URL = "https://hassha.fun"


class Hassha:
    """One Hassha site's public API. Every method answers with the site's JSON as dicts and lists, in the shapes of
    the TypeScript SDK's types.ts."""

    def __init__(
        self,
        base_url: Optional[str] = None,
        timeout: float = 20.0,
        retries: int = 2,
        transport: Optional[Transport] = None,
    ) -> None:
        """`base_url` is the Hassha site's address and falls back to the HASSHA_URL environment variable. A request
        gives up after `timeout` seconds and is asked again `retries` times after a 429, a 5xx or a network failure.
        `transport` replaces urllib (tests, proxies)."""
        base = _js.trim(base_url if base_url is not None else (os.environ.get("HASSHA_URL") or DEFAULT_BASE_URL))
        if not re.match(r"https?://", base):
            raise HasshaError(
                "Set base_url (or the HASSHA_URL environment variable) to the Hassha site's address.", 0, "NO_BASE_URL"
            )
        self.base_url = base.rstrip("/")
        self._transport = transport if transport is not None else urllib_transport
        self._timeout = timeout
        self._retries = retries
        self._rpc_id = 0

    def board(self) -> Dict[str, Any]:
        """The newest pump.fun coins still on their curve (`recent`) and the newest graduates (`graduated`)."""
        return self._get("/api/market", {"op": "gems"})

    def filling(self) -> Dict[str, Any]:
        """pump.fun coins furthest along their curve on the board, most sold first."""
        return self._get("/api/market", {"op": "stretch"})

    def trending(self, window: Window = "1h") -> Dict[str, Any]:
        """The 50 coins trending on Solana in a window."""
        return self._get("/api/market", {"op": "trending", "w": window})

    def traded(self, window: Window = "1h") -> Dict[str, Any]:
        """The 50 most traded coins in a window."""
        return self._get("/api/market", {"op": "traded", "w": window})

    def organic(self, window: Window = "1h") -> Dict[str, Any]:
        """The 50 coins with the most organic trading in a window."""
        return self._get("/api/market", {"op": "organic", "w": window})

    def search(self, query: str) -> Dict[str, Any]:
        """Coins by name or ticker, or by one or more addresses separated by commas."""
        return self._get("/api/market", {"op": "search", "q": query})

    def coin(self, mint: str) -> Dict[str, Any]:
        """One coin with its creator's record and its last 24 hours."""
        return self._get("/api/market", {"op": "coin", "m": _mint_of(mint)})

    def chart(self, mint: str, interval: Interval = "5m", count: int = 150) -> Dict[str, Any]:
        """A coin's market cap candles in USD, oldest first."""
        if not _whole(count) or count < 1 or count > 500:
            raise HasshaError("The candle count is a whole number from 1 to 500.", 0, "INVALID_COUNT")
        return self._get("/api/market", {"op": "chart", "m": _mint_of(mint), "i": interval, "n": count})

    def holders(self, mint: str) -> Dict[str, Any]:
        """The largest holders outside the curve and pools, and wallets first funded by the same wallet
        (clusters)."""
        return self._get("/api/market", {"op": "holders", "m": _mint_of(mint)})

    def trades(self, mint: str) -> Dict[str, Any]:
        """The newest trades on a coin, each with its wallet's tags (sniper, insider, bundler, ...)."""
        return self._get("/api/market", {"op": "trades", "m": _mint_of(mint)})

    def launched(self) -> Dict[str, Any]:
        """Coins launched through Hassha, newest first."""
        return self._get("/api/market", {"op": "launched"})

    def terms(self) -> Dict[str, Any]:
        """What a pump.fun launch pays right now: the fees, the supply, the curve and where a coin graduates."""
        return self._get("/api/launch", {"action": "terms"})

    def quote(self, sol: float) -> Dict[str, Any]:
        """What a creator's first buy of `sol` gets at launch, from pump.fun's curve."""
        return self._get("/api/launch", {"action": "quote", "sol": sol})

    def ticker_check(self, symbol: str) -> Dict[str, Any]:
        """Which coins already trade under a ticker, and whether it copies a major's."""
        return self._get("/api/launch", {"action": "check", "symbol": symbol})

    def license(self) -> Dict[str, Any]:
        """$HASH's contract when it is live, and the Open and Pro plans."""
        return self._get("/api/license", {"action": "check"})

    def tools(self) -> List[Dict[str, Any]]:
        """The tools Hassha's MCP server offers (the same ones Ask Hassha runs on)."""
        return self._rpc("tools/list", {})["tools"]

    def call(self, name: str, args: Optional[Mapping[str, Any]] = None) -> Dict[str, Any]:
        """Run one MCP tool by name."""
        return self._rpc("tools/call", {"name": name, "arguments": args if args is not None else {}})

    def icon_url(self, icon: Optional[str]) -> Optional[str]:
        """A coin's icon path made absolute."""
        return urljoin(self.base_url + "/", icon) if icon else None

    def _rpc(self, method: str, params: Dict[str, Any]) -> Any:
        self._rpc_id += 1
        body = _js.stringify({"jsonrpc": "2.0", "id": self._rpc_id, "method": method, "params": params})
        headers = {"content-type": "application/json", "accept": "application/json"}
        j = self._send("POST", "/api/mcp", headers, body.encode("utf-8"))
        if not isinstance(j, dict):
            return None
        err = j.get("error")
        if _js.truthy(err):
            e = err if isinstance(err, dict) else {}
            raise HasshaError(_js.string(e.get("message", "")), 200, f"RPC_{_js.string(e.get('code'))}")
        return j.get("result")

    def _get(self, path: str, params: Dict[str, Any]) -> Any:
        return self._send("GET", f"{path}?{_js.search_params(params)}", {"accept": "application/json"}, None)

    def _send(self, method: str, path: str, headers: Dict[str, str], body: Optional[bytes]) -> Any:
        attempt = 0
        while True:
            try:
                status, got, raw = self._transport(method, self.base_url + path, dict(headers), body, self._timeout)
            except Exception as e:
                if attempt < self._retries:
                    _sleep(_backoff(attempt, None))
                    attempt += 1
                    continue
                if isinstance(e, (TimeoutError, socket.timeout)):
                    ms = _js.number_string(round(self._timeout * 1000, 3))
                    raise HasshaError(f"No answer from {self.base_url} within {ms} ms.", 0, "TIMEOUT") from e
                raise HasshaError(f"Could not reach {self.base_url}: {_reason(e)}", 0, "NETWORK") from e
            if (status == 429 or status >= 500) and attempt < self._retries:
                _sleep(_backoff(attempt, _header(got, "retry-after")))
                attempt += 1
                continue
            # as fetch's text(): UTF-8 without a leading byte order mark, bad bytes as U+FFFD
            text = raw if isinstance(raw, str) else bytes(raw).decode("utf-8-sig", "replace")
            try:
                j = _js.parse(text) if text else None
            except ValueError:
                j = None  # not JSON: reported below
            if not 200 <= status <= 299:
                refusal = j if isinstance(j, dict) else {}
                message = refusal.get("error") if _js.truthy(refusal.get("error")) else f"The API answered {status}."
                code = refusal.get("code") if _js.truthy(refusal.get("code")) else f"HTTP_{status}"
                raise HasshaError(_js.string(message), status, _js.string(code))
            if j is None:
                raise HasshaError("The API answered with something that is not JSON.", status, "NOT_JSON")
            return j


def _backoff(attempt: int, retry_after: Optional[str]) -> float:
    """Seconds to wait before asking again: the server's Retry-After when it names one, else 0.5 s, 1 s, 2 s, ..."""
    s = _js.number(retry_after)
    return min(s, 60.0) if math.isfinite(s) and s >= 0 else 0.5 * 2**attempt


def _header(headers: Optional[Mapping[str, str]], name: str) -> Optional[str]:
    # header names are case-insensitive, and a test's plain dict is not
    for k, v in (headers or {}).items():
        if k.lower() == name:
            return v
    return None


def _reason(e: BaseException) -> str:
    reason = getattr(e, "reason", None)  # urllib's URLError wraps the socket error that says what went wrong
    return str(reason if reason is not None else e) or type(e).__name__


def _whole(v: Any) -> bool:
    # Number.isInteger: 24 and 24.0 pass; 24.5, NaN, "24" and True do not
    if isinstance(v, bool):
        return False
    return isinstance(v, int) or (isinstance(v, float) and v.is_integer())


def _mint_of(v: Any) -> str:
    s = _js.trim("" if v is None else _js.string(v))
    if not _MINT.fullmatch(s):
        raise HasshaError("That is not a Solana token address (base58, 32 to 44 characters).", 0, "INVALID_MINT")
    return s
