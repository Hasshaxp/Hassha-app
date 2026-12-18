# The coin check

![The creator check, set as type](../assets/05-creator.webp)

Before a buy, the Hassha site shows who made a coin, who holds it and who is trading it. The same reads are in every
SDK and CLI.

## Who made it: `coin(mint)`

From the coin's `audit`:

- `dev`: the wallet that created the coin.
- `devMints`: how many coins that wallet made.
- `devMigrations`: how many of those graduated.
- `devPct`: how much of this coin the creator holds now.
- `topHoldersPct`: the top 10 holders' share of the supply.
- `mintAuthorityOff` and `freezeAuthorityOff`: whether anyone can still mint more of the coin or freeze a holder's
  tokens.

```text
$ hassha coin pumpCmXqMfrsAkQ5r49WcJnRayYRqmXz6ae8H7H9Dfn
$PUMP  Pump  pumpCm…7H9Dfn
Market cap $892.3M  24h +0.4%  liquidity $29.72M  holders 476,860
Curve —  age 525d  buys 98,796  sells 98,983
Creator ETFtB…rqoGh: 1 coin made, — graduated, holds — of this one
Top 10 hold 59.82%  mint authority off  freeze authority off
```

That is pump.fun's own token, read on 2026-12-18. A dash is a figure the source did not give; it is never shown as 0.

## Who holds it: `holders(mint)`

The largest holders **outside the curve and the pools**, so the top 10's share counts wallets only, the way a buyer
needs it. Each holder carries the wallet that first funded it.

Two or more holders first funded by the same wallet form a **cluster**. One person spread across five wallets shows up
as one group with its combined share. On an older, widely held coin a shared funder is often an exchange, so weigh
clusters on young coins. `fundersKnown` says how many holders have a known funder; with 0, no clusters means unknown,
not none.

## Who is trading it: `trades(mint)`

The newest 50 trades, each with its SOL, its dollars and the wallet behind it. Wallets the source already marks carry
their tags on the row: `sniper`, `insider`, `bundler`, `dev`, `creator`, `kol` and `smart`. Every trade links its
transaction (`tx`).

![The tape on a cel](../assets/04-tape.webp)

## The chart: `chart(mint, interval)`

Market cap candles in USD from 1 second to 1 week, oldest first. See [api.md](api.md#a-chart).
