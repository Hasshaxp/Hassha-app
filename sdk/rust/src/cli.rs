//! The `hassha` command: the Hassha board, coins, holders, trade tape, charts and launch quotes in a terminal.
//!
//! ```text
//! hassha board | filling | trending 24h | coin <mint> | holders <mint> | tape <mint> | chart <mint> 1h
//! hassha quote 1 | ticker HASH | terms | tools | call <tool> '{"coin":"..."}'
//! ```
//!
//! `--url <site>` (or `HASSHA_URL`) picks the Hassha site, `--json` prints the raw answer. Every line is the one the
//! TypeScript SDK's `hassha` command prints.

use std::io::Write;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::client::{Client, Error, Raw, Read};
use crate::curve::{buy_tokens, from_terms, units, TOKEN_UNIT};
use crate::format::{
    ago, js_number, js_round, js_string, locale, mc, pct, short, spark, to_fixed, tokens, usd,
    utf16_len, utf16_slice, DASH,
};
use crate::json;
use crate::types::{
    Board, Chart, Coin, CoinList, CoinRead, Holders, Quote, Terms, TickerCheck, ToolResult, Trades,
    WindowList,
};

/// What `hassha help` prints.
pub const HELP: &str = "hassha <command> [args] [--url <site>] [--json]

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

The site is https://hassha.fun, or the one --url or the HASSHA_URL environment variable names.";

/// Runs one command line (the arguments after the program name) and writes its answer to `out`.
///
/// The result is the exit code: 0, 1 when an MCP tool answers with an error, 2 for an unknown command. A refusal from
/// the site or a usage mistake comes back as the error; the `hassha` binary prints it as `hassha: <message>` and
/// exits with 1.
pub fn run<S: AsRef<str>>(args: &[S], out: &mut impl Write) -> Result<i32, Error> {
    let mut args: Vec<&str> = args.iter().map(AsRef::as_ref).collect();
    let as_json = match args.iter().position(|a| *a == "--json") {
        Some(i) => {
            args.remove(i);
            true
        }
        None => false,
    };
    // --url takes the word after it, whatever that is
    let url = args.iter().position(|a| *a == "--url").and_then(|i| {
        args.remove(i);
        (i < args.len()).then(|| args.remove(i))
    });
    let cmd = args.first().copied().unwrap_or("");
    let a1 = args.get(1).copied();
    let a2 = args.get(2).copied();
    if cmd.is_empty() || matches!(cmd, "help" | "--help" | "-h") {
        line(out, HELP);
        return Ok(0);
    }
    let api = Client::new(url)?;
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |d| d.as_millis() as f64);
    let mint = a1.unwrap_or("");
    match cmd {
        "board" => {
            let Some(b) = answer::<Board>(api.read(Read::Board)?, as_json, out)? else {
                return Ok(0);
            };
            let graduated = a1 == Some("graduated");
            line(
                out,
                if graduated {
                    "Newest graduates"
                } else {
                    "Just launched on pump.fun"
                },
            );
            rows(
                out,
                if graduated { &b.graduated } else { &b.recent },
                20,
                now,
            );
            Ok(0)
        }
        "filling" => {
            let Some(f) = answer::<CoinList>(api.read(Read::Filling)?, as_json, out)? else {
                return Ok(0);
            };
            line(out, "Filling the curve, most sold first");
            rows(out, &f.coins, 20, now);
            Ok(0)
        }
        "trending" => {
            let window = a1.filter(|w| !w.is_empty()).unwrap_or("1h");
            let Some(t) = answer::<WindowList>(api.read(Read::Trending(window))?, as_json, out)?
            else {
                return Ok(0);
            };
            line(out, &format!("Trending on Solana, {}", t.window));
            rows(out, &t.coins, 20, now);
            Ok(0)
        }
        "search" => {
            if a1.is_none_or(str::is_empty) {
                return Err(usage("Give a name, a ticker or an address."));
            }
            let query = args[1..].join(" ");
            let Some(s) = answer::<CoinList>(api.read(Read::Search(&query))?, as_json, out)? else {
                return Ok(0);
            };
            rows(out, &s.coins, usize::MAX, now);
            Ok(0)
        }
        "coin" => {
            let Some(r) = answer::<CoinRead>(api.read(Read::Coin(mint))?, as_json, out)? else {
                return Ok(0);
            };
            let c = &r.coin;
            let a = c.audit.as_ref();
            line(
                out,
                &format!("${}  {}  {}", c.symbol, c.name, short(c.mint.as_str(), 6)),
            );
            let day = r.day.price_change.or(c.change.as_ref().and_then(|x| x.h24));
            line(
                out,
                &format!(
                    "Market cap {}  24h {}  liquidity {}  holders {}",
                    mc(c.mcap),
                    pct(day, true),
                    usd(c.liquidity),
                    count(c.holders)
                ),
            );
            line(
                out,
                &format!(
                    "Curve {}  age {}  buys {}  sells {}",
                    curve(c.curve_pct),
                    ago(c.created_at, now),
                    count(r.day.buys),
                    count(r.day.sells)
                ),
            );
            let made = a.and_then(|a| a.dev_mints);
            line(
                out,
                &format!(
                    "Creator {}: {} coin{} made, {} graduated, holds {} of this one",
                    short(c.dev.as_deref(), 5),
                    count(made),
                    if made == Some(1.0) { "" } else { "s" },
                    count(a.and_then(|a| a.dev_migrations)),
                    share(a.and_then(|a| a.dev_pct))
                ),
            );
            line(
                out,
                &format!(
                    "Top 10 hold {}  mint authority {}  freeze authority {}",
                    share(a.and_then(|a| a.top_holders_pct)),
                    authority(a.and_then(|a| a.mint_authority_off)),
                    authority(a.and_then(|a| a.freeze_authority_off))
                ),
            );
            Ok(0)
        }
        "holders" => {
            let Some(h) = answer::<Holders>(api.read(Read::Holders(mint))?, as_json, out)? else {
                return Ok(0);
            };
            line(
                out,
                &format!(
                    "Top 10 hold {}, {} holders",
                    share(h.top10_pct),
                    count(h.total)
                ),
            );
            for (i, x) in h.holders.iter().take(15).enumerate() {
                line(
                    out,
                    &format!(
                        "{}  {}  {}  {}  funded by {}",
                        lpad(&(i + 1).to_string(), 2),
                        short(x.address.as_str(), 5),
                        lpad(&tokens(x.amount), 9),
                        lpad(&share(x.pct), 7),
                        short(x.funder.as_deref(), 4)
                    ),
                );
            }
            if !h.clusters.is_empty() {
                let groups: Vec<String> = h
                    .clusters
                    .iter()
                    .map(|c| {
                        let from = short(c.funder.as_str(), 4);
                        format!(
                            "{} wallets from {from} hold {}",
                            js_string(c.count),
                            share(c.pct)
                        )
                    })
                    .collect();
                line(out, &format!("Clusters: {}", groups.join("; ")));
            } else if h.funders_known != 0.0 && !h.funders_known.is_nan() {
                line(out, "No two of these holders share a first funder.");
            } else {
                line(out, "First funders are unknown for these holders.");
            }
            Ok(0)
        }
        "tape" => {
            let Some(t) = answer::<Trades>(api.read(Read::Trades(mint))?, as_json, out)? else {
                return Ok(0);
            };
            for x in t.trades.iter().take(25) {
                let side = if x.side == "buy" { "Buy" } else { "Sell" };
                let sol = x.sol.map_or_else(|| DASH.to_string(), |s| to_fixed(s, 3));
                line(
                    out,
                    &format!(
                        "{}  {}  {}  {} SOL  {}  {}",
                        lpad(&ago(x.t, now), 4),
                        pad(side, 4),
                        lpad(&usd(x.usd), 7),
                        lpad(&sol, 8),
                        short(x.wallet.as_str(), 4),
                        x.tags.join(" ")
                    ),
                );
            }
            Ok(0)
        }
        "chart" => {
            let interval = a2.filter(|i| !i.is_empty()).unwrap_or("5m");
            let Some(k) =
                answer::<Chart>(api.read(Read::Chart(mint, interval, 120))?, as_json, out)?
            else {
                return Ok(0);
            };
            let Some(last) = k.candles.last() else {
                line(out, "No candles yet.");
                return Ok(0);
            };
            let low = k
                .candles
                .iter()
                .map(|c| c.low)
                .fold(f64::INFINITY, f64::min);
            let high = k
                .candles
                .iter()
                .map(|c| c.high)
                .fold(f64::NEG_INFINITY, f64::max);
            let (low, high, last) = (mc(low), mc(high), mc(last.close));
            line(
                out,
                &format!(
                    "Market cap, {} candles: {low} to {high}, now {last}",
                    k.interval
                ),
            );
            let closes: Vec<f64> = k.candles.iter().map(|c| c.close).collect();
            let bars = spark(&closes);
            line(
                out,
                if bars.is_empty() {
                    "One candle so far."
                } else {
                    &bars
                },
            );
            Ok(0)
        }
        "quote" => {
            let sol = js_number(a1.unwrap_or(""));
            if !sol.is_finite() || sol <= 0.0 {
                return Err(usage("Give the SOL for the first buy, e.g. hassha quote 1"));
            }
            let terms: Terms = api.read(Read::Terms)?.decode()?;
            let site = api.read(Read::Quote(sol))?;
            let Some((curve, fees)) = from_terms(&terms) else {
                let why = if terms.protocol_fee_bps.is_none() || terms.creator_fee_bps.is_none() {
                    "The terms carry no fees, so no quote can be made."
                } else {
                    "The terms carry a figure the curve math cannot read, so no quote can be made."
                };
                return Err(Error::new(0, "NO_QUOTE", why));
            };
            // lamports as Math.round gives them; beyond u64 any curve sells out, so the cap changes nothing
            let lamports = js_round(sol * 1e9).min(u64::MAX as f64) as u128;
            let mine = units(buy_tokens(lamports, curve, fees), TOKEN_UNIT);
            if as_json {
                let both = format!(
                    r#"{{"site":{},"local":{{"tokens":{}}}}}"#,
                    site.text,
                    Value::from(mine.as_str())
                );
                line(out, &json::pretty(&both));
                return Ok(0);
            }
            let q: Quote = site.decode()?;
            let theirs = js_string(q.tokens);
            line(
                out,
                &format!(
                    "{} SOL at launch buys {} tokens, {}% of the supply",
                    js_string(sol),
                    tokens(q.tokens),
                    to_fixed(q.pct, 2)
                ),
            );
            let verdict = if mine == theirs {
                "the same as the site".to_string()
            } else {
                format!("the site answered {theirs}")
            };
            line(
                out,
                &format!("The curve math here gives {mine} tokens: {verdict}"),
            );
            line(
                out,
                &format!(
                    "Fees on the curve: {}% to pump.fun, {}% to the creator. The coin graduates at {} SOL.",
                    to_fixed(fees.protocol_bps as f64 / 100.0, 2),
                    to_fixed(fees.creator_bps as f64 / 100.0, 2),
                    js_string(terms.graduation_sol)
                ),
            );
            Ok(0)
        }
        "ticker" => {
            let Some(symbol) = a1.filter(|s| !s.is_empty()) else {
                return Err(usage("Give a ticker, e.g. hassha ticker HASH"));
            };
            let Some(c) =
                answer::<TickerCheck>(api.read(Read::TickerCheck(symbol))?, as_json, out)?
            else {
                return Ok(0);
            };
            let trade = if c.same_ticker == 1.0 {
                " already trades"
            } else {
                "s already trade"
            };
            let major = if c.major {
                ", and it copies a major's ticker"
            } else {
                ""
            };
            line(
                out,
                &format!(
                    "${}: {} coin{trade} under it{major}",
                    c.symbol,
                    js_string(c.same_ticker)
                ),
            );
            for x in &c.top {
                line(
                    out,
                    &format!(
                        "  {} {}  {}",
                        pad(&x.name, 24),
                        lpad(&mc(x.mcap), 9),
                        x.mint
                    ),
                );
            }
            Ok(0)
        }
        "terms" => {
            let Some(t) = answer::<Terms>(api.read(Read::Terms)?, as_json, out)? else {
                return Ok(0);
            };
            let (supply, curve_tokens) = (locale(t.supply, 3), locale(t.curve_tokens, 3));
            line(
                out,
                &format!("pump.fun: {supply} tokens, {curve_tokens} on the curve"),
            );
            let (protocol, creator) = (bps(t.protocol_fee_bps), bps(t.creator_fee_bps));
            line(
                out,
                &format!("Fees: {protocol} protocol, {creator} creator; Hassha adds none"),
            );
            line(
                out,
                &format!(
                    "A coin graduates at {} SOL. A first buy at launch can be up to {} SOL.",
                    js_string(t.graduation_sol),
                    js_string(t.max_dev_sol)
                ),
            );
            Ok(0)
        }
        "tools" => {
            if as_json {
                // a list with no tools prints as JSON.stringify(undefined) does
                let raw = api.tools_raw()?;
                let text = raw
                    .member("tools")
                    .map_or_else(|| "undefined".to_string(), |t| json::pretty(&t.text));
                line(out, &text);
                return Ok(0);
            }
            for x in api.tools()? {
                let first = x.description.split(". ").next().unwrap_or("");
                line(out, &format!("{} {first}", pad(&x.name, 16)));
            }
            Ok(0)
        }
        "call" => {
            let Some(name) = a1.filter(|n| !n.is_empty()) else {
                return Err(usage("Name a tool: hassha tools lists them."));
            };
            // the arguments go as written, once they read as JSON
            let args = a2.filter(|a| !a.is_empty()).unwrap_or("{}");
            if let Err(e) = serde_json::from_str::<Value>(args) {
                return Err(usage(format!("The tool's arguments are not JSON: {e}.")));
            }
            let Some(r) = answer::<ToolResult>(api.call_raw(name, args)?, as_json, out)? else {
                return Ok(0);
            };
            for c in &r.content {
                if let Some(text) = c.text.as_deref().filter(|t| !t.is_empty()) {
                    line(out, text);
                }
            }
            Ok(if r.is_error == Some(true) { 1 } else { 0 })
        }
        _ => {
            line(out, HELP);
            Ok(2)
        }
    }
}

// With --json the answer prints as the site sent it and None comes back; otherwise it is read into its type.
fn answer<T: DeserializeOwned>(
    raw: Raw,
    as_json: bool,
    out: &mut impl Write,
) -> Result<Option<T>, Error> {
    if as_json {
        line(out, &json::pretty(&raw.text));
        return Ok(None);
    }
    raw.decode().map(Some)
}

// Like console.log, a reader that went away (a closed pipe) is not an error.
fn line(out: &mut impl Write, s: &str) {
    let _ = writeln!(out, "{s}");
}

fn usage(message: impl Into<String>) -> Error {
    Error::new(0, "USAGE", message)
}

fn rows(out: &mut impl Write, coins: &[Coin], limit: usize, now: f64) {
    for c in coins.iter().take(limit) {
        line(out, &row(c, now));
    }
}

fn row(c: &Coin, now: f64) -> String {
    format!(
        "{} {} {} {} {}  {}",
        pad(&format!("${}", c.symbol), 12),
        pad(&c.name, 22),
        lpad(&mc(c.mcap), 9),
        lpad(&curve(c.curve_pct), 9),
        lpad(&ago(c.created_at, now), 5),
        short(c.mint.as_str(), 5)
    )
}

// pad and lpad count and cut in UTF-16 units, as JavaScript's string methods do.
fn pad(s: &str, n: usize) -> String {
    let len = utf16_len(s);
    if len > n {
        format!("{}…", utf16_slice(s, 0, n.saturating_sub(1)))
    } else {
        format!("{s}{}", " ".repeat(n - len))
    }
}

fn lpad(s: &str, n: usize) -> String {
    format!("{}{s}", " ".repeat(n.saturating_sub(utf16_len(s))))
}

// "graduated" once the curve sold out, the share sold before that.
fn curve(p: Option<f64>) -> String {
    match p {
        None => DASH.to_string(),
        Some(100.0) => "graduated".to_string(),
        Some(p) => pct(p, false),
    }
}

fn count(v: Option<f64>) -> String {
    v.map_or_else(|| DASH.to_string(), |v| locale(v, 3))
}

fn share(v: Option<f64>) -> String {
    v.map_or_else(|| DASH.to_string(), |v| format!("{}%", to_fixed(v, 2)))
}

fn bps(v: Option<f64>) -> String {
    v.map_or_else(
        || DASH.to_string(),
        |v| format!("{}%", to_fixed(v / 100.0, 2)),
    )
}

fn authority(off: Option<bool>) -> &'static str {
    match off {
        Some(true) => "off",
        Some(false) => "ON",
        None => DASH,
    }
}
