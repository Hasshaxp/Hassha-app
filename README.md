<p align="center"><img src="assets/hero.webp" alt="Hassha, launch and trade Solana coins" width="100%"></p>

<p align="center">
  <a href="https://github.com/Hasshaxp/Hassha-app/actions/workflows/ci.yml"><img src="https://github.com/Hasshaxp/Hassha-app/actions/workflows/ci.yml/badge.svg" alt="SDK tests"></a>
  <a href="https://github.com/Hasshaxp/Hassha-app/actions/workflows/codeql.yml"><img src="https://github.com/Hasshaxp/Hassha-app/actions/workflows/codeql.yml/badge.svg" alt="CodeQL"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-3a44ff" alt="MIT license"></a>
  <img src="https://img.shields.io/badge/SDKs-TypeScript%20%C2%B7%20Python%20%C2%B7%20Go%20%C2%B7%20Rust-04050e" alt="TypeScript, Python, Go and Rust">
</p>

# Hassha

**The launchpad and trading terminal for pump.fun, installable as an app.** Launch a coin from your own wallet in one
transaction, see who made it and who holds it, and trade it from its first block.

**https://hassha.fun** &nbsp;·&nbsp; `$HASH` `7iabZ5hSTV5VCAVVnwg9iJv7pD4hGjd2kGHiXnFdpump` &nbsp;·&nbsp; [@Hasshacom](https://x.com/Hasshacom)

This repository holds Hassha's open SDKs. It has clients in **TypeScript, Python, Go and Rust** for every public read
the site runs on. It carries pump.fun's bonding curve in exact integers, matched to the site's own quotes. It ships a
`hassha` CLI in every language, and Hassha's MCP tools for agents. The SDKs only read: nothing here signs, sends or
holds a key.

Hassha (発射) is Japanese for a launch, the moment of liftoff.

## What Hassha does

![The app, in its field guide](assets/03-layout.webp)

- **Launch from your own wallet.** pump.fun's `create_v2` and your first buy go out as one transaction. Solana runs it
  once as a dry run before your wallet asks for anything. Hassha adds no fee. See [docs/launch.md](docs/launch.md).
- **Four live lists.** Just launched, filling the curve, graduated and trending, read every 12 to 30 seconds.
- **The coin check.** Who made the coin, how many coins that wallet made and how many graduated. Who holds it,
  outside the curve and the pools. Wallets first funded by the same wallet, grouped as clusters. See
  [docs/coin-check.md](docs/coin-check.md).
- **The trade tape.** The newest 50 trades, each with the wallet behind it, and sniper, insider and bundler tags on the
  row.
- **Market cap charts** from 1 second to 1 week.
- **Buy and sell** from a quote that shows its route and fee; your own wallet signs every swap.
- **An app.** It installs from the browser on a Mac, a Windows PC, an iPhone or an Android, and opens straight into the
  console.
- **Agents.** Hassha's MCP server gives any agent the board, the coin check, holders, trending and launch quotes, with
  no way to sign or trade. See [docs/mcp.md](docs/mcp.md).

## What is in this repository

| Folder | What it holds |
|---|---|
| [`sdk/typescript`](sdk/typescript) | `@hassha/sdk`: the client, the curve, the formats and the `hassha` CLI. The reference implementation. |
| [`sdk/python`](sdk/python) | `hassha` for Python 3.9 and newer, standard library only. |
| [`sdk/go`](sdk/go) | `github.com/Hasshaxp/Hassha-app/sdk/go`, standard library only. |
| [`sdk/rust`](sdk/rust) | the `hassha` crate and CLI. |
| [`spec`](spec) | `curve-vectors.json`, which every SDK must match, and the script that writes it. |
| [`docs`](docs) | the API, the curve, the coin check, launching, MCP and `$HASH`. |
| [`examples`](examples) | a curl tour, a board watcher and a first-buy table. |

## Quickstart

Every SDK talks to **https://hassha.fun**. Pass another address in its options, or set `HASSHA_URL`, to point it
elsewhere.

### The CLI

```sh
hassha board              # the newest pump.fun coins on their curve
hassha filling            # coins furthest along their curve
hassha coin <mint>        # one coin and its creator's record
hassha holders <mint>     # the top holders and funder clusters
hassha tape <mint>        # the newest trades with wallet tags
hassha chart <mint> 1h    # market cap candles
hassha quote 1            # what a 1 SOL first buy gets at launch
hassha ticker HASH        # coins already trading under a ticker
hassha tools              # the MCP tools agents get
```

```text
$ hassha quote 1
1 SOL at launch buys 34.20M tokens, 3.42% of the supply
The curve math here gives 34199203.154141 tokens: the same as the site
Fees on the curve: 0.95% to pump.fun, 0.30% to the creator. The coin graduates at 85.005 SOL.
```

### TypeScript

```sh
git clone https://github.com/Hasshaxp/Hassha-app
(cd Hassha-app/sdk/typescript && npm install && npm run build)
npm install ./Hassha-app/sdk/typescript   # from your own project
```

```ts
import { Hassha, buyTokens, units, mc } from "@hassha/sdk";

const hassha = new Hassha(); // https://hassha.fun
const { recent } = await hassha.board();
for (const c of recent.slice(0, 5)) console.log(`$${c.symbol} ${mc(c.mcap)} ${c.curvePct}%`);

const tokens = buyTokens(1_000_000_000n);          // 1 SOL at launch, in raw units
console.log(units(tokens, 1_000_000n));            // "34199203.154141"
```

### Python

```sh
pip install "git+https://github.com/Hasshaxp/Hassha-app#subdirectory=sdk/python"
```

```python
from hassha import Hassha, buy_tokens, units, TOKEN_UNIT

hassha = Hassha()  # https://hassha.fun
coin = hassha.coin("<mint>")["coin"]
print(coin["symbol"], coin["mcap"], coin["audit"]["devMints"])
print(units(buy_tokens(1_000_000_000), TOKEN_UNIT))  # 34199203.154141
```

### Go

```sh
go get github.com/Hasshaxp/Hassha-app/sdk/go
go install github.com/Hasshaxp/Hassha-app/sdk/go/cmd/hassha@latest
```

### Rust

```sh
cargo install --git https://github.com/Hasshaxp/Hassha-app hassha
```

Each SDK folder has its own README with the full list of calls.

## pump.fun's curve, exactly

![One launch, frame by frame](assets/02-timesheet.webp)

A launch quote is integer math on the curve's reserves, rounded the way pump.fun's program rounds:

```
input  = (lamports - 1) * 10000 / (10000 + protocolBps + creatorBps)
tokens = min(input * virtualTokens / (virtualSol + input), realTokens)
```

For a 1 SOL first buy on a new coin that is 34,199,203.154141 tokens, 3.42% of the supply. That matches the site's own
quote to the last digit, as do 0.1, 5 and 50 SOL. Buys by tokens, sales, the curve after a buy, market cap and progress
are in every SDK too, with more than 400 shared vectors in [`spec/curve-vectors.json`](spec/curve-vectors.json).
[docs/curve.md](docs/curve.md) has every rule.

## Who made it, and who holds it

![The creator check](assets/05-creator.webp)

`coin(mint)` answers the creator's record: coins made, coins graduated, what the creator holds now, and whether mint and
freeze authority are off. `holders(mint)` lists the largest holders outside the curve and the pools, with the clusters
of wallets first funded by the same wallet. `trades(mint)` is the tape, with each wallet's tags.

![The tape](assets/04-tape.webp)

## $HASH and Hassha Pro

![The curve plate](assets/06-curve.webp)

`$HASH` (`7iabZ5hSTV5VCAVVnwg9iJv7pD4hGjd2kGHiXnFdpump`, on pumpfun) is the license for Hassha Pro, open to any wallet holding
250,000. Pro gets 200 questions a day to Ask Hassha
and 1,500 MCP calls an hour, and its launches lead the Launched on Hassha shelf. Launching, trading and every coin check
stay free for everyone. `license()` answers the same contract. See [docs/pro.md](docs/pro.md).

## Development

```sh
cd sdk/typescript && npm install && npm run build && npm test
cd sdk/python && python -m pytest -q
cd sdk/go && go vet ./... && go test ./...
cd sdk/rust && cargo clippy --all-targets -- -D warnings && cargo test
```

CI runs all four on every push: TypeScript on Node 18, 20 and 22, Python 3.9, 3.12 and 3.14, Go, and Rust with
clippy. It also checks that the vectors are exactly what the reference writes. See [CONTRIBUTING.md](CONTRIBUTING.md).

## Security

The SDKs only read. On the site your own wallet signs every launch and swap, and Hassha never holds a key that can move
funds. Report a vulnerability privately from the Security tab; see [SECURITY.md](SECURITY.md).

## License

[MIT](LICENSE). Hassha builds on pump.fun's public program and is not affiliated with pump.fun.
