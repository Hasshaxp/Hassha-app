// Package hassha is the Hassha API from Go: every public read the site itself runs on (the board, a coin, its chart,
// holders and trade tape, launch terms and quotes, the ticker check, the launched shelf, the plans), the site's MCP
// tools, and pump.fun's bonding-curve math. Reads only: nothing here signs, sends or holds a key. Launches and swaps are
// signed by the visitor's own wallet on the site.
//
// It mirrors the TypeScript SDK (@hassha/sdk): the same requests, errors, retries, curve integers and formatting.
package hassha

import (
	"bytes"
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"math"
	"net/http"
	"net/url"
	"os"
	"regexp"
	"strconv"
	"strings"
	"sync/atomic"
	"time"

	"github.com/Hasshaxp/Hassha-app/sdk/go/internal/js"
	"github.com/Hasshaxp/Hassha-app/sdk/go/internal/raw"
)

// Options configures a Client. Every field is optional.
type Options struct {
	// BaseURL is the Hassha site's address, e.g. "https://hassha.example". Empty falls back to the HASSHA_URL
	// environment variable.
	BaseURL string
	// HTTPClient sends the requests (tests, proxies). Nil uses http.DefaultClient.
	HTTPClient *http.Client
	// Timeout gives up on one attempt after this long. Zero means 20 seconds.
	Timeout time.Duration
	// Retries is how many times a 429, a 5xx or a failed connection is asked again. Nil means 2.
	Retries *int
}

// Error is an answer the API refused, or a call the client would not send. Status is the HTTP status (0 when no
// answer came back) and Code says what went wrong: INVALID_MINT, INVALID_COUNT, NOT_FOUND, RATE_LIMITED, HTTP_502,
// NOT_JSON, TIMEOUT, NETWORK, RPC_-32602, ...
type Error struct {
	Message string
	Status  int
	Code    string
	// Err is the cause behind a network failure or an ended context, for errors.Is.
	Err error
}

func (e *Error) Error() string { return e.Message }

// Unwrap gives the cause, so errors.Is(err, context.Canceled) works.
func (e *Error) Unwrap() error { return e.Err }

var mintPattern = regexp.MustCompile(`^[1-9A-HJ-NP-Za-km-z]{32,44}$`)

// Client reads one Hassha site. It is safe for concurrent use.
type Client struct {
	base    string
	http    *http.Client
	timeout time.Duration
	retries int
	rpcID   atomic.Int64
	sleep   func(context.Context, time.Duration) error // swapped in tests to skip the waits
}

// DefaultBaseURL is the Hassha site the SDK talks to unless told otherwise.
const DefaultBaseURL = "https://hassha.fun"

// New makes a Client for the site in opts.BaseURL, else HASSHA_URL, else DefaultBaseURL. An address that is not
// http(s) gives an *Error with Code NO_BASE_URL.
func New(opts Options) (*Client, error) {
	base := js.Trim(opts.BaseURL)
	if base == "" {
		base = js.Trim(os.Getenv("HASSHA_URL"))
	}
	if base == "" {
		base = DefaultBaseURL
	}
	if !strings.HasPrefix(base, "http://") && !strings.HasPrefix(base, "https://") {
		return nil, &Error{Message: "Set BaseURL (or the HASSHA_URL environment variable) to the Hassha site's address.", Code: "NO_BASE_URL"}
	}
	c := &Client{base: strings.TrimRight(base, "/"), http: opts.HTTPClient, timeout: opts.Timeout, retries: 2, sleep: sleep}
	if c.http == nil {
		c.http = http.DefaultClient
	}
	if c.timeout <= 0 {
		c.timeout = 20 * time.Second
	}
	if opts.Retries != nil {
		c.retries = *opts.Retries
	}
	return c, nil
}

// BaseURL is the site's address, without a trailing slash.
func (c *Client) BaseURL() string { return c.base }

// Board is the newest pump.fun coins still on their curve (Recent) and the newest graduates (Graduated).
func (c *Client) Board(ctx context.Context) (*Board, error) {
	return get[Board](ctx, c, "/api/market", "op", "gems")
}

// Filling is the pump.fun coins furthest along their curve on the board, most sold first.
func (c *Client) Filling(ctx context.Context) (*CoinList, error) {
	return get[CoinList](ctx, c, "/api/market", "op", "stretch")
}

// Trending is the 50 coins trending on Solana in a window. An empty window means 1h.
func (c *Client) Trending(ctx context.Context, window Window) (*WindowList, error) {
	return get[WindowList](ctx, c, "/api/market", "op", "trending", "w", string(windowOr(window)))
}

// Traded is the 50 most traded coins in a window. An empty window means 1h.
func (c *Client) Traded(ctx context.Context, window Window) (*WindowList, error) {
	return get[WindowList](ctx, c, "/api/market", "op", "traded", "w", string(windowOr(window)))
}

// Organic is the 50 coins with the most organic trading in a window. An empty window means 1h.
func (c *Client) Organic(ctx context.Context, window Window) (*WindowList, error) {
	return get[WindowList](ctx, c, "/api/market", "op", "organic", "w", string(windowOr(window)))
}

// Search finds coins by name or ticker, or by one or more addresses separated by commas.
func (c *Client) Search(ctx context.Context, query string) (*CoinList, error) {
	return get[CoinList](ctx, c, "/api/market", "op", "search", "q", query)
}

// Coin is one coin with its creator's record and its last 24 hours.
func (c *Client) Coin(ctx context.Context, mint string) (*CoinRead, error) {
	m, err := mintOf(mint)
	if err != nil {
		return nil, err
	}
	return get[CoinRead](ctx, c, "/api/market", "op", "coin", "m", m)
}

// Chart is a coin's market cap candles in USD, oldest first. An empty interval means 5m; count is 1 to 500 (the
// TypeScript SDK's default is 150).
func (c *Client) Chart(ctx context.Context, mint string, interval Interval, count int) (*Chart, error) {
	if count < 1 || count > 500 {
		return nil, &Error{Message: "The candle count is a whole number from 1 to 500.", Code: "INVALID_COUNT"}
	}
	m, err := mintOf(mint)
	if err != nil {
		return nil, err
	}
	if interval == "" {
		interval = Interval5m
	}
	return get[Chart](ctx, c, "/api/market", "op", "chart", "m", m, "i", string(interval), "n", strconv.Itoa(count))
}

// Holders is the largest holders outside the curve and pools, and the wallets first funded by the same wallet.
func (c *Client) Holders(ctx context.Context, mint string) (*Holders, error) {
	m, err := mintOf(mint)
	if err != nil {
		return nil, err
	}
	return get[Holders](ctx, c, "/api/market", "op", "holders", "m", m)
}

// Trades is the newest trades on a coin, each with its wallet's tags (sniper, insider, bundler, ...).
func (c *Client) Trades(ctx context.Context, mint string) (*Trades, error) {
	m, err := mintOf(mint)
	if err != nil {
		return nil, err
	}
	return get[Trades](ctx, c, "/api/market", "op", "trades", "m", m)
}

// Launched is the coins launched through Hassha, newest first.
func (c *Client) Launched(ctx context.Context) (*Launched, error) {
	return get[Launched](ctx, c, "/api/market", "op", "launched")
}

// Terms is what a pump.fun launch pays right now: the fees, the supply, the curve and where a coin graduates.
func (c *Client) Terms(ctx context.Context) (*Terms, error) {
	return get[Terms](ctx, c, "/api/launch", "action", "terms")
}

// Quote is what a creator's first buy of sol gets at launch, from pump.fun's curve.
func (c *Client) Quote(ctx context.Context, sol float64) (*Quote, error) {
	return get[Quote](ctx, c, "/api/launch", "action", "quote", "sol", js.String(sol))
}

// TickerCheck is which coins already trade under a ticker, and whether it copies a major's.
func (c *Client) TickerCheck(ctx context.Context, symbol string) (*TickerCheck, error) {
	return get[TickerCheck](ctx, c, "/api/launch", "action", "check", "symbol", symbol)
}

// License is $HASH's contract when it is live, and the Open and Pro plans.
func (c *Client) License(ctx context.Context) (*License, error) {
	return get[License](ctx, c, "/api/license", "action", "check")
}

// Tools is the tools Hassha's MCP server offers (the same ones Ask Hassha runs on).
func (c *Client) Tools(ctx context.Context) ([]Tool, error) {
	var r struct {
		Tools json.RawMessage `json:"tools"`
	}
	if err := c.rpc(ctx, "tools/list", struct{}{}, &r); err != nil {
		return nil, err
	}
	raw.Keep(ctx, r.Tools)
	var tools []Tool
	if len(r.Tools) > 0 {
		if err := decode(200, r.Tools, &tools); err != nil {
			return nil, err
		}
	}
	return tools, nil
}

// Call runs one MCP tool by name. Nil args send {}.
func (c *Client) Call(ctx context.Context, name string, args map[string]any) (*ToolResult, error) {
	if args == nil {
		args = map[string]any{}
	}
	params := struct {
		Name      string         `json:"name"`
		Arguments map[string]any `json:"arguments"`
	}{name, args}
	var r ToolResult
	if err := c.rpc(ctx, "tools/call", params, &r); err != nil {
		return nil, err
	}
	return &r, nil
}

// IconURL makes a coin's icon path absolute against the site. Nil or empty gives "", as does a path that is not a URL.
func (c *Client) IconURL(icon *string) string {
	if icon == nil || *icon == "" {
		return ""
	}
	base, err := url.Parse(c.base + "/")
	if err != nil {
		return ""
	}
	ref, err := url.Parse(*icon)
	if err != nil {
		return ""
	}
	return base.ResolveReference(ref).String()
}

func (c *Client) rpc(ctx context.Context, method string, params, out any) error {
	body, err := json.Marshal(struct {
		JSONRPC string `json:"jsonrpc"`
		ID      int64  `json:"id"`
		Method  string `json:"method"`
		Params  any    `json:"params"`
	}{"2.0", c.rpcID.Add(1), method, params})
	if err != nil {
		return &Error{Message: "The tool arguments cannot be sent as JSON: " + err.Error(), Code: "INVALID_ARGS", Err: err}
	}
	var r struct {
		Result json.RawMessage `json:"result"`
		Error  *struct {
			Code    float64 `json:"code"`
			Message string  `json:"message"`
		} `json:"error"`
	}
	if err := c.send(ctx, http.MethodPost, "/api/mcp", body, &r); err != nil {
		return err
	}
	if r.Error != nil {
		return &Error{Message: r.Error.Message, Status: 200, Code: "RPC_" + js.String(r.Error.Code)}
	}
	raw.Keep(ctx, r.Result)
	if len(r.Result) == 0 {
		return nil
	}
	return decode(200, r.Result, out)
}

// get asks for path with the query pairs kept in the order given.
func get[T any](ctx context.Context, c *Client, path string, pairs ...string) (*T, error) {
	var out T
	if err := c.send(ctx, http.MethodGet, path+"?"+query(pairs...), nil, &out); err != nil {
		return nil, err
	}
	return &out, nil
}

func (c *Client) send(ctx context.Context, method, path string, body []byte, out any) error {
	for attempt := 0; ; attempt++ {
		res, data, err := c.once(ctx, method, path, body)
		if err != nil {
			if ctx.Err() != nil {
				return c.ended(ctx)
			}
			if attempt < c.retries {
				if c.sleep(ctx, backoff(attempt, nil)) != nil {
					return c.ended(ctx)
				}
				continue
			}
			return err
		}
		if (res.StatusCode == http.StatusTooManyRequests || res.StatusCode >= 500) && attempt < c.retries {
			if c.sleep(ctx, backoff(attempt, res.Header)) != nil {
				return c.ended(ctx)
			}
			continue
		}
		if res.StatusCode < 200 || res.StatusCode > 299 {
			return refusal(res.StatusCode, data)
		}
		if !json.Valid(data) || string(bytes.TrimSpace(data)) == "null" {
			return &Error{Message: "The API answered with something that is not JSON.", Status: res.StatusCode, Code: "NOT_JSON"}
		}
		raw.Keep(ctx, data)
		return decode(res.StatusCode, data, out)
	}
}

// once makes one attempt; the timeout covers the whole answer, body included.
func (c *Client) once(ctx context.Context, method, path string, body []byte) (*http.Response, []byte, *Error) {
	actx, cancel := context.WithTimeout(ctx, c.timeout)
	defer cancel()
	var rd io.Reader
	if body != nil {
		rd = bytes.NewReader(body)
	}
	req, err := http.NewRequestWithContext(actx, method, c.base+path, rd)
	if err != nil {
		return nil, nil, c.failed(actx, err)
	}
	req.Header.Set("Accept", "application/json")
	if body != nil {
		req.Header.Set("Content-Type", "application/json")
	}
	res, err := c.http.Do(req)
	if err != nil {
		return nil, nil, c.failed(actx, err)
	}
	defer res.Body.Close()
	data, err := io.ReadAll(res.Body)
	if err != nil {
		return nil, nil, c.failed(actx, err)
	}
	return res, data, nil
}

func (c *Client) failed(actx context.Context, err error) *Error {
	if errors.Is(actx.Err(), context.DeadlineExceeded) {
		return &Error{Message: fmt.Sprintf("No answer from %s within %d ms.", c.base, c.timeout.Milliseconds()), Code: "TIMEOUT", Err: err}
	}
	cause := err
	var ue *url.Error
	if errors.As(err, &ue) {
		cause = ue.Err // the reason, without the method and URL Go puts in front
	}
	return &Error{Message: fmt.Sprintf("Could not reach %s: %v", c.base, cause), Code: "NETWORK", Err: err}
}

// ended reports a context the caller cancelled or let run out; it is never asked again.
func (c *Client) ended(ctx context.Context) error {
	err := ctx.Err()
	if errors.Is(err, context.DeadlineExceeded) {
		return &Error{Message: fmt.Sprintf("No answer from %s before the context's deadline.", c.base), Code: "TIMEOUT", Err: err}
	}
	return &Error{Message: fmt.Sprintf("Could not reach %s: %v", c.base, err), Code: "NETWORK", Err: err}
}

// refusal carries the API's own message and code when it sends them.
func refusal(status int, data []byte) *Error {
	var body map[string]any
	_ = json.Unmarshal(data, &body) // not JSON, or not an object: the fallbacks below
	msg, _ := body["error"].(string)
	code, _ := body["code"].(string)
	if msg == "" {
		msg = fmt.Sprintf("The API answered %d.", status)
	}
	if code == "" {
		code = "HTTP_" + strconv.Itoa(status)
	}
	return &Error{Message: msg, Status: status, Code: code}
}

// decode fills out. JSON in a shape these types do not hold is BAD_SHAPE; the TypeScript SDK does not check shapes.
func decode(status int, data []byte, out any) error {
	if err := json.Unmarshal(data, out); err != nil {
		return &Error{Message: "The API answered JSON in a shape this SDK cannot read: " + err.Error(), Status: status, Code: "BAD_SHAPE", Err: err}
	}
	return nil
}

// backoff is the wait before asking again: the server's Retry-After in seconds when it names one (at most 60), else
// 0.5 s, 1 s, 2 s, ... A Retry-After that is not a number of seconds (an HTTP date) falls back to the doubling.
func backoff(attempt int, h http.Header) time.Duration {
	if v := h.Values("Retry-After"); len(v) > 0 {
		// fetch joins a repeated header with ", ", which then reads as no number at all
		if secs, ok := seconds(strings.Join(v, ", ")); ok {
			return time.Duration(math.Min(secs, 60) * float64(time.Second))
		}
	}
	return time.Duration(500*math.Pow(2, float64(min(attempt, 30)))) * time.Millisecond // capped so it cannot overflow
}

// seconds reads a Retry-After as JavaScript's Number() does for it: blank is 0, a date or a negative is no wait time.
func seconds(v string) (float64, bool) {
	v = js.Trim(v)
	if v == "" {
		return 0, true
	}
	s, err := strconv.ParseFloat(v, 64)
	return s, err == nil && !math.IsInf(s, 0) && !math.IsNaN(s) && s >= 0
}

func sleep(ctx context.Context, d time.Duration) error {
	t := time.NewTimer(d)
	defer t.Stop()
	select {
	case <-ctx.Done():
		return ctx.Err()
	case <-t.C:
		return nil
	}
}

func mintOf(v string) (string, error) {
	s := js.Trim(v)
	if !mintPattern.MatchString(s) {
		return "", &Error{Message: "That is not a Solana token address (base58, 32 to 44 characters).", Code: "INVALID_MINT"}
	}
	return s, nil
}

func windowOr(w Window) Window {
	if w == "" {
		return Window1h
	}
	return w
}

// query writes key=value pairs in the order given, encoded as URLSearchParams encodes them (a space is +, * stays),
// so the URLs match the TypeScript SDK's byte for byte. url.Values.Encode would sort the keys.
func query(pairs ...string) string {
	var b strings.Builder
	for i := 0; i+1 < len(pairs); i += 2 {
		if i > 0 {
			b.WriteByte('&')
		}
		b.WriteString(formEscape(pairs[i]))
		b.WriteByte('=')
		b.WriteString(formEscape(pairs[i+1]))
	}
	return b.String()
}

func formEscape(s string) string {
	var b strings.Builder
	for i := 0; i < len(s); i++ {
		switch ch := s[i]; {
		case ch == ' ':
			b.WriteByte('+')
		case 'a' <= ch && ch <= 'z', 'A' <= ch && ch <= 'Z', '0' <= ch && ch <= '9', ch == '*', ch == '-', ch == '.', ch == '_':
			b.WriteByte(ch)
		default:
			fmt.Fprintf(&b, "%%%02X", ch)
		}
	}
	return b.String()
}
