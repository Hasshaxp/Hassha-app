package main

// The CLI against a fake site. Every expected output is what the TypeScript CLI printed for the same answers.

import (
	"bytes"
	"net/http"
	"net/http/httptest"
	"strconv"
	"sync/atomic"
	"testing"
	"time"
)

const (
	mint  = "2chu7TJy2if1R234kBUdXgwA5YYN1ku56QYzQG2Qpump"
	mint2 = "So11111111111111111111111111111111111111112"
	mint3 = "EPjFWdd5AufqSSqeM2qN1xzybapC8G4wEGGkZwyTDt1v"
	dev   = "ETFtBxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxrqoGh"
	day   = 24 * time.Hour
)

// fakeSite answers by request URI and counts the requests.
func fakeSite(t *testing.T) (*httptest.Server, *atomic.Int32) {
	var n atomic.Int32
	srv := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		n.Add(1)
		created := time.Now().Add(-525*day - time.Hour).UnixMilli()
		bodies := map[string]string{
			"/api/launch?action=terms":         `{"venue":"pump.fun","creatorFeeBps":30,"protocolFeeBps":95,"holderRewards":false,"createV2":true,"supply":1000000000,"curveTokens":793100000,"virtualSol":30,"virtualTokens":1073000000,"graduationSol":85.005,"maxDevSol":85,"site":null,"at":1766000000000}`,
			"/api/launch?action=quote&sol=1":   `{"sol":1,"tokens":34199203.154141,"pct":3.4199203154141}`,
			"/api/launch?action=quote&sol=0.1": `{"sol":0.1,"tokens":3520918.746848,"pct":0.3520918746848}`,
			"/api/launch?action=quote&sol=2.5": `{"sol":2.5,"tokens":12345.5,"pct":0.00123455}`,
			"/api/launch?action=check&symbol=HASH": `{"symbol":"HASH","major":false,"sameTicker":4,"top":[{"mint":"` + mint + `","name":"Hassha","icon":"/api/icon?m=` + mint + `","mcap":45133},` +
				`{"mint":"` + mint2 + `","name":"A name that is longer than twenty-four","icon":null,"mcap":null},{"mint":"` + mint3 + `","name":"𝔸𝔸𝔸𝔸𝔸𝔸𝔸𝔸𝔸𝔸𝔸𝔸𝔸","icon":null,"mcap":5360000000}],"at":1766000000000}`,
			"/api/launch?action=check&symbol=PEPE": `{"symbol":"PEPE","major":true,"sameTicker":1,"top":[{"mint":"` + mint + `","name":"Pepe & Friends <3>","icon":null,"mcap":1553.58}],"at":1766000000000}`,
			"/api/launch?action=check&symbol=ZERO": `{"symbol":"ZERO","major":false,"sameTicker":0,"top":[],"at":1766000000000}`,
			"/api/market?op=coin&m=" + mint: `{"coin":{"mint":"` + mint + `","symbol":"HASH","name":"Hassha","icon":"/api/icon?m=` + mint + `","decimals":6,"price":0.0000451,"mcap":45133,"fdv":45133,"liquidity":12000.5,"holders":1234567,` +
				`"change":{"m5":1.2,"h1":-3.4,"h6":12.25,"h24":-12},"volume":{"h1":100,"h24":2000},"traders24":120,"buys24":300,"sells24":250,"launchpad":"pump.fun","createdAt":` + strconv.FormatInt(created, 10) + `,` +
				`"curvePct":null,"organicScore":55.5,"dev":"` + dev + `","mayhem":false,"supply":1000000000,"links":null,"audit":{"devMints":1,"devMigrations":null,"mintAuthorityOff":true,"freezeAuthorityOff":true,"topHoldersPct":22.125,"devPct":null}},` +
				`"day":{"open":1,"high":2,"low":0.5,"priceChange":null,"volume":10,"buyVolume":5,"sellVolume":5,"buys":98796,"sells":98983,"traders":10,"netBuyers":2,"holderChangePct":1,"liquidityChangePct":2,"volumeChangePct":3},"at":1766000000000}`,
			"/api/market?op=coin&m=" + mint2: `{"coin":{"mint":"` + mint2 + `","symbol":"WSOL","name":"Wrapped SOL","icon":null,"decimals":9,"price":null,"mcap":5360000000,"fdv":null,"liquidity":null,"holders":null,"change":null,"volume":null,` +
				`"traders24":null,"buys24":null,"sells24":null,"launchpad":null,"createdAt":null,"curvePct":100,"organicScore":null,"dev":null,"mayhem":false,"supply":null,"links":null,` +
				`"audit":{"devMints":1234,"devMigrations":0,"mintAuthorityOff":false,"freezeAuthorityOff":null,"topHoldersPct":null,"devPct":3.14159}},` +
				`"day":{"open":null,"high":null,"low":null,"priceChange":224.4,"volume":null,"buyVolume":null,"sellVolume":null,"buys":null,"sells":0,"traders":null,"netBuyers":null,"holderChangePct":null,"liquidityChangePct":null,"volumeChangePct":null},"at":1766000000000}`,
		}
		w.Header().Set("Content-Type", "application/json")
		body, ok := bodies[r.RequestURI]
		if !ok {
			w.WriteHeader(http.StatusNotFound)
			body = `{"error":"No coin was found at that address.","code":"NOT_FOUND"}`
		}
		_, _ = w.Write([]byte(body))
	}))
	t.Cleanup(srv.Close)
	return srv, &n
}

// cli runs the CLI and returns what it printed and its exit code.
func cli(t *testing.T, args ...string) (string, string, int) {
	t.Helper()
	var out, errs bytes.Buffer
	saved := stderr
	stderr = &errs
	defer func() { stderr = saved }()
	code := run(args, &out)
	return out.String(), errs.String(), code
}

func expect(t *testing.T, args []string, wantOut, wantErr string, wantCode int) {
	t.Helper()
	out, errs, code := cli(t, args...)
	if out != wantOut || errs != wantErr || code != wantCode {
		t.Errorf("hassha %v\n got (exit %d)\n%s%s\nwant (exit %d)\n%s%s", args[:len(args)-2], code, out, errs, wantCode, wantOut, wantErr)
	}
}

func TestQuote(t *testing.T) {
	srv, requests := fakeSite(t)
	fees := "Fees on the curve: 0.95% to pump.fun, 0.30% to the creator. The coin graduates at 85.005 SOL.\n"
	expect(t, []string{"quote", "1", "--url", srv.URL},
		"1 SOL at launch buys 34.20M tokens, 3.42% of the supply\n"+
			"The curve math here gives 34199203.154141 tokens: the same as the site\n"+fees, "", 0)
	expect(t, []string{"quote", "0.1", "--url", srv.URL},
		"0.1 SOL at launch buys 3.52M tokens, 0.35% of the supply\n"+
			"The curve math here gives 3520918.746848 tokens: the same as the site\n"+fees, "", 0)
	expect(t, []string{"quote", "2.5", "--url", srv.URL},
		"2.5 SOL at launch buys 12.3K tokens, 0.00% of the supply\n"+
			"The curve math here gives 81596958.130046 tokens: the site answered 12345.5\n"+fees, "", 0)
	expect(t, []string{"--json", "quote", "0.1", "--url", srv.URL},
		"{\n  \"site\": {\n    \"sol\": 0.1,\n    \"tokens\": 3520918.746848,\n    \"pct\": 0.3520918746848\n  },\n  \"local\": {\n    \"tokens\": \"3520918.746848\"\n  }\n}\n", "", 0)

	before := requests.Load()
	expect(t, []string{"quote", "abc", "--url", srv.URL}, "", "hassha: Give the SOL for the first buy, e.g. hassha quote 1\n", 1)
	expect(t, []string{"quote", "0", "--url", srv.URL}, "", "hassha: Give the SOL for the first buy, e.g. hassha quote 1\n", 1)
	if requests.Load() != before {
		t.Error("a bad amount should not reach the site")
	}
}

func TestTicker(t *testing.T) {
	srv, _ := fakeSite(t)
	expect(t, []string{"ticker", "HASH", "--url", srv.URL},
		"$HASH: 4 coins already trade under it\n"+
			"  Hassha                     $45.13K  "+mint+"\n"+
			"  A name that is longer t…         —  "+mint2+"\n"+
			"  𝔸𝔸𝔸𝔸𝔸𝔸𝔸𝔸𝔸𝔸𝔸\uFFFD…   $5.360B  "+mint3+"\n", "", 0) // cut inside a surrogate pair, as JavaScript cuts it
	expect(t, []string{"ticker", "PEPE", "--url", srv.URL},
		"$PEPE: 1 coin already trades under it, and it copies a major's ticker\n"+
			"  Pepe & Friends <3>         $1.554K  "+mint+"\n", "", 0)
	expect(t, []string{"ticker", "ZERO", "--url", srv.URL}, "$ZERO: 0 coins already trade under it\n", "", 0)
	expect(t, []string{"--json", "ticker", "ZERO", "--url", srv.URL},
		"{\n  \"symbol\": \"ZERO\",\n  \"major\": false,\n  \"sameTicker\": 0,\n  \"top\": [],\n  \"at\": 1766000000000\n}\n", "", 0)
}

func TestCoin(t *testing.T) {
	srv, _ := fakeSite(t)
	expect(t, []string{"coin", mint, "--url", srv.URL},
		"$HASH  Hassha  2chu7T…2Qpump\n"+
			"Market cap $45.13K  24h -12.0%  liquidity $12.0K  holders 1,234,567\n"+
			"Curve —  age 525d  buys 98,796  sells 98,983\n"+
			"Creator ETFtB…rqoGh: 1 coin made, — graduated, holds — of this one\n"+
			"Top 10 hold 22.13%  mint authority off  freeze authority off\n", "", 0)
	expect(t, []string{"coin", mint2, "--url", srv.URL},
		"$WSOL  Wrapped SOL  So1111…111112\n"+
			"Market cap $5.360B  24h +224%  liquidity —  holders —\n"+
			"Curve graduated  age —  buys —  sells 0\n"+
			"Creator —: 1,234 coins made, 0 graduated, holds 3.14% of this one\n"+
			"Top 10 hold —  mint authority ON  freeze authority —\n", "", 0)
	expect(t, []string{"coin", mint3, "--url", srv.URL}, "", "hassha: No coin was found at that address.\n", 1)
	expect(t, []string{"coin", "not-a-mint", "--url", srv.URL}, "", "hassha: That is not a Solana token address (base58, 32 to 44 characters).\n", 1)
}

func TestHelpUsageAndTheSiteAddress(t *testing.T) {
	t.Setenv("HASSHA_URL", "")
	if out, _, code := cli(t); out != help+"\n" || code != 0 {
		t.Errorf("no command: got exit %d and %q", code, out)
	}
	if _, errs, code := cli(t, "terms", "--url", "hassha.example"); code != 1 || errs != "hassha: Set BaseURL (or the HASSHA_URL environment variable) to the Hassha site's address.\n" {
		t.Errorf("no site: got exit %d and %q", code, errs)
	}
	srv, _ := fakeSite(t)
	if out, _, code := cli(t, "nope", "--url", srv.URL); out != help+"\n" || code != 2 {
		t.Errorf("unknown command: got exit %d and %q", code, out)
	}
	if _, errs, code := cli(t, "search", "--url", srv.URL); code != 1 || errs != "hassha: Give a name, a ticker or an address.\n" {
		t.Errorf("search without text: got exit %d and %q", code, errs)
	}
	t.Setenv("HASSHA_URL", srv.URL)
	if out, _, code := cli(t, "ticker", "ZERO"); code != 0 || out != "$ZERO: 0 coins already trade under it\n" {
		t.Errorf("site from HASSHA_URL: got exit %d and %q", code, out)
	}
}
