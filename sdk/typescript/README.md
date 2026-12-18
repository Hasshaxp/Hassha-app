# @hassha/sdk

The Hassha API from TypeScript and the `hassha` CLI. It covers:
- the pump.fun board, the coins filling their curve, and trending;
- a coin with its creator's record, holders with funder clusters, and the trade tape with wallet tags;
- market cap charts;
- launch terms and quotes from pump.fun's curve math, and the ticker check;
- Hassha's MCP tools.

It only reads, never signs or holds a key, and has no runtime dependencies. It needs Node 18 or newer.

## Install

```sh
git clone https://github.com/Hasshaxp/Hassha-app
(cd Hassha-app/sdk/typescript && npm install && npm run build)
npm install ./Hassha-app/sdk/typescript   # from your own project
```

## Use

```ts
import { Hassha, HasshaError, buyTokens, units, mc } from "@hassha/sdk";

const hassha = new Hassha(); // https://hassha.fun, or { baseUrl } / HASSHA_URL for another site

const { recent, graduated } = await hassha.board();
const { coin, day } = await hassha.coin(recent[0].mint);
console.log(`$${coin.symbol} ${mc(coin.mcap)}, creator made ${coin.audit?.devMints} coins`);

const chart = await hassha.chart(coin.mint, "1m", 60); // market cap candles in USD
const { holders, clusters } = await hassha.holders(coin.mint);
const { trades } = await hassha.trades(coin.mint);

try {
  await hassha.coin("not-a-mint");
} catch (e) {
  if (e instanceof HasshaError) console.log(e.code); // INVALID_MINT, before any request
}
```

| Call | Answers |
|---|---|
| `board()` | pump.fun's newest coins on their curve (`recent`) and newest graduates (`graduated`) |
| `filling()` | coins furthest along their curve, most sold first |
| `trending(w)`, `traded(w)`, `organic(w)` | 50 coins for `5m`, `1h`, `6h` or `24h` |
| `search(q)` | coins by name, ticker or addresses |
| `coin(mint)` | one coin, its last 24 hours and its creator's record |
| `chart(mint, interval, count)` | market cap candles, `1s` to `1w`, 1 to 500 of them |
| `holders(mint)` | the top holders outside the curve and pools, and funder clusters |
| `trades(mint)` | the newest 50 trades with wallet tags |
| `launched()` | coins launched through Hassha |
| `terms()`, `quote(sol)`, `tickerCheck(symbol)` | launch fees and curve, a first buy, a ticker's twins |
| `license()` | `$HASH`'s contract once live, and the plans |
| `tools()`, `call(name, args)` | Hassha's MCP tools |

Options: `baseUrl`, `fetch`, `timeoutMs` (20,000 by default) and `retries` (2 by default; it asks again after a 429 or a
5xx, honouring `Retry-After`).

## The curve

```ts
import { LAUNCH, LAUNCH_FEES, buyTokens, buyCost, sellProceeds, afterBuy, marketCap, progressBps, units } from "@hassha/sdk";

const tokens = buyTokens(1_000_000_000n, LAUNCH, LAUNCH_FEES); // 34199203154141n raw
units(tokens, 1_000_000n);                                    // "34199203.154141"
const later = afterBuy(LAUNCH, 400_000_000_000_000n);         // after 400M tokens sold
progressBps(later);                                           // 5043n, 50.43% through the curve
units(marketCap(later), 1_000_000_000n);                      // the market cap in SOL
```

Everything is `bigint`: lamports and raw token units (6 decimals). See [../../docs/curve.md](../../docs/curve.md).

## CLI

```sh
npx hassha board | filling | trending 24h | coin <mint> | holders <mint> | tape <mint> | chart <mint> 1h
npx hassha quote 1 | ticker HASH | terms | tools | call dev_buy '{"sol":1}'
```

The site is https://hassha.fun; `--url <site>` (or `HASSHA_URL`) picks another, and `--json` prints the raw answer.
