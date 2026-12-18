# hassha for Python

The Hassha API from Python. You get the pump.fun board, coin checks with the creator's record, holders and the wallets funded by the same wallet, the trade tape with wallet tags, market cap charts, launch quotes from pump.fun's bonding curve math, and the tools Hassha's MCP server offers agents. The `hassha` command prints the same in a terminal.

Nothing in this package signs, sends or holds a key. Launches and swaps happen on the Hassha site, signed by your own wallet.

Python 3.9 or newer, standard library only.

## Install

```sh
pip install "git+https://github.com/Hasshaxp/Hassha-app#subdirectory=sdk/python"
```

## Point it at the site

The client talks to https://hassha.fun. To point it at another site, pass `base_url` or set it once in the environment:

```sh
export HASSHA_URL=https://hassha.example
```

## Quickstart

```python
from hassha import Hassha, HasshaError, mc, pct, short

api = Hassha()  # https://hassha.fun, or Hassha(base_url="https://hassha.example")

for coin in api.board()["recent"][:5]:
    print(coin["symbol"], mc(coin["mcap"]), short(coin["mint"]))

mint = "<a pump.fun coin's address>"
read = api.coin(mint)
print(read["coin"]["name"], pct(read["day"]["priceChange"]))

try:
    api.coin("not-a-mint")
except HasshaError as e:
    print(e.code, e.status, e.message)  # INVALID_MINT 0 That is not a Solana token address ...
```

Every answer is the site's JSON as dicts and lists. Dollar figures are USD, SOL figures are whole SOL, token amounts are whole tokens and times are milliseconds since 1970. A figure the source could not give is `None`, never 0.

| Method | What you get |
| --- | --- |
| `board()` | the newest pump.fun coins still on their curve (`recent`) and the newest graduates (`graduated`) |
| `filling()` | coins furthest along their curve, most sold first |
| `trending(window="1h")`, `traded(...)`, `organic(...)` | 50 coins for a window: `5m`, `1h`, `6h` or `24h` |
| `search(query)` | coins by name or ticker, or by addresses separated by commas |
| `coin(mint)` | one coin with its creator's record and its last 24 hours |
| `chart(mint, interval="5m", count=150)` | market cap candles in USD, oldest first: `1s` to `1w`, 1 to 500 candles |
| `holders(mint)` | the largest holders, and the wallets first funded by the same wallet |
| `trades(mint)` | the newest trades, each wallet tagged (sniper, insider, bundler, ...) |
| `launched()` | coins launched through Hassha, newest first |
| `terms()` | what a pump.fun launch pays right now |
| `quote(sol)` | what a creator's first buy of `sol` gets at launch |
| `ticker_check(symbol)` | the coins already trading under a ticker, and whether it copies a major's |
| `license()` | $HASH's contract once it is live, and the Open and Pro plans |
| `tools()`, `call(name, args)` | the MCP tools, and running one of them |
| `icon_url(icon)` | a coin's icon path made absolute |

`Hassha(base_url=None, timeout=20.0, retries=2, transport=None)`. A 429, a 5xx or a network failure is asked again up to `retries` times, waiting the server's Retry-After (60 seconds at most) or 0.5 s, 1 s, 2 s and so on. `transport` replaces urllib, for tests or a proxy: `transport(method, url, headers, body, timeout)` answers `(status, headers, body)`.

A refusal raises `HasshaError` with `.status`, `.code` and `.message`:

| Code | When |
| --- | --- |
| `INVALID_MINT`, `INVALID_COUNT` | a bad address or candle count, caught before any request |
| `NO_BASE_URL` | no site address given |
| the API's own (`NOT_FOUND`, `RATE_LIMITED`, ...) or `HTTP_<status>` | the site said no |
| `NOT_JSON` | the site answered with something that is not JSON |
| `TIMEOUT`, `NETWORK` | no answer in time, or the site could not be reached |
| `RPC_<code>` | an MCP tool call came back with an error |

## Curve math

pump.fun's bonding curve in whole numbers: SOL in lamports and tokens in raw units (6 decimals). Every function rounds the way pump.fun's program rounds, so a quote here is the quote the Hassha site shows.

```python
from hassha import LAMPORTS_PER_SOL, LAUNCH, LAUNCH_FEES, TOKEN_UNIT, Hassha, buy_tokens, from_terms, units

# a creator's first buy of 1 SOL on a brand new coin
tokens = buy_tokens(1 * LAMPORTS_PER_SOL, LAUNCH, LAUNCH_FEES)
print(units(tokens, TOKEN_UNIT))  # 34199203.154141

# the same against the curve and fees the site reports right now
curve, fees = from_terms(Hassha().terms())
print(units(buy_tokens(LAMPORTS_PER_SOL // 10, curve, fees), TOKEN_UNIT))
```

The functions are `fee`, `buy_tokens`, `buy_cost`, `sell_proceeds`, `after_buy`, `market_cap`, `progress_bps`, `graduated`, `units` and `from_terms`, with `Curve` and `Fees` as frozen dataclasses. They take `int` only; a `float` raises `TypeError`, so no rounding slips in. The tests check every case in [`spec/curve-vectors.json`](../../spec/curve-vectors.json), the file every Hassha SDK is checked against.

The format helpers write numbers the way the site does: `usd(14545.1)` is `$14.5K`, `mc(1204000)` is `$1.204M`, `pct(3.4199)` is `+3.4%`, `tokens(34199203.154141)` is `34.20M`, `short(address, 5)` is `2chu7…Qpump`, `ago(ms)` is `5h`, and `spark(values)` is `▁▅█`. Unknown stays `—`.

## The hassha command

```sh
hassha board                 # the newest pump.fun coins on their curve
hassha board graduated       # the newest graduates
hassha filling               # coins furthest along their curve
hassha trending 24h          # coins trending on Solana: 5m, 1h, 6h or 24h
hassha search pepe           # coins by name, ticker or address
hassha coin <mint>           # one coin, its last 24 hours and its creator's record
hassha holders <mint>        # the top holders and wallets funded by the same wallet
hassha tape <mint>           # the newest trades with their wallet tags
hassha chart <mint> 1h       # market cap candles
hassha quote 1               # what a first buy of 1 SOL gets at launch
hassha ticker HASH           # coins already trading under a ticker
hassha terms                 # what a pump.fun launch pays right now
hassha tools                 # the MCP tools Hassha offers agents
hassha call <tool> '{"coin":"<mint>"}'
```

The site is https://hassha.fun, or the one `--url https://hassha.example` or `HASSHA_URL` names. `--json` prints the raw answer. `python -m hassha` runs the same command. The exit code is 0 when done, 1 when the site refused or the command failed, 2 for an unknown command.

```
$ hassha quote 1
1 SOL at launch buys 34.20M tokens, 3.42% of the supply
The curve math here gives 34199203.154141 tokens: the same as the site
...
```

## Develop

```sh
cd sdk/python
python -m pip install pytest
python -m pytest -q
```

## License

MIT
