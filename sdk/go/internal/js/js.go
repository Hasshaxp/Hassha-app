// Package js holds the JavaScript number and string rules the TypeScript SDK leans on (toFixed, toLocaleString,
// String(n), trim and UTF-16 lengths), so the Go SDK and its CLI print exactly what the TypeScript ones print.
package js

import (
	"math"
	"math/big"
	"strconv"
	"strings"
	"unicode"
	"unicode/utf16"
)

// String is JavaScript's String(n): plain digits from 1e-6 up to 1e21, exponent form outside that range.
func String(x float64) string {
	switch {
	case math.IsNaN(x):
		return "NaN"
	case math.IsInf(x, 1):
		return "Infinity"
	case math.IsInf(x, -1):
		return "-Infinity"
	case x == 0:
		return "0" // -0 too
	}
	if a := math.Abs(x); a >= 1e-6 && a < 1e21 {
		return strconv.FormatFloat(x, 'f', -1, 64)
	}
	m, e, _ := strings.Cut(strconv.FormatFloat(x, 'e', -1, 64), "e")
	return m + "e" + e[:1] + strings.TrimLeft(e[1:], "0") // Go writes e-07, JavaScript e-7
}

// ToFixed is Number.prototype.toFixed. It rounds the exact binary value half up, so 0.125 to two places is "0.13";
// strconv rounds an exact half to even and would give "0.12".
func ToFixed(x float64, digits int) string {
	if math.IsNaN(x) || math.IsInf(x, 0) {
		return String(x)
	}
	sign := ""
	if x < 0 {
		sign, x = "-", -x
	}
	if x >= 1e21 {
		return sign + String(x)
	}
	return sign + roundHalfUp(new(big.Rat).SetFloat64(x), digits)
}

// Locale is toLocaleString("en-US", { maximumFractionDigits: maxFrac }): thousands grouped, no trailing zeros. Like
// V8's ICU it rounds the shortest decimal that reads back as x, so 1.005 to two places is "1.01" here but "1.00" from
// ToFixed. The default of toLocaleString("en-US") is maxFrac 3.
func Locale(x float64, maxFrac int) string {
	switch {
	case math.IsNaN(x):
		return "NaN"
	case math.IsInf(x, 1):
		return "∞"
	case math.IsInf(x, -1):
		return "-∞"
	}
	sign := ""
	if math.Signbit(x) {
		sign, x = "-", -x // Intl keeps the sign of -0 and of a negative that rounds to 0
	}
	r, _ := new(big.Rat).SetString(strconv.FormatFloat(x, 'g', -1, 64))
	whole, frac, _ := strings.Cut(roundHalfUp(r, maxFrac), ".")
	frac = strings.TrimRight(frac, "0")
	for i := len(whole) - 3; i > 0; i -= 3 {
		whole = whole[:i] + "," + whole[i:]
	}
	if frac != "" {
		return sign + whole + "." + frac
	}
	return sign + whole
}

// roundHalfUp writes r, which is not negative, with exactly digits places; an exact half goes up.
func roundHalfUp(r *big.Rat, digits int) string {
	scale := new(big.Int).Exp(big.NewInt(10), big.NewInt(int64(digits)), nil)
	v := new(big.Rat).Mul(r, new(big.Rat).SetInt(scale))
	v.Add(v, big.NewRat(1, 2))
	m := new(big.Int).Quo(v.Num(), v.Denom()).String() // floor, since v is positive
	if digits <= 0 {
		return m
	}
	if len(m) <= digits {
		m = strings.Repeat("0", digits+1-len(m)) + m
	}
	return m[:len(m)-digits] + "." + m[len(m)-digits:]
}

// Trim is String.prototype.trim. Unlike strings.TrimSpace it drops a byte order mark and keeps U+0085.
func Trim(s string) string {
	return strings.TrimFunc(s, func(r rune) bool {
		return r == '\uFEFF' || (r != '\u0085' && unicode.IsSpace(r))
	})
}

// Len is a string's JavaScript length in UTF-16 code units, so an emoji counts two.
func Len(s string) int {
	return len(utf16.Encode([]rune(s)))
}

// Slice is String.prototype.slice(start, end) over UTF-16 code units; a negative position counts from the end. A cut
// through a surrogate pair comes out as U+FFFD, which is what Node prints for it.
func Slice(s string, start, end int) string {
	u := utf16.Encode([]rune(s))
	at := func(i int) int {
		if i < 0 {
			i += len(u)
		}
		return max(0, min(i, len(u)))
	}
	a, b := at(start), at(end)
	if a >= b {
		return ""
	}
	return string(utf16.Decode(u[a:b]))
}

// PadEnd is s.padEnd(n): spaces after s until it is n UTF-16 code units long.
func PadEnd(s string, n int) string {
	return s + strings.Repeat(" ", max(0, n-Len(s)))
}

// PadStart is s.padStart(n): spaces before s until it is n UTF-16 code units long.
func PadStart(s string, n int) string {
	return strings.Repeat(" ", max(0, n-Len(s))) + s
}
