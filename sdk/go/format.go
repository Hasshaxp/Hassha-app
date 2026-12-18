package hassha

// How Hassha writes numbers: dollars short where a row is narrow, market caps to four figures, ages short, addresses
// shortened. Unknown (nil) stays a dash. The rounding is JavaScript's, so each line matches the TypeScript SDK's.

import (
	"math"
	"strconv"
	"strings"

	"github.com/Hasshaxp/Hassha-app/sdk/go/internal/js"
)

const dash = "—"

func finite(n *float64) bool {
	return n != nil && !math.IsNaN(*n) && !math.IsInf(*n, 0)
}

// USD writes dollars short enough for a narrow row: $1.4, $953, $14.5K, $892.7M, $5.36B.
func USD(n *float64) string {
	if !finite(n) {
		return dash
	}
	s, a := sign(*n), math.Abs(*n)
	switch {
	case a < 1000:
		places := 0
		if a < 10 {
			places = 2
		}
		return s + "$" + js.Locale(a, places)
	case a < 1e6:
		places := 0
		if a < 1e4 {
			places = 2
		} else if a < 1e5 {
			places = 1
		}
		return s + "$" + js.ToFixed(a/1e3, places) + "K"
	case a < 1e9:
		places := 1
		if a < 1e8 {
			places = 2
		}
		return s + "$" + js.ToFixed(a/1e6, places) + "M"
	}
	return s + "$" + js.ToFixed(a/1e9, 2) + "B"
}

// MC writes a market cap with four figures: $45.13K, $1.204M.
func MC(n *float64) string {
	if !finite(n) {
		return dash
	}
	s, a := sign(*n), math.Abs(*n)
	if a < 1000 {
		places := 0
		if a < 10 {
			places = 2
		}
		return s + "$" + js.ToFixed(a, places)
	}
	d, u := 1e3, "K"
	if a >= 1e9 {
		d, u = 1e9, "B"
	} else if a >= 1e6 {
		d, u = 1e6, "M"
	}
	v := a / d
	places := 1
	if v < 10 {
		places = 3
	} else if v < 100 {
		places = 2
	}
	return s + "$" + js.ToFixed(v, places) + u
}

// Pct writes a percent with one decimal under 100 and none from 100 up. signed puts a + on gains (the TypeScript
// default is signed).
func Pct(n *float64, signed bool) string {
	if !finite(n) {
		return dash
	}
	s := sign(*n)
	if signed && *n > 0 {
		s = "+"
	}
	a := math.Abs(*n)
	if a >= 100 {
		return s + js.Locale(math.Round(a), 3) + "%"
	}
	return s + js.ToFixed(a, 1) + "%"
}

// Tokens writes a token amount short: 9.50, 950, 9.5K, 34.20M, 1.00B.
func Tokens(n *float64) string {
	if !finite(n) {
		return dash
	}
	v := *n
	a := math.Abs(v)
	switch {
	case a < 1e3:
		places := 0
		if a < 10 {
			places = 2
		}
		return js.ToFixed(v, places)
	case a < 1e6:
		return js.ToFixed(v/1e3, 1) + "K"
	case a < 1e9:
		return js.ToFixed(v/1e6, 2) + "M"
	}
	return js.ToFixed(v/1e9, 2) + "B"
}

// Short shortens an address to its first and last n characters: 2chu7…Qpump. An empty address is a dash.
func Short(a string, n int) string {
	if a == "" {
		return dash
	}
	return js.Slice(a, 0, n) + "…" + js.Slice(a, -n, js.Len(a))
}

// Ago writes how long ago t was, both in milliseconds since 1970: 42s, 5m, 3h, 2d. Nil or 0 is a dash.
func Ago(t *int64, now int64) string {
	if t == nil || *t == 0 {
		return dash
	}
	s := int64(math.Max(0, math.Round((float64(now)-float64(*t))/1000)))
	if s < 60 {
		return strconv.FormatInt(s, 10) + "s"
	}
	m := s / 60
	if m < 60 {
		return strconv.FormatInt(m, 10) + "m"
	}
	h := m / 60
	if h < 48 {
		return strconv.FormatInt(h, 10) + "h"
	}
	return strconv.FormatInt(h/24, 10) + "d"
}

// Spark draws a series as a row of block characters, low to high: ▁▂▃▄▅▆▇█. Fewer than two finite values draw nothing.
func Spark(values []float64) string {
	var v []float64
	for _, x := range values {
		if !math.IsNaN(x) && !math.IsInf(x, 0) {
			v = append(v, x)
		}
	}
	if len(v) < 2 {
		return ""
	}
	lo, hi := v[0], v[0]
	for _, x := range v[1:] {
		lo, hi = math.Min(lo, x), math.Max(hi, x)
	}
	bars := []rune("▁▂▃▄▅▆▇█")
	var b strings.Builder
	for _, x := range v {
		i := 3
		if hi != lo {
			i = int(math.Round((x - lo) / (hi - lo) * 7))
		}
		b.WriteRune(bars[i])
	}
	return b.String()
}

// sign is "-" for a negative number. -0 is not negative, as in JavaScript.
func sign(n float64) string {
	if n < 0 {
		return "-"
	}
	return ""
}
