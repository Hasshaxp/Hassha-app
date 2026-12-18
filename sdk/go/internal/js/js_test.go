package js

// Each expectation is what Node prints for the same call.

import (
	"math"
	"testing"
)

func TestToFixedRoundsTheExactValueHalfUp(t *testing.T) {
	cases := []struct {
		x      float64
		digits int
		want   string
	}{
		{0.125, 2, "0.13"},
		{12.25, 1, "12.3"},
		{2.5, 0, "3"},
		{0.5, 0, "1"},
		{-2.5, 0, "-3"},
		{1.005, 2, "1.00"}, // 1.005 is stored a hair below, so it rounds down
		{-0.001, 2, "-0.00"},
		{0, 2, "0.00"},
		{math.Copysign(0, -1), 2, "0.00"},
		{1e21, 2, "1e+21"},
		{-1e21, 2, "-1e+21"},
		{34.199203154141, 2, "34.20"},
	}
	for _, c := range cases {
		if got := ToFixed(c.x, c.digits); got != c.want {
			t.Errorf("ToFixed(%v, %d) = %q, want %q", c.x, c.digits, got, c.want)
		}
	}
}

func TestLocaleGroupsAndRoundsTheShortestDecimal(t *testing.T) {
	cases := []struct {
		x       float64
		maxFrac int
		want    string
	}{
		{1.005, 2, "1.01"},
		{8.345, 2, "8.35"},
		{999.5, 0, "1,000"},
		{2.5, 0, "3"},
		{0.125, 2, "0.13"},
		{1234.5678, 3, "1,234.568"},
		{98796, 3, "98,796"},
		{1e21, 3, "1,000,000,000,000,000,000,000"},
		{5e-324, 3, "0"},
		{math.Copysign(0, -1), 3, "-0"},
		{-0.0001, 3, "-0"},
		{-1234567, 3, "-1,234,567"},
	}
	for _, c := range cases {
		if got := Locale(c.x, c.maxFrac); got != c.want {
			t.Errorf("Locale(%v, %d) = %q, want %q", c.x, c.maxFrac, got, c.want)
		}
	}
}

func TestStringSwitchesToExponentsOutsideTheMiddle(t *testing.T) {
	cases := []struct {
		x    float64
		want string
	}{
		{1e-7, "1e-7"},
		{5e-7, "5e-7"},
		{0.000001, "0.000001"},
		{1e21, "1e+21"},
		{1.5e21, "1.5e+21"},
		{123456789012345680000, "123456789012345680000"},
		{math.Copysign(0, -1), "0"},
		{0.1, "0.1"},
		{85.005, "85.005"},
		{math.Inf(-1), "-Infinity"},
	}
	for _, c := range cases {
		if got := String(c.x); got != c.want {
			t.Errorf("String(%v) = %q, want %q", c.x, got, c.want)
		}
	}
}

func TestStringsCountUTF16(t *testing.T) {
	if got := Trim("\uFEFF x \u0085"); got != "x \u0085" {
		t.Errorf("Trim: got %q", got)
	}
	if Len("𝔸") != 2 || Len("abc") != 3 {
		t.Errorf("Len: got %d and %d, want 2 and 3", Len("𝔸"), Len("abc"))
	}
	slices := []struct {
		s          string
		start, end int
		want       string
	}{
		{"abc", -2, 3, "bc"},
		{"abc", 0, 5, "abc"},
		{"abc", 2, 1, ""},
		{"a𝔸b", 0, 2, "a\uFFFD"}, // half a surrogate pair prints as U+FFFD, as from Node
		{"a𝔸b", 1, 3, "𝔸"},
	}
	for _, c := range slices {
		if got := Slice(c.s, c.start, c.end); got != c.want {
			t.Errorf("Slice(%q, %d, %d) = %q, want %q", c.s, c.start, c.end, got, c.want)
		}
	}
	if got := PadEnd("𝔸", 4); got != "𝔸  " {
		t.Errorf("PadEnd: got %q", got)
	}
	if got := PadStart("ab", 4); got != "  ab" {
		t.Errorf("PadStart: got %q", got)
	}
}
