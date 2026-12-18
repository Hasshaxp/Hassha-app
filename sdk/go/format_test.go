package hassha

// The cases of the TypeScript SDK's format.test.mjs, then a few where JavaScript's rounding differs from strconv's
// (each checked against Node).

import (
	"math"
	"strconv"
	"testing"
)

type formatCase struct {
	in   *float64
	want string
}

func checkFormat(t *testing.T, name string, f func(*float64) string, cases []formatCase) {
	t.Helper()
	for _, c := range cases {
		in := "nil"
		if c.in != nil {
			in = strconv.FormatFloat(*c.in, 'g', -1, 64)
		}
		if got := f(c.in); got != c.want {
			t.Errorf("%s(%s) = %q, want %q", name, in, got, c.want)
		}
	}
}

func TestDollars(t *testing.T) {
	checkFormat(t, "USD", USD, []formatCase{
		{nil, "—"},
		{ptr(1.4), "$1.4"},
		{ptr(953.2), "$953"},
		{ptr(14545.1), "$14.5K"},
		{ptr(892672089.8), "$892.7M"},
		{ptr(5.36e9), "$5.36B"},
		// toLocaleString rounds the shortest decimal half up, and can reach a thousands separator
		{ptr(1.005), "$1.01"},
		{ptr(999.5), "$1,000"},
		{ptr(-1553.58), "-$1.55K"},
		{ptr(math.NaN()), "—"},
		{ptr(math.Inf(1)), "—"},
	})
}

func TestMarketCapsKeepFourFigures(t *testing.T) {
	checkFormat(t, "MC", MC, []formatCase{
		{ptr(1.4016), "$1.40"},
		{ptr(1553.58), "$1.554K"},
		{ptr(45133.0), "$45.13K"},
		{ptr(451300.0), "$451.3K"},
		{ptr(1204000.0), "$1.204M"},
		{ptr(0.125), "$0.13"}, // toFixed rounds an exact half up; strconv would give $0.12
		{nil, "—"},
	})
}

func TestPercentTokensAddressesAgesAndSparks(t *testing.T) {
	signed := func(n *float64) string { return Pct(n, true) }
	checkFormat(t, "Pct", signed, []formatCase{
		{ptr(3.4199), "+3.4%"},
		{ptr(-12.0), "-12.0%"},
		{ptr(224.4), "+224%"},
		{ptr(12.25), "+12.3%"},
		{ptr(1234.4), "+1,234%"},
		{ptr(0.0), "0.0%"},
		{nil, "—"},
	})
	if got := Pct(ptr(91.4), false); got != "91.4%" {
		t.Errorf("Pct(91.4, false) = %q, want 91.4%%", got)
	}
	checkFormat(t, "Tokens", Tokens, []formatCase{
		{ptr(34199203.154141), "34.20M"},
		{ptr(999999.9), "1000.0K"},
		{ptr(-0.001), "-0.00"},
		{nil, "—"},
	})

	shorts := []struct {
		a    string
		n    int
		want string
	}{
		{"2chu7TJy2if1R234kBUdXgwA5YYN1ku56QYzQG2Qpump", 5, "2chu7…Qpump"},
		{"abc", 5, "abc…abc"},
		{"a𝔸b", 1, "a…b"},
		{"", 4, "—"},
	}
	for _, s := range shorts {
		if got := Short(s.a, s.n); got != s.want {
			t.Errorf("Short(%q, %d) = %q, want %q", s.a, s.n, got, s.want)
		}
	}

	const hour = 3600 * 1000
	ages := []struct {
		t    *int64
		now  int64
		want string
	}{
		{ptr(int64(1000)), 61000, "1m"},
		{ptr(int64(0)), 61000, "—"},
		{nil, 61000, "—"},
		{ptr(int64(1000)), 1000 + 47*hour, "47h"},
		{ptr(int64(1000)), 1000 + 48*hour, "2d"},
		{ptr(int64(5000)), 1000, "0s"},
		{ptr(int64(1000)), 61499, "1m"},
	}
	for _, a := range ages {
		if got := Ago(a.t, a.now); got != a.want {
			t.Errorf("Ago(%v, %d) = %q, want %q", a.t, a.now, got, a.want)
		}
	}

	sparks := []struct {
		in   []float64
		want string
	}{
		{[]float64{1, 2, 3}, "▁▅█"},
		{[]float64{5}, ""},
		{[]float64{2, 2, 2}, "▄▄▄"},
		{[]float64{math.NaN(), 1, math.Inf(1), 3}, "▁█"},
	}
	for _, s := range sparks {
		if got := Spark(s.in); got != s.want {
			t.Errorf("Spark(%v) = %q, want %q", s.in, got, s.want)
		}
	}
}
