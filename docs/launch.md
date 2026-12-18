# Launching a coin

![The launch, frame by frame](../assets/02-timesheet.webp)

A coin on Hassha starts as **one transaction**: pump.fun's `create_v2` plus the creator's first buy. It is signed by
the creator's own wallet on the Hassha site. The SDKs in this repository never build, sign or send a launch; they read
the terms and quote the first buy, so you know what a launch costs before you open the site.

## What happens on the site

1. **Name, ticker, picture and links.** The ticker check (`tickerCheck(symbol)`) shows which coins already trade under
   it and whether it copies a major's ticker.
2. **The first buy.** Pick 0 to 50 SOL. The quote is pump.fun's curve math: 1 SOL buys 34,199,203.154141 tokens, 3.42%
   of the supply. See [curve.md](curve.md).
3. **Metadata.** The name, ticker, picture and links are written to Arweave, signed with a key made for that file
   alone. The launch is checked against that file before it is built.
4. **The coin's own key.** It is made in the browser for that one launch. It signs once and is forgotten, so nobody,
   Hassha included, ever holds it.
5. **One transaction.** The create and the first buy go in one transaction with a lookup table and a priority fee.
6. **A dry run.** The transaction runs once on Solana before the wallet asks for anything. If the wallet is short of SOL
   or the name runs too long, you see why before anything is signed.
7. **Your wallet signs.** Then the site sends it and follows it until it lands.

## What it pays

- **pump.fun:** 0.95% of every curve trade, read live from pump.fun's accounts (`terms()`).
- **The creator:** 0.30% of every curve trade.
- **Hassha:** nothing on launches, and nothing on swaps.

A coin graduates into a pool when the last of its 793.1M curve tokens sells, at about 85 SOL in the curve.

```sh
$ hassha quote 1
1 SOL at launch buys 34.20M tokens, 3.42% of the supply
The curve math here gives 34199203.154141 tokens: the same as the site
Fees on the curve: 0.95% to pump.fun, 0.30% to the creator. The coin graduates at 85.005 SOL.
```

## The launched shelf

Coins launched through Hassha are listed by `launched()`, newest first. The shelf is read from Arweave's index and
checked against Solana, so a coin only appears there if it really launched from the site.
