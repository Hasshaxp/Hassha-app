# pump.fun's bonding curve

![One launch, frame by frame](../assets/02-timesheet.webp)

Every pump.fun coin has one billion tokens. 793.1 million of them sell on a bonding curve, where the price rises with
every buy. When the last of them sells, the coin graduates into a pool and trades there. The SDKs carry the curve in
whole numbers so a quote can be made, checked and tested without floating point.

## Units

- SOL in **lamports**: 1 SOL = 1,000,000,000.
- Tokens in **raw units**: 6 decimals, 1 token = 1,000,000.
- Fees in **basis points**: 1 bp = 0.01%.

## A new coin

These are the reserves pump.fun's global account gives a new coin, as `/api/launch?action=terms` reads them:

| | Raw | Whole |
|---|---|---|
| virtual SOL | 30,000,000,000 | 30 SOL |
| virtual tokens | 1,073,000,000,000,000 | 1,073,000,000 |
| real tokens (for sale) | 793,100,000,000,000 | 793,100,000 |
| supply | 1,000,000,000,000,000 | 1,000,000,000 |

On a curve trade pump.fun keeps **0.95%** and pays the coin's creator **0.30%**. Hassha adds nothing.

## The rules, exactly

```
fee(amount, bps)  = ceil(amount * bps / 10000)

buyTokens(lamports):
  input  = (lamports - 1) * 10000 / (10000 + protocolBps + creatorBps)
  tokens = min(input * virtualTokens / (virtualSol + input), realTokens)

buyCost(tokens):
  n    = min(tokens, realTokens)
  sol  = n * virtualSol / (virtualTokens - n) + 1
  cost = sol + fee(sol, protocolBps) + fee(sol, creatorBps)

sellProceeds(tokens):
  sol      = tokens * virtualSol / (virtualTokens + tokens)
  proceeds = sol - fee(sol, protocolBps) - fee(sol, creatorBps)

afterBuy(tokens):            the curve after a buy of exactly `tokens`
  n = min(tokens, realTokens)
  virtualSol    += n * virtualSol / (virtualTokens - n) + 1
  virtualTokens -= n
  realTokens    -= n

marketCap   = virtualSol * supply / virtualTokens          (lamports)
progressBps = (793,100,000,000,000 - realTokens) * 10000 / 793,100,000,000,000
```

Every division is integer division, rounding down. The `- 1` in a buy and the `+ 1` in a cost are pump.fun's own: they
keep a trade from ever taking a lamport more than it paid for.

## Worked example: a 1 SOL first buy

```
input  = (1,000,000,000 - 1) * 10000 / 10125          = 987,654,320
tokens = 987,654,320 * 1,073,000,000,000,000 / (30,000,000,000 + 987,654,320)
       = 34,199,203,154,141 raw                        = 34,199,203.154141 tokens
share  = 3.42% of the supply
```

That is exactly what the Hassha site quotes for 1 SOL. The vectors also hold the site's quotes for 0.1 SOL
(3,520,918.746848 tokens), 5 SOL (151,660,777.334045) and 50 SOL (667,496,111.968053).

## Fees change with the market cap

pump.fun's fee schedule can set lower rates as a coin's market cap grows. The launch rates above are the ones a new coin
pays; for a coin further along, pass the rates that apply to it. The vectors test three sets: the launch rates, no
creator fee, and a lower tier.

## The vectors

`spec/curve-vectors.json` is written by the TypeScript reference (`node spec/generate-vectors.mjs`) and holds 210 buys
by SOL, 96 buys by tokens, 72 sales, 30 fees, five curve states from launch to graduated, and the curve after eight
buys. Every SDK reads it in its tests and must give the same integers; CI fails when the file is not exactly what the
reference writes.
