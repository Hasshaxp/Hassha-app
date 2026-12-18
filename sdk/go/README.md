# Hassha for Go

The Hassha API from Go: the pump.fun board, coin checks, holders and funder clusters, the trade tape, market cap
charts, launch quotes from pump.fun's bonding-curve math, and Hassha's MCP tools. A `hassha` command for the terminal
comes with it. Standard library only.

It only reads. Nothing here signs, sends or holds a key, and no function asks for one. Launches and swaps are signed by
the visitor's own wallet on the Hassha site.

The package mirrors the TypeScript SDK (`@hassha/sdk`). It makes the same requests, returns the same errors, retries
the same way, gives the same curve integers and prints the same lines.

## Install

```sh
go get github.com/Hasshaxp/Hassha-app/sdk/go
go install github.com/Hasshaxp/Hassha-app/sdk/go/cmd/hassha@latest
```

Go 1.21 or newer. The import path ends in `/go`, and the package is named `hassha`:

```go
import hassha "github.com/Hasshaxp/Hassha-app/sdk/go"
```

## The site address

Every call goes to https://hassha.fun (`hassha.DefaultBaseURL`). To point it at another site, set its address once:

```sh
export HASSHA_URL=https://hassha.example
```

Or pass it in code with `hassha.Options{BaseURL: "https://hassha.example"}`. `BaseURL` wins over `HASSHA_URL`.
An address that is not `http://` or `https://` makes `New` return an error with the code `NO_BASE_URL`.

## Quickstart

```go
package main

import (
	"context"
	"errors"
	"fmt"
	"log"
	"time"

	hassha "github.com/Hasshaxp/Hassha-app/sdk/go"
)

func main() {
	api, err := hassha.New(hassha.Options{}) // https://hassha.fun, or the site in HASSHA_URL
	if err != nil {
		log.Fatal(err)
	}
	ctx := context.Background()

	board, err := api.Board(ctx)
	if err != nil {
		log.Fatal(err)
	}
	now := time.Now().UnixMilli()
	for _, c := range board.Recent {
		fmt.Println(c.Symbol, hassha.MC(c.Mcap), hassha.Pct(c.CurvePct, false), hassha.Ago(c.CreatedAt, now), api.IconURL(c.Icon))
	}

	read, err := api.Coin(ctx, "2chu7TJy2if1R234kBUdXgwA5YYN1ku56QYzQG2Qpump")
	var e *hassha.Error
	if errors.As(err, &e) {
		log.Fatalf("%s (%d %s)", e.Message, e.Status, e.Code) // e.g. No coin was found at that address. (404 NOT_FOUND)
	}
	fmt.Println(read.Coin.Name, hassha.USD(read.Coin.Liquidity), hassha.Short(read.Coin.Mint, 5))
}
```

A figure the source could not give is `nil`, never 0. The formatters (`USD`, `MC`, `Pct`, `Tokens`, `Short`, `Ago`,
`Spark`) write a dash for it.

### What you can read

| Method | Answers |
| --- | --- |
| `Board(ctx)` | the newest pump.fun coins on their curve (`Recent`) and the newest graduates (`Graduated`) |
| `Filling(ctx)` | coins furthest along their curve, most sold first |
| `Trending(ctx, window)`, `Traded`, `Organic` | 50 coins over `5m`, `1h`, `6h` or `24h` (empty means `1h`) |
| `Search(ctx, text)` | coins by name, ticker, or addresses separated by commas |
| `Coin(ctx, mint)` | one coin, its last 24 hours and its creator's record |
| `Chart(ctx, mint, interval, count)` | market cap candles in USD, oldest first; `count` is 1 to 500, empty interval means `5m` |
| `Holders(ctx, mint)` | the largest holders and the wallets first funded by the same wallet |
| `Trades(ctx, mint)` | the newest trades with their wallet tags (sniper, insider, bundler, ...) |
| `Launched(ctx)` | coins launched through Hassha |
| `Terms(ctx)` | what a pump.fun launch pays right now |
| `Quote(ctx, sol)` | what a first buy of `sol` gets at launch |
| `TickerCheck(ctx, symbol)` | coins already trading under a ticker, and whether it copies a major's |
| `License(ctx)` | $HASH's contract once it is live, and the plans |
| `Tools(ctx)`, `Call(ctx, name, args)` | Hassha's MCP tools, as JSON-RPC to `/api/mcp` |
| `IconURL(icon)` | a coin's icon path made absolute |

A `Client` is safe for concurrent use.

## Errors and retries

Every method returns an `*hassha.Error` with `Status`, `Code` and `Message`:

- `INVALID_MINT` and `INVALID_COUNT` are checked before anything is sent, with status 0.
- A refusal carries the API's own message and code (`NOT_FOUND`, `RATE_LIMITED`, ...), else `HTTP_<status>`.
- `NOT_JSON` means the answer was not JSON. `TIMEOUT` and `NETWORK` mean no answer came back (status 0).
- `RPC_<code>` is an error from the MCP server, e.g. `RPC_-32602`.
- Two codes exist only in Go. `BAD_SHAPE` is JSON these types cannot hold, and `INVALID_ARGS` is tool arguments that
  cannot be written as JSON.

A 429, a 5xx or a failed connection is asked again, twice by default (`Options.Retries`). The client waits for the
server's `Retry-After` seconds (60 at most), or else 0.5 s, then 1 s, then 2 s. Each attempt gives up after
`Options.Timeout` (20 s by default). If your context ends, the call stops at once, and
`errors.Is(err, context.Canceled)` works.

## The curve

pump.fun's bonding curve in whole numbers: SOL in lamports and tokens in raw units (6 decimals), with `math/big`. Every
function rounds as pump.fun's program rounds. They give exactly the integers in
[`spec/curve-vectors.json`](../../spec/curve-vectors.json), the vectors shared by every SDK here.

```go
lamports := big.NewInt(1 * hassha.LamportsPerSol)
tokens := hassha.BuyTokens(lamports, hassha.Launch(), hassha.LaunchFees())
fmt.Println(hassha.Units(tokens, hassha.TokenUnit)) // 34199203.154141, the site's own quote for 1 SOL

// the same with the live terms instead of the launch defaults
terms, err := api.Terms(ctx)
if err != nil {
	log.Fatal(err)
}
curve, fees, err := hassha.FromTerms(terms)
if err != nil {
	log.Fatal(err) // the terms carried no fees
}
cost := hassha.BuyCost(big.NewInt(10_000_000*hassha.TokenUnit), curve, fees) // lamports for 10M tokens, fees included
after := hassha.AfterBuy(curve, tokens)
mcap, _ := hassha.MarketCap(after) // in lamports
fmt.Println(hassha.Units(cost, hassha.LamportsPerSol), hassha.ProgressBps(after, nil), hassha.Units(mcap, hassha.LamportsPerSol))
```

`Fee`, `BuyTokens`, `BuyCost`, `SellProceeds`, `AfterBuy`, `MarketCap`, `ProgressBps` and `Graduated` never change the
curve you pass in. `Launch()` and `LaunchFees()` build fresh values on every call.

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
```

```sh
$ hassha quote 1
1 SOL at launch buys 34.20M tokens, 3.42% of the supply
The curve math here gives 34199203.154141 tokens: the same as the site
Fees on the curve: 0.95% to pump.fun, 0.30% to the creator. The coin graduates at 85.005 SOL.

$ hassha coin 2chu7TJy2if1R234kBUdXgwA5YYN1ku56QYzQG2Qpump --json | jq .coin.mcap
$ hassha call board '{"view":"new"}' --url https://hassha.example
```

The site is https://hassha.fun, or the one `--url` or `HASSHA_URL` names. `--json` prints the answer as the site wrote it. A failure goes to stderr
as `hassha: <message>` with exit code 1. An unknown command prints the help and exits with 2.

## Tests

```sh
cd sdk/go
go test ./...
```

The curve tests read `../../spec/curve-vectors.json`. The client and command tests run against a local fake site and
never call a real one.
