// Command hassha prints the Hassha board, coins, holders, trade tape, charts and launch quotes in a terminal.
//
//	hassha board | filling | trending 24h | coin <mint> | holders <mint> | tape <mint> | chart <mint> 1h
//	hassha quote 1 | ticker HASH | terms | tools | call <tool> '{"coin":"..."}'
//
// --url <site> (or HASSHA_URL) picks the Hassha site, --json prints the answer as the site wrote it. Every line
// matches the TypeScript CLI's.
package main

import (
	"bytes"
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"math"
	"math/big"
	"os"
	"strconv"
	"strings"
	"sync"
	"time"

	hassha "github.com/Hasshaxp/Hassha-app/sdk/go"
	"github.com/Hasshaxp/Hassha-app/sdk/go/internal/js"
	"github.com/Hasshaxp/Hassha-app/sdk/go/internal/raw"
)

const help = `hassha <command> [args] [--url <site>] [--json]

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

The site is https://hassha.fun, or the one --url or the HASSHA_URL environment variable names.`

// stderr takes the failures; a variable so tests can read them.
var stderr io.Writer = os.Stderr

func main() {
	os.Exit(run(os.Args[1:], os.Stdout))
}

// run is the whole CLI: it prints to out, reports a failure on stderr and returns the exit code.
func run(args []string, out io.Writer) int {
	code, err := command(context.Background(), args, out)
	if err == nil {
		return code
	}
	var he *hassha.Error
	if errors.As(err, &he) {
		fmt.Fprintf(stderr, "hassha: %s\n", he.Message)
	} else {
		fmt.Fprintln(stderr, err) // as the TypeScript CLI prints an error that is not the API's: as it is
	}
	return 1
}

func usage(msg string) error {
	return &hassha.Error{Message: msg, Code: "USAGE"}
}

func command(ctx context.Context, argv []string, out io.Writer) (int, error) {
	// the TypeScript CLI's parsing, step for step: the first --json goes, then --url and the word after it
	args := append([]string(nil), argv...)
	asJSON := false
	if i := index(args, "--json"); i >= 0 {
		asJSON = true
		args = cut(args, i, 1)
	}
	site := ""
	if i := index(args, "--url"); i >= 0 {
		if i+1 < len(args) {
			site = args[i+1]
		}
		args = cut(args, i, 2)
	}
	cmd, a1, a2 := at(args, 0), at(args, 1), at(args, 2)
	say := func(s string) { fmt.Fprintln(out, s) }
	if cmd == "" || cmd == "help" || cmd == "--help" || cmd == "-h" {
		say(help)
		return 0, nil
	}
	api, err := hassha.New(hassha.Options{BaseURL: site})
	if err != nil {
		return 1, err
	}
	now := time.Now().UnixMilli()
	// --json prints the answer as the site wrote it, indented as JSON.stringify(v, null, 2) indents it
	var answer []byte
	plain := ctx
	ctx = raw.With(ctx, &answer)
	show := func(data []byte) (int, error) {
		var b bytes.Buffer
		if err := json.Indent(&b, bytes.TrimSpace(data), "", "  "); err != nil {
			return 1, err
		}
		b.WriteByte('\n')
		_, err := out.Write(b.Bytes())
		return 0, err
	}

	switch cmd {
	case "board":
		b, err := api.Board(ctx)
		if err != nil {
			return 1, err
		}
		if asJSON {
			return show(answer)
		}
		list, title := b.Recent, "Just launched on pump.fun"
		if a1 == "graduated" {
			list, title = b.Graduated, "Newest graduates"
		}
		say(title)
		for _, c := range first(list, 20) {
			say(row(c, now))
		}
		return 0, nil

	case "filling":
		f, err := api.Filling(ctx)
		if err != nil {
			return 1, err
		}
		if asJSON {
			return show(answer)
		}
		say("Filling the curve, most sold first")
		for _, c := range first(f.Coins, 20) {
			say(row(c, now))
		}
		return 0, nil

	case "trending":
		t, err := api.Trending(ctx, hassha.Window(a1))
		if err != nil {
			return 1, err
		}
		if asJSON {
			return show(answer)
		}
		say("Trending on Solana, " + string(t.Window))
		for _, c := range first(t.Coins, 20) {
			say(row(c, now))
		}
		return 0, nil

	case "search":
		if a1 == "" {
			return 1, usage("Give a name, a ticker or an address.")
		}
		s, err := api.Search(ctx, strings.Join(args[1:], " "))
		if err != nil {
			return 1, err
		}
		if asJSON {
			return show(answer)
		}
		for _, c := range s.Coins {
			say(row(c, now))
		}
		return 0, nil

	case "coin":
		r, err := api.Coin(ctx, a1)
		if err != nil {
			return 1, err
		}
		if asJSON {
			return show(answer)
		}
		c, a := r.Coin, r.Coin.Audit
		if a == nil {
			a = &hassha.Audit{}
		}
		change := r.Day.PriceChange
		if change == nil && c.Change != nil {
			change = c.Change.H24
		}
		say("$" + c.Symbol + "  " + c.Name + "  " + hassha.Short(c.Mint, 6))
		say("Market cap " + hassha.MC(c.Mcap) + "  24h " + hassha.Pct(change, true) + "  liquidity " + hassha.USD(c.Liquidity) + "  holders " + count(c.Holders))
		say("Curve " + curve(c.CurvePct) + "  age " + hassha.Ago(c.CreatedAt, now) + "  buys " + count(r.Day.Buys) + "  sells " + count(r.Day.Sells))
		coins := "coins"
		if a.DevMints != nil && *a.DevMints == 1 {
			coins = "coin"
		}
		say("Creator " + hassha.Short(text(c.Dev), 5) + ": " + count(a.DevMints) + " " + coins + " made, " + count(a.DevMigrations) + " graduated, holds " + share(a.DevPct) + " of this one")
		say("Top 10 hold " + share(a.TopHoldersPct) + "  mint authority " + authority(a.MintAuthorityOff) + "  freeze authority " + authority(a.FreezeAuthorityOff))
		return 0, nil

	case "holders":
		h, err := api.Holders(ctx, a1)
		if err != nil {
			return 1, err
		}
		if asJSON {
			return show(answer)
		}
		say("Top 10 hold " + share(h.Top10Pct) + ", " + count(h.Total) + " holders")
		for i, x := range first(h.Holders, 15) {
			say(lpad(strconv.Itoa(i+1), 2) + "  " + hassha.Short(x.Address, 5) + "  " + lpad(hassha.Tokens(&x.Amount), 9) + "  " + lpad(share(x.Pct), 7) + "  funded by " + hassha.Short(text(x.Funder), 4))
		}
		if len(h.Clusters) > 0 {
			parts := make([]string, len(h.Clusters))
			for i, g := range h.Clusters {
				parts[i] = strconv.FormatInt(g.Count, 10) + " wallets from " + hassha.Short(g.Funder, 4) + " hold " + share(g.Pct)
			}
			say("Clusters: " + strings.Join(parts, "; "))
		} else if h.FundersKnown != 0 {
			say("No two of these holders share a first funder.")
		} else {
			say("First funders are unknown for these holders.")
		}
		return 0, nil

	case "tape":
		t, err := api.Trades(ctx, a1)
		if err != nil {
			return 1, err
		}
		if asJSON {
			return show(answer)
		}
		for _, x := range first(t.Trades, 25) {
			side, sol := "Sell", "—"
			if x.Side == "buy" {
				side = "Buy"
			}
			if x.Sol != nil {
				sol = js.ToFixed(*x.Sol, 3)
			}
			tags := make([]string, len(x.Tags))
			for i, g := range x.Tags {
				tags[i] = string(g)
			}
			say(lpad(hassha.Ago(&x.T, now), 4) + "  " + pad(side, 4) + "  " + lpad(hassha.USD(x.USD), 7) + "  " + lpad(sol, 8) + " SOL  " + hassha.Short(x.Wallet, 4) + "  " + strings.Join(tags, " "))
		}
		return 0, nil

	case "chart":
		k, err := api.Chart(ctx, a1, hassha.Interval(a2), 120)
		if err != nil {
			return 1, err
		}
		if asJSON {
			return show(answer)
		}
		if len(k.Candles) == 0 {
			say("No candles yet.")
			return 0, nil
		}
		closes := make([]float64, len(k.Candles))
		lo, hi := math.Inf(1), math.Inf(-1)
		for i, c := range k.Candles {
			closes[i] = c.Close
			lo, hi = math.Min(lo, c.Low), math.Max(hi, c.High)
		}
		last := closes[len(closes)-1]
		say("Market cap, " + string(k.Interval) + " candles: " + hassha.MC(&lo) + " to " + hassha.MC(&hi) + ", now " + hassha.MC(&last))
		if s := hassha.Spark(closes); s != "" {
			say(s)
		} else {
			say("One candle so far.")
		}
		return 0, nil

	case "quote":
		sol, ok := number(a1)
		if !ok || sol <= 0 {
			return 1, usage("Give the SOL for the first buy, e.g. hassha quote 1")
		}
		// both at once, as Promise.all asks them
		var (
			t    *hassha.Terms
			terr error
			wg   sync.WaitGroup
		)
		wg.Add(1)
		go func() {
			defer wg.Done()
			t, terr = api.Terms(plain) // not ctx: only the quote's answer goes to --json
		}()
		q, qerr := api.Quote(ctx, sol)
		wg.Wait()
		if terr != nil {
			return 1, terr
		}
		if qerr != nil {
			return 1, qerr
		}
		curveNow, fees, err := hassha.FromTerms(t)
		if err != nil {
			return 1, err
		}
		lamports := math.Round(sol * 1e9)
		if math.IsInf(lamports, 0) {
			return 1, errors.New("The number Infinity cannot be converted to a BigInt because it is not an integer")
		}
		spend, _ := new(big.Float).SetFloat64(lamports).Int(nil)
		mine := hassha.Units(hassha.BuyTokens(spend, curveNow, fees), hassha.TokenUnit)
		if asJSON {
			var doc bytes.Buffer
			enc := json.NewEncoder(&doc)
			enc.SetEscapeHTML(false) // JSON.stringify leaves <, > and & as they are
			type local struct {
				Tokens string `json:"tokens"`
			}
			if err := enc.Encode(struct {
				Site  json.RawMessage `json:"site"`
				Local local           `json:"local"`
			}{answer, local{mine}}); err != nil {
				return 1, err
			}
			return show(doc.Bytes())
		}
		theirs := js.String(q.Tokens)
		verdict := "the site answered " + theirs
		if mine == theirs {
			verdict = "the same as the site"
		}
		say(js.String(sol) + " SOL at launch buys " + hassha.Tokens(&q.Tokens) + " tokens, " + js.ToFixed(q.Pct, 2) + "% of the supply")
		say("The curve math here gives " + mine + " tokens: " + verdict)
		say("Fees on the curve: " + js.ToFixed(bps(fees.ProtocolBps)/100, 2) + "% to pump.fun, " + js.ToFixed(bps(fees.CreatorBps)/100, 2) + "% to the creator. The coin graduates at " + js.String(t.GraduationSol) + " SOL.")
		return 0, nil

	case "ticker":
		if a1 == "" {
			return 1, usage("Give a ticker, e.g. hassha ticker HASH")
		}
		c, err := api.TickerCheck(ctx, a1)
		if err != nil {
			return 1, err
		}
		if asJSON {
			return show(answer)
		}
		trades, major := "s already trade", ""
		if c.SameTicker == 1 {
			trades = " already trades"
		}
		if c.Major {
			major = ", and it copies a major's ticker"
		}
		say("$" + c.Symbol + ": " + strconv.FormatInt(c.SameTicker, 10) + " coin" + trades + " under it" + major)
		for _, x := range c.Top {
			say("  " + pad(x.Name, 24) + " " + lpad(hassha.MC(x.Mcap), 9) + "  " + x.Mint)
		}
		return 0, nil

	case "terms":
		t, err := api.Terms(ctx)
		if err != nil {
			return 1, err
		}
		if asJSON {
			return show(answer)
		}
		say("pump.fun: " + js.Locale(t.Supply, 3) + " tokens, " + js.Locale(t.CurveTokens, 3) + " on the curve")
		say("Fees: " + feePct(t.ProtocolFeeBps) + " protocol, " + feePct(t.CreatorFeeBps) + " creator; Hassha adds none")
		say("A coin graduates at " + js.String(t.GraduationSol) + " SOL. A first buy at launch can be up to " + js.String(t.MaxDevSol) + " SOL.")
		return 0, nil

	case "tools":
		tools, err := api.Tools(ctx)
		if err != nil {
			return 1, err
		}
		if asJSON {
			return show(answer)
		}
		for _, x := range tools {
			lead, _, _ := strings.Cut(x.Description, ". ")
			say(pad(x.Name, 16) + " " + lead)
		}
		return 0, nil

	case "call":
		if a1 == "" {
			return 1, usage("Name a tool: hassha tools lists them.")
		}
		var callArgs map[string]any
		if a2 != "" {
			if err := json.Unmarshal([]byte(a2), &callArgs); err != nil {
				return 1, err
			}
		}
		r, err := api.Call(ctx, a1, callArgs)
		if err != nil {
			return 1, err
		}
		if asJSON {
			return show(answer)
		}
		for _, c := range r.Content {
			if c.Text != "" {
				say(c.Text)
			}
		}
		if r.IsError {
			return 1, nil
		}
		return 0, nil
	}

	say(help)
	return 2, nil
}

// row is one coin on a list: ticker, name, market cap, curve, age, address.
func row(c hassha.Coin, now int64) string {
	return pad("$"+c.Symbol, 12) + " " + pad(c.Name, 22) + " " + lpad(hassha.MC(c.Mcap), 9) + " " + lpad(curve(c.CurvePct), 9) + " " + lpad(hassha.Ago(c.CreatedAt, now), 5) + "  " + hassha.Short(c.Mint, 5)
}

// curve is how far along its curve a coin is: a percent, "graduated" at 100, a dash when unknown.
func curve(p *float64) string {
	switch {
	case p == nil:
		return "—"
	case *p == 100:
		return "graduated"
	}
	return hassha.Pct(p, false)
}

// count writes a whole number with thousands separators, as toLocaleString("en-US") does; unknown is a dash.
func count(p *int64) string {
	if p == nil {
		return "—"
	}
	return js.Locale(float64(*p), 3)
}

// share writes a percent with two decimals, or a dash.
func share(p *float64) string {
	if p == nil {
		return "—"
	}
	return js.ToFixed(*p, 2) + "%"
}

func feePct(p *float64) string {
	if p == nil {
		return "—"
	}
	return js.ToFixed(*p/100, 2) + "%"
}

// authority reads an authority flag: off, ON (still set) or unknown.
func authority(off *bool) string {
	switch {
	case off == nil:
		return "—"
	case *off:
		return "off"
	}
	return "ON"
}

func text(p *string) string {
	if p == nil {
		return ""
	}
	return *p
}

func bps(v *big.Int) float64 {
	f, _ := new(big.Float).SetInt(v).Float64()
	return f
}

// number reads an argument as JavaScript's Number() reads a decimal: blank is 0, anything else not a number fails.
func number(s string) (float64, bool) {
	s = js.Trim(s)
	if s == "" {
		return 0, true
	}
	f, err := strconv.ParseFloat(s, 64)
	return f, err == nil && !math.IsInf(f, 0) && !math.IsNaN(f)
}

// pad fits s to n UTF-16 code units (JavaScript's length), cutting with an ellipsis when it is longer.
func pad(s string, n int) string {
	if js.Len(s) > n {
		return js.Slice(s, 0, n-1) + "…"
	}
	return js.PadEnd(s, n)
}

func lpad(s string, n int) string { return js.PadStart(s, n) }

func first[T any](list []T, n int) []T { return list[:min(n, len(list))] }

func index(args []string, s string) int {
	for i, a := range args {
		if a == s {
			return i
		}
	}
	return -1
}

// cut removes up to n items at i, as Array.prototype.splice does.
func cut(args []string, i, n int) []string {
	return append(args[:i:i], args[min(i+n, len(args)):]...)
}

func at(args []string, i int) string {
	if i < len(args) {
		return args[i]
	}
	return ""
}
