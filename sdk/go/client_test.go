package hassha

// The client against a fake site: the URLs it asks for, its errors, its retries and the MCP calls.

import (
	"context"
	"errors"
	"io"
	"net/http"
	"net/http/httptest"
	"reflect"
	"strings"
	"sync"
	"testing"
	"time"
)

const testMint = "2chu7TJy2if1R234kBUdXgwA5YYN1ku56QYzQG2Qpump"

func ptr[T any](v T) *T { return &v }

// reply is one canned answer from the fake site; hangup closes the connection without answering.
type reply struct {
	status  int
	body    string
	headers map[string]string
	hangup  bool
}

type request struct {
	method, uri, accept, contentType, body string
}

// site is a fake Hassha site: it gives the queued replies in order and records every request.
type site struct {
	*httptest.Server
	mu       sync.Mutex
	replies  []reply
	requests []request
}

func fake(t *testing.T, replies ...reply) *site {
	s := &site{replies: replies}
	s.Server = httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		body, _ := io.ReadAll(r.Body)
		s.mu.Lock()
		s.requests = append(s.requests, request{r.Method, r.RequestURI, r.Header.Get("Accept"), r.Header.Get("Content-Type"), string(body)})
		a := reply{status: 500, body: `{"error":"No reply was queued."}`}
		if len(s.replies) > 0 {
			a, s.replies = s.replies[0], s.replies[1:]
		}
		s.mu.Unlock()
		if a.hangup {
			if conn, _, err := w.(http.Hijacker).Hijack(); err == nil {
				conn.Close()
			}
			return
		}
		for k, v := range a.headers {
			w.Header().Set(k, v)
		}
		w.Header().Set("Content-Type", "application/json")
		if a.status == 0 {
			a.status = http.StatusOK
		}
		w.WriteHeader(a.status)
		_, _ = io.WriteString(w, a.body)
	}))
	t.Cleanup(s.Close)
	return s
}

func (s *site) seen() []request {
	s.mu.Lock()
	defer s.mu.Unlock()
	return append([]request(nil), s.requests...)
}

// client talks to base and records the waits between attempts instead of sleeping through them.
func client(t *testing.T, base string, retries int) (*Client, *[]time.Duration) {
	t.Helper()
	c, err := New(Options{BaseURL: base, Retries: &retries})
	if err != nil {
		t.Fatal(err)
	}
	waits := &[]time.Duration{}
	c.sleep = func(ctx context.Context, d time.Duration) error {
		*waits = append(*waits, d)
		return ctx.Err()
	}
	return c, waits
}

func asError(t *testing.T, err error) *Error {
	t.Helper()
	var e *Error
	if !errors.As(err, &e) {
		t.Fatalf("got %v (%T), want an *Error", err, err)
	}
	return e
}

func wantError(t *testing.T, err error, status int, code string) *Error {
	t.Helper()
	e := asError(t, err)
	if e.Status != status || e.Code != code {
		t.Fatalf("got status %d and code %s (%q), want %d and %s", e.Status, e.Code, e.Message, status, code)
	}
	return e
}

func TestTheSiteIsHasshaFunUnlessToldOtherwise(t *testing.T) {
	t.Setenv("HASSHA_URL", "")
	if c, err := New(Options{}); err != nil || c.BaseURL() != "https://hassha.fun" {
		t.Fatalf("default: got %v, %v", c, err)
	}
	for _, base := range []string{"hassha.example", "ftp://hassha.example", "HTTPS://hassha.example"} {
		_, err := New(Options{BaseURL: base})
		wantError(t, err, 0, "NO_BASE_URL")
	}
	t.Setenv("HASSHA_URL", " https://hassha.example/// ")
	c, err := New(Options{})
	if err != nil || c.BaseURL() != "https://hassha.example" {
		t.Fatalf("from HASSHA_URL: got %v, %v", c, err)
	}
	if c, _ := New(Options{BaseURL: "http://other.example/"}); c.BaseURL() != "http://other.example" {
		t.Errorf("BaseURL should win over HASSHA_URL, got %s", c.BaseURL())
	}
}

func TestReadsGoToTheRightOpWithTheRightQuery(t *testing.T) {
	s := fake(t,
		reply{body: `{"coins":[],"recent":[{"mint":"` + testMint + `","symbol":"HASH"}],"graduated":[],"at":1}`},
		reply{body: `{"coins":[],"at":1}`},
		reply{body: `{"window":"1h","coins":[],"at":1}`},
		reply{body: `{"window":"24h","coins":[],"at":1}`},
		reply{body: `{"window":"5m","coins":[],"at":1}`},
		reply{body: `{"coins":[],"at":1}`},
		reply{body: `{"coin":{"mint":"` + testMint + `","mcap":45133,"curvePct":null},"day":{"buys":98796},"at":1}`},
		reply{body: `{"mint":"` + testMint + `","interval":"1h","unit":"mcap","candles":[{"time":1,"open":1,"high":2,"low":0.5,"close":1.5,"volume":3}],"at":1}`},
		reply{body: `{"mint":"` + testMint + `","interval":"5m","unit":"mcap","candles":[],"at":1}`},
		reply{body: `{"mint":"` + testMint + `","holders":[],"clusters":[],"fundersKnown":0,"at":1}`},
		reply{body: `{"mint":"` + testMint + `","trades":[{"t":null,"side":"buy","wallet":null,"tags":["sniper"]}],"at":1}`},
		reply{body: `{"coins":[],"indexed":true,"proLive":false,"at":1}`},
		reply{body: `{"venue":"pump.fun","creatorFeeBps":30,"protocolFeeBps":95,"supply":1000000000,"at":1}`},
		reply{body: `{"sol":1,"tokens":34199203.154141,"pct":3.42}`},
		reply{body: `{"sol":0.1,"tokens":3520918.746848,"pct":0.35}`},
		reply{body: `{"symbol":"HASH","major":false,"sameTicker":4,"top":[],"at":1}`},
		reply{body: `{"contract":null,"live":false,"ticker":"HASH","proMin":250000,"plans":{"open":{"name":"Open","asks":20,"mcp":60,"shelf":false},"pro":{"name":"Hassha Pro","asks":200,"mcp":1500,"shelf":true}},"at":1}`},
	)
	c, _ := client(t, s.URL+"/", 0)
	ctx := context.Background()
	must := func(_ any, err error) {
		t.Helper()
		if err != nil {
			t.Fatal(err)
		}
	}

	b, err := c.Board(ctx)
	must(b, err)
	if len(b.Recent) != 1 || b.Recent[0].Symbol != "HASH" {
		t.Errorf("board: got %+v", b.Recent)
	}
	must(c.Filling(ctx))
	must(c.Trending(ctx, ""))
	must(c.Traded(ctx, Window24h))
	must(c.Organic(ctx, Window5m))
	must(c.Search(ctx, "a b*~ü!'()&=+/%:,;@$"))
	r, err := c.Coin(ctx, " "+testMint+"\n")
	must(r, err)
	if *r.Coin.Mcap != 45133 || r.Coin.CurvePct != nil || *r.Day.Buys != 98796 || r.Day.Sells != nil {
		t.Errorf("coin: got %+v", r)
	}
	k, err := c.Chart(ctx, testMint, Interval1h, 24)
	must(k, err)
	if len(k.Candles) != 1 || k.Candles[0].Low != 0.5 || k.Unit != "mcap" {
		t.Errorf("chart: got %+v", k)
	}
	must(c.Chart(ctx, testMint, "", 150))
	must(c.Holders(ctx, testMint))
	tr, err := c.Trades(ctx, testMint)
	must(tr, err)
	if tr.Trades[0].T != 0 || tr.Trades[0].Tags[0] != TagSniper {
		t.Errorf("trades: got %+v", tr.Trades)
	}
	l, err := c.Launched(ctx)
	must(l, err)
	if l.ProLive == nil || *l.ProLive {
		t.Errorf("launched: got %+v", l)
	}
	terms, err := c.Terms(ctx)
	must(terms, err)
	if *terms.ProtocolFeeBps != 95 || terms.Venue != "pump.fun" {
		t.Errorf("terms: got %+v", terms)
	}
	q, err := c.Quote(ctx, 1)
	must(q, err)
	if q.Tokens != 34199203.154141 {
		t.Errorf("quote: got %+v", q)
	}
	must(c.Quote(ctx, 0.1))
	must(c.TickerCheck(ctx, "HASH"))
	lic, err := c.License(ctx)
	must(lic, err)
	if lic.Contract != nil || lic.Plans.Pro.MCP != 1500 {
		t.Errorf("license: got %+v", lic)
	}

	want := []string{
		"/api/market?op=gems",
		"/api/market?op=stretch",
		"/api/market?op=trending&w=1h",
		"/api/market?op=traded&w=24h",
		"/api/market?op=organic&w=5m",
		"/api/market?op=search&q=a+b*%7E%C3%BC%21%27%28%29%26%3D%2B%2F%25%3A%2C%3B%40%24", // URLSearchParams' encoding
		"/api/market?op=coin&m=" + testMint,
		"/api/market?op=chart&m=" + testMint + "&i=1h&n=24",
		"/api/market?op=chart&m=" + testMint + "&i=5m&n=150",
		"/api/market?op=holders&m=" + testMint,
		"/api/market?op=trades&m=" + testMint,
		"/api/market?op=launched",
		"/api/launch?action=terms",
		"/api/launch?action=quote&sol=1",
		"/api/launch?action=quote&sol=0.1",
		"/api/launch?action=check&symbol=HASH",
		"/api/license?action=check",
	}
	seen := s.seen()
	var uris []string
	for _, r := range seen {
		uris = append(uris, r.uri)
		if r.method != http.MethodGet || r.accept != "application/json" {
			t.Errorf("%s: got method %s and accept %q, want GET and application/json", r.uri, r.method, r.accept)
		}
	}
	if !reflect.DeepEqual(uris, want) {
		t.Errorf("asked for\n  %s\nwant\n  %s", strings.Join(uris, "\n  "), strings.Join(want, "\n  "))
	}
}

func TestABadAddressNeverLeavesTheMachine(t *testing.T) {
	s := fake(t)
	c, _ := client(t, s.URL, 2)
	ctx := context.Background()
	_, err := c.Coin(ctx, "not-a-mint")
	wantError(t, err, 0, "INVALID_MINT")
	_, err = c.Holders(ctx, "")
	wantError(t, err, 0, "INVALID_MINT")
	_, err = c.Trades(ctx, "0OIl0OIl0OIl0OIl0OIl0OIl0OIl0OIl0OIl") // 0, O, I and l are not base58
	wantError(t, err, 0, "INVALID_MINT")
	_, err = c.Chart(ctx, testMint, Interval5m, 0)
	wantError(t, err, 0, "INVALID_COUNT")
	_, err = c.Chart(ctx, testMint, Interval5m, 501)
	wantError(t, err, 0, "INVALID_COUNT")
	_, err = c.Chart(ctx, "bad", Interval5m, 0) // the count is checked first, as in TypeScript
	wantError(t, err, 0, "INVALID_COUNT")
	if n := len(s.seen()); n != 0 {
		t.Fatalf("%d requests left the machine, want 0", n)
	}
}

func TestARefusalCarriesTheAPIsMessageAndCode(t *testing.T) {
	s := fake(t,
		reply{status: 404, body: `{"error":"No coin was found at that address.","code":"NOT_FOUND"}`},
		reply{status: 400, body: `bad request`},
		reply{status: 403, body: `{"error":"Forbidden."}`},
		reply{body: `<html>`},
		reply{body: ``},
		reply{body: `null`},
		reply{body: `{"coins":"not a list","at":1}`},
	)
	c, _ := client(t, s.URL, 0)
	ctx := context.Background()
	_, err := c.Coin(ctx, testMint)
	if e := wantError(t, err, 404, "NOT_FOUND"); e.Message != "No coin was found at that address." {
		t.Errorf("message: got %q", e.Message)
	}
	_, err = c.Terms(ctx)
	if e := wantError(t, err, 400, "HTTP_400"); e.Message != "The API answered 400." {
		t.Errorf("message: got %q", e.Message)
	}
	_, err = c.Terms(ctx)
	if e := wantError(t, err, 403, "HTTP_403"); e.Message != "Forbidden." {
		t.Errorf("message: got %q", e.Message)
	}
	for i := 0; i < 3; i++ {
		_, err = c.Terms(ctx)
		wantError(t, err, 200, "NOT_JSON")
	}
	_, err = c.Filling(ctx)
	wantError(t, err, 200, "BAD_SHAPE")
}

func TestRateLimitsAndServerErrorsAreAskedAgain(t *testing.T) {
	s := fake(t,
		reply{status: 429, body: `{"error":"Slow down","code":"RATE_LIMITED"}`, headers: map[string]string{"Retry-After": "0"}},
		reply{status: 502, body: `bad gateway`, headers: map[string]string{"Retry-After": "0"}},
		reply{body: `{"coins":[],"at":2}`},
	)
	c, err := New(Options{BaseURL: s.URL, Retries: ptr(2)}) // the real waits: Retry-After 0 keeps them instant
	if err != nil {
		t.Fatal(err)
	}
	r, err := c.Filling(context.Background())
	if err != nil {
		t.Fatal(err)
	}
	if r.At != 2 || len(s.seen()) != 3 {
		t.Fatalf("got at %d after %d requests, want 2 after 3", r.At, len(s.seen()))
	}
}

func TestItStopsAskingAfterTheRetries(t *testing.T) {
	s := fake(t,
		reply{status: 503, body: `{"error":"down","code":"UPSTREAM"}`, headers: map[string]string{"Retry-After": "0"}},
		reply{status: 503, body: `{"error":"still down","code":"UPSTREAM"}`, headers: map[string]string{"Retry-After": "0"}},
	)
	c, err := New(Options{BaseURL: s.URL, Retries: ptr(1)})
	if err != nil {
		t.Fatal(err)
	}
	_, err = c.Terms(context.Background())
	if e := wantError(t, err, 503, "UPSTREAM"); e.Message != "still down" {
		t.Errorf("message: got %q", e.Message)
	}
	if n := len(s.seen()); n != 2 {
		t.Fatalf("%d requests, want 2", n)
	}
}

func TestAFailedConnectionIsAskedAgain(t *testing.T) {
	s := fake(t, reply{hangup: true}, reply{body: `{"coins":[],"at":3}`})
	c, waits := client(t, s.URL, 2)
	r, err := c.Filling(context.Background())
	if err != nil {
		t.Fatal(err)
	}
	if r.At != 3 || !reflect.DeepEqual(*waits, []time.Duration{500 * time.Millisecond}) {
		t.Fatalf("got at %d after waits %v, want 3 after [500ms]", r.At, *waits)
	}

	gone := fake(t, reply{hangup: true})
	c, _ = client(t, gone.URL, 0)
	_, err = c.Filling(context.Background())
	if e := wantError(t, err, 0, "NETWORK"); !strings.HasPrefix(e.Message, "Could not reach "+gone.URL+": ") {
		t.Errorf("message: got %q", e.Message)
	}
}

func TestASlowSiteTimesOut(t *testing.T) {
	release := make(chan struct{})
	slow := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		select {
		case <-r.Context().Done():
		case <-release:
		}
	}))
	t.Cleanup(func() {
		close(release)
		slow.Close()
	})
	c, err := New(Options{BaseURL: slow.URL, Timeout: 50 * time.Millisecond, Retries: ptr(1)})
	if err != nil {
		t.Fatal(err)
	}
	var waits []time.Duration
	c.sleep = func(ctx context.Context, d time.Duration) error {
		waits = append(waits, d)
		return nil
	}
	_, err = c.Terms(context.Background())
	if e := wantError(t, err, 0, "TIMEOUT"); e.Message != "No answer from "+slow.URL+" within 50 ms." {
		t.Errorf("message: got %q", e.Message)
	}
	if !reflect.DeepEqual(waits, []time.Duration{500 * time.Millisecond}) {
		t.Errorf("a timeout should be asked again once, got waits %v", waits)
	}
}

func TestAnEndedContextIsNeverAskedAgain(t *testing.T) {
	s := fake(t)
	c, waits := client(t, s.URL, 2)
	ctx, cancel := context.WithCancel(context.Background())
	cancel()
	_, err := c.Terms(ctx)
	wantError(t, err, 0, "NETWORK")
	if !errors.Is(err, context.Canceled) {
		t.Errorf("errors.Is(err, context.Canceled) is false for %v", err)
	}
	expired, cancel := context.WithTimeout(context.Background(), -time.Second)
	defer cancel()
	_, err = c.Terms(expired)
	wantError(t, err, 0, "TIMEOUT")
	if !errors.Is(err, context.DeadlineExceeded) {
		t.Errorf("errors.Is(err, context.DeadlineExceeded) is false for %v", err)
	}
	if len(*waits) != 0 {
		t.Errorf("an ended context was asked again after %v", *waits)
	}
}

func TestBackoff(t *testing.T) {
	h := func(v ...string) http.Header { return http.Header{"Retry-After": v} }
	cases := []struct {
		attempt int
		header  http.Header
		want    time.Duration
	}{
		{0, nil, 500 * time.Millisecond},
		{1, nil, time.Second},
		{2, nil, 2 * time.Second},
		{0, h("0"), 0},
		{3, h("1.5"), 1500 * time.Millisecond},
		{0, h(" 7 "), 7 * time.Second},
		{0, h("120"), 60 * time.Second}, // capped at a minute
		{0, h(""), 0},                   // Number("") is 0
		{1, h("-1"), time.Second},
		{1, h("Wed, 21 Oct 2015 07:28:00 GMT"), time.Second},
		{0, h("1", "2"), 500 * time.Millisecond}, // "1, 2" is no number
	}
	for _, c := range cases {
		if got := backoff(c.attempt, c.header); got != c.want {
			t.Errorf("backoff(%d, %v) = %v, want %v", c.attempt, c.header, got, c.want)
		}
	}
	if got := backoff(1000, nil); got <= 0 {
		t.Errorf("backoff(1000) overflowed to %v", got)
	}
}

func TestMCPToolsAreJSONRPCPosts(t *testing.T) {
	s := fake(t,
		reply{body: `{"jsonrpc":"2.0","id":1,"result":{"tools":[{"name":"board","title":"Board","description":"pump.fun right now","inputSchema":{"type":"object"}}]}}`},
		reply{body: `{"jsonrpc":"2.0","id":2,"result":{"content":[{"type":"text","text":"ok"}],"structuredContent":{"a":1},"isError":false}}`},
		reply{body: `{"jsonrpc":"2.0","id":3,"error":{"code":-32602,"message":"Unknown tool"}}`},
	)
	c, _ := client(t, s.URL, 0)
	ctx := context.Background()
	tools, err := c.Tools(ctx)
	if err != nil || len(tools) != 1 || tools[0].Name != "board" || string(tools[0].InputSchema) != `{"type":"object"}` {
		t.Fatalf("tools: got %+v, %v", tools, err)
	}
	r, err := c.Call(ctx, "dev_buy", map[string]any{"sol": 1})
	if err != nil || r.Content[0].Text != "ok" || r.IsError || string(r.StructuredContent) != `{"a":1}` {
		t.Fatalf("call: got %+v, %v", r, err)
	}
	_, err = c.Call(ctx, "nope", nil)
	if e := wantError(t, err, 200, "RPC_-32602"); e.Message != "Unknown tool" {
		t.Errorf("message: got %q", e.Message)
	}
	want := []string{
		`{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{}}`,
		`{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"dev_buy","arguments":{"sol":1}}}`,
		`{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"nope","arguments":{}}}`,
	}
	for i, r := range s.seen() {
		if r.method != http.MethodPost || r.uri != "/api/mcp" || r.contentType != "application/json" || r.accept != "application/json" {
			t.Errorf("request %d: got %s %s (%q, %q)", i+1, r.method, r.uri, r.contentType, r.accept)
		}
		if r.body != want[i] {
			t.Errorf("request %d sent\n  %s\nwant\n  %s", i+1, r.body, want[i])
		}
	}
}

func TestIconsBecomeAbsolute(t *testing.T) {
	c, err := New(Options{BaseURL: "https://hassha.example"})
	if err != nil {
		t.Fatal(err)
	}
	cases := []struct {
		icon *string
		want string
	}{
		{ptr("/api/icon?m=" + testMint), "https://hassha.example/api/icon?m=" + testMint},
		{ptr("https://cdn.example/a.png"), "https://cdn.example/a.png"},
		{nil, ""},
		{ptr(""), ""},
	}
	for _, x := range cases {
		if got := c.IconURL(x.icon); got != x.want {
			t.Errorf("IconURL(%v) = %q, want %q", x.icon, got, x.want)
		}
	}
	sub, _ := New(Options{BaseURL: "https://hassha.example/sub/"})
	if got := sub.IconURL(ptr("icon.png")); got != "https://hassha.example/sub/icon.png" {
		t.Errorf("a relative icon under a path: got %q", got)
	}
}
