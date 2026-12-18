# The Hassha API

Every read the Hassha site runs on is a public `GET` on the site itself. Answers are JSON. Dollar figures are USD, SOL
figures are whole SOL, token amounts are whole tokens, times are milliseconds since 1970 (candle times are seconds). A
figure the source could not give is `null`, never `0`.

The site is **https://hassha.fun**. The SDKs talk to it by default; their `baseUrl` option or the `HASSHA_URL`
environment variable points them elsewhere.

## Errors

A refusal is `{ "error": "<a sentence>", "code": "<CODE>" }` with its HTTP status.

| Status | Code | When |
|---|---|---|
| 400 | `INVALID_MINT`, `INVALID_WINDOW`, `INVALID_INTERVAL`, `INVALID_COUNT`, `INVALID_QUERY`, `UNKNOWN_OP` | the request names something that is not valid |
| 404 | `NOT_FOUND` | no coin lives at that address |
| 405 | `METHOD` | a read was sent as anything but `GET` |
| 429 | `RATE_LIMITED` | too many calls from one address in a minute; wait and ask again |
| 502, 503 | varies | a source behind the site paused; ask again in a moment |

The SDKs check a mint address and a candle count before sending anything, and ask again after a 429 or a 5xx (twice
by default, waiting for `Retry-After` when the site names one).

## Market: `/api/market?op=...`

| op | Query | Answer | Calls a minute |
|---|---|---|---|
| `gems` | | `{ coins, recent, graduated, at }`: pump.fun's newest coins on their curve, then its newest graduates | 120 |
| `stretch` | | `{ coins, at }`: coins on the board furthest along their curve, most sold first | 120 |
| `trending` | `w` = `5m` `1h` `6h` `24h` | `{ window, coins, at }`: the 50 coins trending on Solana | 120 |
| `traded` | `w` | `{ window, coins, at }`: the 50 most traded coins | 120 |
| `organic` | `w` | `{ window, coins, at }`: the 50 coins with the most organic trading | 120 |
| `search` | `q` = text, or addresses separated by commas | `{ coins }` | 120 |
| `coin` | `m` = mint | `{ coin, day, at }`: one coin and its last 24 hours | 120 |
| `chart` | `m`, `i` = `1s` `15s` `1m` `5m` `15m` `30m` `1h` `4h` `1d` `1w`, `n` = 1 to 500 | `{ mint, interval, unit: "mcap", candles, at }` | 120 |
| `holders` | `m` | `{ mint, total, supply, holders, top10Pct, fundersKnown, clusters, clustered, skipped, at }` | 60 |
| `trades` | `m` | `{ mint, trades, at }`: the newest 50 trades | 180 |
| `launched` | | `{ coins, indexed, at }`: coins launched through Hassha, newest first | 60 |

### A coin

```json
{
  "mint": "…pump", "symbol": "…", "name": "…", "icon": "/api/icon?m=…",
  "price": 0.0000145, "mcap": 14545.12, "fdv": 14545.12, "liquidity": 5220.4, "holders": 233,
  "change": { "m5": 9.7, "h1": 224.0, "h6": null, "h24": 224.0 },
  "volume": { "h1": 41000.2, "h24": 72400.9 },
  "curvePct": 92.2, "launchpad": "pump.fun", "createdAt": 1797566000000, "dev": "…",
  "mayhem": false, "supply": 999997363.4,
  "links": { "x": "https://x.com/…", "telegram": null, "website": null },
  "audit": { "devMints": 21, "devMigrations": null, "devPct": 0, "topHoldersPct": 50.02,
             "mintAuthorityOff": true, "freezeAuthorityOff": true }
}
```

- `curvePct` is the share of the bonding curve sold, and 100 once the coin graduated into a pool.
- `dev` is the wallet that created the coin.
- In `audit`, `devMints` and `devMigrations` count the coins that wallet made and how many of them graduated.
- `mayhem` marks a pump.fun Mayhem mode coin, minted with a second billion for pump.fun's trading agent.

### A chart

Charts are in **market cap**, not token price: a pump.fun trader reads a coin as $15K or $890M, not as $0.0000145.
`open`, `high`, `low` and `close` are the coin's market cap in USD, `volume` is the USD traded in the candle, and
`time` is the candle's start in seconds.

### Holders and clusters

The largest holders outside the curve and the pools, each with the wallet that first funded it. A **cluster** is two or
more of these holders first funded by the same wallet. `fundersKnown` says how many listed holders have a known first
funder; with 0, "no clusters" means unknown. Shares are percent of the whole supply. See [coin-check.md](coin-check.md).

### The trade tape

Each trade is `{ t, side, usd, sol, amount, price, wallet, tx, tags }`. `tags` is any of `sniper`, `insider`,
`bundler`, `dev`, `creator`, `kol` and `smart`, as the source marks the wallet.

## Launch: `/api/launch?action=...`

| action | Query | Answer | Calls a minute |
|---|---|---|---|
| `terms` | | `{ venue, protocolFeeBps, creatorFeeBps, holderRewards, createV2, supply, curveTokens, virtualSol, virtualTokens, graduationSol, maxDevSol, at }` | 120 |
| `quote` | `sol` = 0 to 50 | `{ sol, tokens, pct }`: what a creator's first buy gets at launch | 120 |
| `check` | `symbol` = 1 to 10 letters or digits | `{ symbol, major, sameTicker, top, at }`: coins already trading under the ticker | 60 |

The fees in `terms` are read from pump.fun's own accounts. The quote is pump.fun's curve math; the SDKs carry the
same math (see [curve.md](curve.md)), and their launch quotes match the site's to the last digit.

Building and sending a launch (`POST`) is only prepared for the Hassha site itself, where the visitor's wallet signs it.
See [launch.md](launch.md).

## License: `/api/license?action=check`

`{ contract, live, ticker, x, token, proMin, plans: { open, pro }, at }`. `contract` is `$HASH`'s address,
`7iabZ5hSTV5VCAVVnwg9iJv7pD4hGjd2kGHiXnFdpump`. See [pro.md](pro.md).

## MCP: `POST /api/mcp`

Hassha as an MCP server: Streamable HTTP with JSON answers and no session. See [mcp.md](mcp.md).
