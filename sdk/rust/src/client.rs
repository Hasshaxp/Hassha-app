//! The Hassha API from Rust: every public read the site itself runs on (the board, a coin, its chart, holders and
//! trade tape, launch terms and quotes, the ticker check, the launched shelf, the plans) and the site's MCP tools.
//! Reads only: nothing here signs, sends or holds a key. Launches and swaps are signed by the visitor's own wallet on
//! the site.

use std::error::Error as _;
use std::fmt;
use std::io;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread::sleep;
use std::time::Duration;

use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::Value;

use crate::format::{is_js_space, js_number, js_string};
use crate::json;
use crate::types::{
    or_default, Board, Chart, CoinList, CoinRead, Holders, Launched, License, Quote, Terms,
    TickerCheck, Tool, ToolResult, Trades, WindowList,
};

const MARKET: &str = "/api/market";
const LAUNCH: &str = "/api/launch";
const LICENSE: &str = "/api/license";
const MCP: &str = "/api/mcp";

/// An answer the API refused, or a read that went wrong before or without one.
///
/// `status` is the HTTP status, 0 when nothing was sent or nothing came back. `code` is the API's own (RATE_LIMITED,
/// NOT_FOUND, ...), `HTTP_<status>` when it gave none, `RPC_<code>` for an MCP error, or one of this SDK's:
/// NO_BASE_URL, INVALID_MINT, INVALID_COUNT, NOT_JSON, TIMEOUT, NETWORK, and USAGE or NO_QUOTE from the CLI.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error {
    pub status: u16,
    pub code: String,
    pub message: String,
}

impl Error {
    pub(crate) fn new(status: u16, code: impl Into<String>, message: impl Into<String>) -> Self {
        Error {
            status,
            code: code.into(),
            message: message.into(),
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for Error {}

/// A blocking client for one Hassha site.
///
/// ```no_run
/// let api = hassha::Client::new(Some("https://hassha.example"))?;
/// for coin in api.filling()?.coins.iter().take(5) {
///     println!("${} {}", coin.symbol, hassha::mc(coin.mcap));
/// }
/// # Ok::<(), hassha::Error>(())
/// ```
#[derive(Debug)]
pub struct Client {
    base_url: String,
    agent: ureq::Agent,
    timeout: Duration,
    retries: u32,
    rpc_id: AtomicU64,
}

/// The Hassha site the SDK talks to unless told otherwise.
pub const DEFAULT_BASE_URL: &str = "https://hassha.fun";

impl Client {
    /// A client for the site at `base_url`; with `None`, the `HASSHA_URL` environment variable, else
    /// [`DEFAULT_BASE_URL`]. The address must start with http:// or https://, else the error is NO_BASE_URL.
    pub fn new(base_url: Option<&str>) -> Result<Client, Error> {
        let given = match base_url {
            Some(url) => url.to_string(),
            None => std::env::var_os("HASSHA_URL")
                .map(|v| v.to_string_lossy().into_owned())
                .filter(|v| !v.trim_matches(is_js_space).is_empty())
                .unwrap_or_else(|| DEFAULT_BASE_URL.to_string()),
        };
        let base = given.trim_matches(is_js_space);
        if !(base.starts_with("http://") || base.starts_with("https://")) {
            return Err(Error::new(
                0,
                "NO_BASE_URL",
                "Set baseUrl (or the HASSHA_URL environment variable) to the Hassha site's address.",
            ));
        }
        Ok(Client {
            base_url: base.trim_end_matches('/').to_string(),
            agent: ureq::Agent::new(),
            timeout: Duration::from_secs(20),
            retries: 2,
            rpc_id: AtomicU64::new(0),
        })
    }

    /// Give up on one request after this long. Default 20 seconds.
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Ask again this many times after a 429, a 5xx or a network error. Default 2.
    pub fn with_retries(mut self, retries: u32) -> Self {
        self.retries = retries;
        self
    }

    /// The site's address, without a trailing slash.
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// The newest pump.fun coins still on their curve (`recent`) and the newest graduates (`graduated`).
    pub fn board(&self) -> Result<Board, Error> {
        self.read(Read::Board)?.decode()
    }

    /// pump.fun coins furthest along their curve on the board, most sold first.
    pub fn filling(&self) -> Result<CoinList, Error> {
        self.read(Read::Filling)?.decode()
    }

    /// The 50 coins trending on Solana in a window: "5m", "1h", "6h" or "24h".
    pub fn trending(&self, window: &str) -> Result<WindowList, Error> {
        self.read(Read::Trending(window))?.decode()
    }

    /// The 50 most traded coins in a window.
    pub fn traded(&self, window: &str) -> Result<WindowList, Error> {
        self.read(Read::Traded(window))?.decode()
    }

    /// The 50 coins with the most organic trading in a window.
    pub fn organic(&self, window: &str) -> Result<WindowList, Error> {
        self.read(Read::Organic(window))?.decode()
    }

    /// Coins by name or ticker, or by one or more addresses separated by commas.
    pub fn search(&self, query: &str) -> Result<CoinList, Error> {
        self.read(Read::Search(query))?.decode()
    }

    /// One coin with its creator's record and its last 24 hours.
    pub fn coin(&self, mint: &str) -> Result<CoinRead, Error> {
        self.read(Read::Coin(mint))?.decode()
    }

    /// A coin's market cap candles in USD, oldest first. `interval` is one of [`INTERVALS`](crate::INTERVALS) (the
    /// site's default is "5m"), `count` from 1 to 500 (its default is 150).
    pub fn chart(&self, mint: &str, interval: &str, count: u32) -> Result<Chart, Error> {
        self.read(Read::Chart(mint, interval, count))?.decode()
    }

    /// The largest holders outside the curve and pools, and wallets first funded by the same wallet (clusters).
    pub fn holders(&self, mint: &str) -> Result<Holders, Error> {
        self.read(Read::Holders(mint))?.decode()
    }

    /// The newest trades on a coin, each with its wallet's tags (sniper, insider, bundler, ...).
    pub fn trades(&self, mint: &str) -> Result<Trades, Error> {
        self.read(Read::Trades(mint))?.decode()
    }

    /// Coins launched through Hassha, newest first.
    pub fn launched(&self) -> Result<Launched, Error> {
        self.read(Read::Launched)?.decode()
    }

    /// What a pump.fun launch pays right now: the fees, the supply, the curve and where a coin graduates.
    pub fn terms(&self) -> Result<Terms, Error> {
        self.read(Read::Terms)?.decode()
    }

    /// What a creator's first buy of `sol` gets at launch, from pump.fun's curve.
    pub fn quote(&self, sol: f64) -> Result<Quote, Error> {
        self.read(Read::Quote(sol))?.decode()
    }

    /// Which coins already trade under a ticker, and whether it copies a major's.
    pub fn ticker_check(&self, symbol: &str) -> Result<TickerCheck, Error> {
        self.read(Read::TickerCheck(symbol))?.decode()
    }

    /// $HASH's contract when it is live, and the Open and Pro plans.
    pub fn license(&self) -> Result<License, Error> {
        self.read(Read::License)?.decode()
    }

    /// The tools Hassha's MCP server offers (the same ones Ask Hassha runs on).
    pub fn tools(&self) -> Result<Vec<Tool>, Error> {
        #[derive(Default, Deserialize)]
        #[serde(default)]
        struct List {
            #[serde(deserialize_with = "or_default")]
            tools: Vec<Tool>,
        }
        Ok(self.tools_raw()?.decode::<List>()?.tools)
    }

    /// Run one MCP tool by name. `args` is its arguments object, e.g. `json!({"sol": 1})`.
    pub fn call(&self, name: &str, args: Value) -> Result<ToolResult, Error> {
        self.call_raw(name, &args.to_string())?.decode()
    }

    /// A coin's icon path made absolute, resolved against the site the way a browser resolves it.
    pub fn icon_url(&self, icon: Option<&str>) -> Option<String> {
        let icon = icon.filter(|i| !i.is_empty())?;
        // ureq parses with the WHATWG URL rules that new URL(icon, base) follows
        let base = self
            .agent
            .get(&format!("{}/", self.base_url))
            .request_url()
            .ok()?;
        base.as_url().join(icon).ok().map(String::from)
    }

    /// One read as the site sent it.
    pub(crate) fn read(&self, read: Read<'_>) -> Result<Raw, Error> {
        self.send(&read.path()?, None)
    }

    /// The `tools/list` result as the site sent it.
    pub(crate) fn tools_raw(&self) -> Result<Raw, Error> {
        self.rpc("tools/list", "{}")
    }

    /// The `tools/call` result as the site sent it. `args` is JSON text, sent as written so its keys keep their order.
    pub(crate) fn call_raw(&self, name: &str, args: &str) -> Result<Raw, Error> {
        let params = format!(r#"{{"name":{},"arguments":{args}}}"#, Value::from(name));
        self.rpc("tools/call", &params)
    }

    fn rpc(&self, method: &str, params: &str) -> Result<Raw, Error> {
        let id = self.rpc_id.fetch_add(1, Ordering::Relaxed) + 1;
        let body = format!(
            r#"{{"jsonrpc":"2.0","id":{id},"method":{},"params":{params}}}"#,
            Value::from(method)
        );
        let raw = self.send(MCP, Some(&body))?;
        if let Some(e) = raw.value.get("error").filter(|e| truthy(e)) {
            let message = match e.get("message") {
                Some(Value::String(s)) => s.clone(),
                Some(v) => v.to_string(),
                None => String::new(),
            };
            // a missing code reads "undefined", as the TypeScript template string writes it
            let code = match e.get("code") {
                Some(Value::String(s)) => s.clone(),
                Some(v) => v.to_string(),
                None => "undefined".to_string(),
            };
            return Err(Error::new(200, format!("RPC_{code}"), message));
        }
        raw.member("result")
            .ok_or_else(|| Error::new(raw.status, "NOT_JSON", "The MCP answer carries no result."))
    }

    fn send(&self, path: &str, body: Option<&str>) -> Result<Raw, Error> {
        let url = format!("{}{path}", self.base_url);
        let mut attempt = 0;
        loop {
            let request = match body {
                Some(_) => self
                    .agent
                    .post(&url)
                    .set("content-type", "application/json"),
                None => self.agent.get(&url),
            }
            .set("accept", "application/json")
            .timeout(self.timeout);
            let answer = match body {
                Some(body) => request.send_string(body),
                None => request.call(),
            };
            // ureq hands a 4xx or 5xx back as an error that still holds the response
            let response = match answer {
                Ok(response) | Err(ureq::Error::Status(_, response)) => response,
                Err(ureq::Error::Transport(t)) => {
                    if attempt < self.retries {
                        sleep(backoff(attempt, None));
                        attempt += 1;
                        continue;
                    }
                    return Err(self.failed(timed_out(&t), describe(&t)));
                }
            };
            let status = response.status();
            if (status == 429 || status >= 500) && attempt < self.retries {
                let wait = backoff(attempt, response.header("retry-after"));
                drop(response);
                sleep(wait);
                attempt += 1;
                continue;
            }
            let text = response
                .into_string()
                .map_err(|e| self.failed(is_timeout(&e), e.to_string()))?;
            // as JSON.parse reads it: an empty, unreadable or null body is no JSON
            let value = serde_json::from_str::<Value>(&text)
                .ok()
                .filter(|v| !v.is_null());
            if !(200..300).contains(&status) {
                let field = |name: &str| {
                    value
                        .as_ref()
                        .and_then(|v| v.get(name))
                        .and_then(Value::as_str)
                        .filter(|s| !s.is_empty())
                        .map(str::to_string)
                };
                return Err(Error {
                    status,
                    code: field("code").unwrap_or_else(|| format!("HTTP_{status}")),
                    message: field("error")
                        .unwrap_or_else(|| format!("The API answered {status}.")),
                });
            }
            return match value {
                Some(value) => Ok(Raw {
                    status,
                    text,
                    value,
                }),
                None => Err(Error::new(
                    status,
                    "NOT_JSON",
                    "The API answered with something that is not JSON.",
                )),
            };
        }
    }

    fn failed(&self, timed_out: bool, why: String) -> Error {
        if timed_out {
            let ms = self.timeout.as_millis();
            Error::new(
                0,
                "TIMEOUT",
                format!("No answer from {} within {ms} ms.", self.base_url),
            )
        } else {
            Error::new(
                0,
                "NETWORK",
                format!("Could not reach {}: {why}", self.base_url),
            )
        }
    }
}

/// Every read the site answers, with its path and query in one place for the typed methods and the CLI.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Read<'a> {
    Board,
    Filling,
    Trending(&'a str),
    Traded(&'a str),
    Organic(&'a str),
    Search(&'a str),
    Coin(&'a str),
    Chart(&'a str, &'a str, u32),
    Holders(&'a str),
    Trades(&'a str),
    Launched,
    Terms,
    Quote(f64),
    TickerCheck(&'a str),
    License,
}

impl Read<'_> {
    // The path and query, checked before anything leaves the machine.
    fn path(self) -> Result<String, Error> {
        let at = |path: &str, pairs: &[(&str, &str)]| format!("{path}?{}", query(pairs));
        Ok(match self {
            Read::Board => at(MARKET, &[("op", "gems")]),
            Read::Filling => at(MARKET, &[("op", "stretch")]),
            Read::Trending(w) => at(MARKET, &[("op", "trending"), ("w", w)]),
            Read::Traded(w) => at(MARKET, &[("op", "traded"), ("w", w)]),
            Read::Organic(w) => at(MARKET, &[("op", "organic"), ("w", w)]),
            Read::Search(q) => at(MARKET, &[("op", "search"), ("q", q)]),
            Read::Coin(m) => at(MARKET, &[("op", "coin"), ("m", mint_of(m)?)]),
            Read::Chart(m, i, n) => {
                if !(1..=500).contains(&n) {
                    return Err(Error::new(
                        0,
                        "INVALID_COUNT",
                        "The candle count is a whole number from 1 to 500.",
                    ));
                }
                let n = n.to_string();
                at(
                    MARKET,
                    &[("op", "chart"), ("m", mint_of(m)?), ("i", i), ("n", &n)],
                )
            }
            Read::Holders(m) => at(MARKET, &[("op", "holders"), ("m", mint_of(m)?)]),
            Read::Trades(m) => at(MARKET, &[("op", "trades"), ("m", mint_of(m)?)]),
            Read::Launched => at(MARKET, &[("op", "launched")]),
            Read::Terms => at(LAUNCH, &[("action", "terms")]),
            Read::Quote(sol) => at(LAUNCH, &[("action", "quote"), ("sol", &js_string(sol))]),
            Read::TickerCheck(symbol) => at(LAUNCH, &[("action", "check"), ("symbol", symbol)]),
            Read::License => at(LICENSE, &[("action", "check")]),
        })
    }
}

/// One answer, kept as the text the site sent (for printing) and as JSON (for reading).
pub(crate) struct Raw {
    pub(crate) status: u16,
    pub(crate) text: String,
    pub(crate) value: Value,
}

impl Raw {
    /// The answer in one of the SDK's types.
    pub(crate) fn decode<T: DeserializeOwned>(self) -> Result<T, Error> {
        let status = self.status;
        serde_json::from_value(self.value).map_err(|e| {
            Error::new(
                status,
                "NOT_JSON",
                format!("The API answered with JSON in a shape this SDK cannot read: {e}."),
            )
        })
    }

    /// One member of an object answer.
    pub(crate) fn member(&self, key: &str) -> Option<Raw> {
        Some(Raw {
            status: self.status,
            text: json::member(&self.text, key)?.to_string(),
            value: self.value.get(key)?.clone(),
        })
    }
}

/// A Solana token address as the site takes it: trimmed, base58, 32 to 44 characters.
fn mint_of(v: &str) -> Result<&str, Error> {
    const BASE58: &str = "123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";
    let s = v.trim_matches(is_js_space);
    if (32..=44).contains(&s.len()) && s.chars().all(|c| BASE58.contains(c)) {
        Ok(s)
    } else {
        Err(Error::new(
            0,
            "INVALID_MINT",
            "That is not a Solana token address (base58, 32 to 44 characters).",
        ))
    }
}

/// A query string as URLSearchParams writes it: spaces as `+`, everything but letters, digits and `*-._` escaped.
fn query(pairs: &[(&str, &str)]) -> String {
    let encode = |s: &str| {
        let mut out = String::new();
        for b in s.bytes() {
            match b {
                b' ' => out.push('+'),
                b'*' | b'-' | b'.' | b'_' | b'0'..=b'9' | b'A'..=b'Z' | b'a'..=b'z' => {
                    out.push(b as char)
                }
                _ => out.push_str(&format!("%{b:02X}")),
            }
        }
        out
    };
    pairs
        .iter()
        .map(|(k, v)| format!("{}={}", encode(k), encode(v)))
        .collect::<Vec<_>>()
        .join("&")
}

/// Wait before asking again: the server's Retry-After when it names seconds (60 at most), else 0.5 s, 1 s, 2 s, ...
fn backoff(attempt: u32, retry_after: Option<&str>) -> Duration {
    match retry_after.map(js_number) {
        Some(s) if s.is_finite() && s >= 0.0 => {
            Duration::from_millis((s.min(60.0) * 1000.0) as u64)
        }
        _ => Duration::from_millis(500).saturating_mul(2u32.saturating_pow(attempt)),
    }
}

/// JavaScript's truthiness, for the `if (j.error)` the TypeScript client runs.
fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

fn is_timeout(e: &io::Error) -> bool {
    matches!(
        e.kind(),
        io::ErrorKind::TimedOut | io::ErrorKind::WouldBlock
    )
}

/// Whether the request ran out of time, by the io error somewhere under ureq's.
fn timed_out(t: &ureq::Transport) -> bool {
    let mut source = t.source();
    while let Some(e) = source {
        if e.downcast_ref::<io::Error>().is_some_and(is_timeout) {
            return true;
        }
        source = e.source();
    }
    false
}

/// ureq's reason without the URL it starts with, which the message already names.
fn describe(t: &ureq::Transport) -> String {
    let mut why = t.kind().to_string();
    if let Some(message) = t.message() {
        why = format!("{why}: {message}");
    }
    if let Some(source) = t.source() {
        why = format!("{why}: {source}");
    }
    why
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queries_match_url_search_params() {
        // Node: new URLSearchParams({op:"search", q:"pepe the frog, $X*-._~!é/?"}).toString()
        assert_eq!(
            query(&[("op", "search"), ("q", "pepe the frog, $X*-._~!é/?")]),
            "op=search&q=pepe+the+frog%2C+%24X*-._%7E%21%C3%A9%2F%3F"
        );
    }

    #[test]
    fn mints_are_base58() {
        let mint = "2chu7TJy2if1R234kBUdXgwA5YYN1ku56QYzQG2Qpump";
        assert_eq!(mint_of(&format!("  {mint}\n")), Ok(mint));
        for bad in [
            "",
            "not-a-mint",
            &mint[..31],
            &format!("{mint}abc"),
            &mint.replace('Q', "0"),
        ] {
            assert_eq!(mint_of(bad).unwrap_err().code, "INVALID_MINT", "{bad:?}");
        }
    }

    #[test]
    fn backoff_follows_retry_after() {
        assert_eq!(backoff(0, Some("0")), Duration::ZERO);
        assert_eq!(backoff(0, Some("1.5")), Duration::from_millis(1500));
        assert_eq!(backoff(0, Some("600")), Duration::from_secs(60));
        assert_eq!(
            backoff(1, Some("Wed, 21 Oct 2026 07:28:00 GMT")),
            Duration::from_secs(1)
        );
        assert_eq!(backoff(0, None), Duration::from_millis(500));
        assert_eq!(backoff(2, None), Duration::from_secs(2));
    }
}
