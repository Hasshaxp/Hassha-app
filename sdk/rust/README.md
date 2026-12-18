# hassha for Rust

The Hassha API from Rust: the pump.fun board, coin checks with the creator's record, holders and funder clusters, the
trade tape, market cap charts, launch quotes from pump.fun's bonding-curve math, and Hassha's MCP tools. Reads only:
nothing here signs, sends or holds a key. Launches and swaps are signed by the visitor's own wallet on the site.

It is a blocking client (ureq), the curve in exact integers, and the `hassha` command. It mirrors the TypeScript SDK in
`sdk/typescript`: the same reads, errors, retries, curve integers and command output.

## Install

The command:

```sh
cargo install --git https://github.com/Hasshaxp/Hassha-app hassha
```

The library, as a git dependency in `Cargo.toml`:

```toml
[dependencies]
hassha = { git = "https://github.com/Hasshaxp/Hassha-app" }
```

## Point it at a site

Every read goes to https://hassha.fun (`hassha::client::DEFAULT_BASE_URL`). To use another site, set it once for the library and the command:

```sh
export HASSHA_URL=https://hassha.example
```

or name it each time: `Client::new(Some("https://hassha.example"))`, `hassha board --url https://hassha.example`.

## Quickstart

```rust
use hassha::{mc, pct, spark, Client};

fn main() -> Result<(), hassha::Error> {
    let api = Client::new(None)?; // https://hassha.fun, or the site in HASSHA_URL

    // pump.fun coins furthest along their curve
    for coin in api.filling()?.coins.iter().take(5) {
        println!("${:<10} {:>9} {}", coin.symbol, mc(coin.mcap), pct(coin.curve_pct, false));
    }

    // one coin, its creator's record and its last 24 hours
    let read = api.coin("2chu7TJy2if1R234kBUdXgwA5YYN1ku56QYzQG2Qpump")?;
    let made = read.coin.audit.as_ref().and_then(|a| a.dev_mints);
    println!("{} made {:?} coins, {:?} buys today", read.coin.name, made, read.day.buys);

    // its market cap over the last day, as a spark line
    let chart = api.chart(&read.coin.mint, "1h", 24)?;
    let closes: Vec<f64> = chart.candles.iter().map(|c| c.close).collect();
    println!("{}", spark(&closes));
    Ok(())
}
```

The reads:

| Method | What it answers |
| --- | --- |
| `board()` | the newest pump.fun coins on their curve (`recent`) and the newest graduates |
| `filling()` | coins furthest along their curve, most sold first |
| `trending(window)`, `traded(window)`, `organic(window)` | 50 coins for "5m", "1h", "6h" or "24h" |
| `search(text)` | coins by name, ticker, or addresses separated by commas |
| `coin(mint)` | one coin, its creator's record and its last 24 hours |
| `chart(mint, interval, count)` | market cap candles in USD, 1 to 500 of them |
| `holders(mint)` | the top holders outside curves and pools, and wallets funded by the same wallet |
| `trades(mint)` | the newest trades with their wallet tags |
| `launched()` | coins launched through Hassha |
| `terms()` | what a pump.fun launch pays right now |
| `quote(sol)` | what a creator's first buy of `sol` gets at launch |
| `ticker_check(symbol)` | coins already trading under a ticker |
| `license()` | the token's contract once it is live, and the plans |
| `tools()`, `call(name, args)` | Hassha's MCP tools, over JSON-RPC |
| `icon_url(icon)` | a coin's icon path made absolute |

Figures the source could not give are `None`, never 0. Numbers are `f64` as they are on the site; times are
milliseconds since 1970.

## Errors and retries

Every method returns `Result<_, hassha::Error>`, and `Error` has a `status`, a `code` and a `message`:

```rust
match api.coin("not-a-mint") {
    // checked here, before anything is sent
    Err(e) if e.code == "INVALID_MINT" => eprintln!("{}", e.message),
    Err(e) => eprintln!("{} ({}, HTTP {})", e.message, e.code, e.status),
    Ok(read) => println!("{}", read.coin.name),
}
```

The codes are the site's own (`NOT_FOUND`, `RATE_LIMITED`, ...), `HTTP_<status>` when it gives none, `RPC_<code>` for
an MCP error, and the client's: `NO_BASE_URL`, `INVALID_MINT`, `INVALID_COUNT`, `NOT_JSON`, `TIMEOUT` and `NETWORK`.

A 429, a 5xx or a network error is asked again twice, after the site's `Retry-After` (60 seconds at most) or else 0.5 s,
then 1 s. Change that, or the 20 second timeout, on the client:

```rust
use std::time::Duration;

let api = hassha::Client::new(None)?
    .with_timeout(Duration::from_secs(5))
    .with_retries(0);
```

## The curve

pump.fun's bonding curve in whole numbers, SOL in lamports and tokens in raw units (6 decimals). Every function rounds
the way pump.fun's program rounds, and the tests check every case in `spec/curve-vectors.json`, which the TypeScript
reference writes. Nothing here needs the network.

```rust
use hassha::curve::{buy_tokens, from_terms, progress_bps, units, LAMPORTS_PER_SOL, LAUNCH, LAUNCH_FEES, TOKEN_UNIT};

// a creator's first buy of 1 SOL at launch
let tokens = buy_tokens(LAMPORTS_PER_SOL, LAUNCH, LAUNCH_FEES);
assert_eq!(units(tokens, TOKEN_UNIT), "34199203.154141");

// the same buy on the curve and fees pump.fun has right now, read through the site
let (curve, fees) = from_terms(&api.terms()?).expect("the terms carry fees");
let now = buy_tokens(LAMPORTS_PER_SOL, curve, fees);

// how far a coin is through its curve, in basis points
let bps = progress_bps(curve, LAUNCH.real_tokens);
```

Also there: `fee`, `buy_cost` (lamports for an exact number of tokens), `sell_proceeds`, `after_buy`, `market_cap`
(`None` for a curve with no virtual tokens) and `graduated`. The math is `u128` and exact for any amount that fits in a
`u64`, which every pump.fun amount does.

## The command

```text
hassha <command> [args] [--url <site>] [--json]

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

The site is https://hassha.fun, or the one --url or the HASSHA_URL environment variable names.
```

```text
$ hassha quote 1
1 SOL at launch buys 34.20M tokens, 3.42% of the supply
The curve math here gives 34199203.154141 tokens: the same as the site
Fees on the curve: 0.95% to pump.fun, 0.30% to the creator. The coin graduates at 85.005 SOL.
```

`--json` prints the site's answer as it came. The exit code is 0, 1 for an error (printed as `hassha: <message>`) or an
MCP tool that answered with one, and 2 for an unknown command. The command's lines are the TypeScript `hassha`
command's, character for character.

## Develop

```sh
cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
```

The client and command tests run against a fake site on 127.0.0.1; nothing reaches a real one.

## License

MIT
