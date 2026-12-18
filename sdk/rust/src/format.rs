//! How Hassha writes numbers: dollars short where a row is narrow, market caps to four figures, ages short, addresses
//! shortened. Unknown stays a dash.
//!
//! Every function gives the same text as the TypeScript SDK's `format.ts`, so the helpers at the bottom copy
//! JavaScript's own number printing (`String(n)`, `toFixed`, `toLocaleString`) digit for digit.

/// What an unknown figure prints as.
pub(crate) const DASH: &str = "—";

/// Dollars, short: `$1.4`, `$953`, `$14.5K`, `$892.7M`, `$5.36B`.
pub fn usd(n: impl Into<Option<f64>>) -> String {
    let Some(n) = n.into().filter(|n| n.is_finite()) else {
        return DASH.to_string();
    };
    let s = if n < 0.0 { "-" } else { "" };
    let a = n.abs();
    if a < 1000.0 {
        return format!("{s}${}", locale(a, if a < 10.0 { 2 } else { 0 }));
    }
    if a < 1e6 {
        let places = if a < 1e4 {
            2
        } else if a < 1e5 {
            1
        } else {
            0
        };
        return format!("{s}${}K", to_fixed(a / 1e3, places));
    }
    if a < 1e9 {
        return format!("{s}${}M", to_fixed(a / 1e6, if a < 1e8 { 2 } else { 1 }));
    }
    format!("{s}${}B", to_fixed(a / 1e9, 2))
}

/// A market cap with four figures: `$45.13K`, `$1.204M`.
pub fn mc(n: impl Into<Option<f64>>) -> String {
    let Some(n) = n.into().filter(|n| n.is_finite()) else {
        return DASH.to_string();
    };
    let s = if n < 0.0 { "-" } else { "" };
    let a = n.abs();
    if a < 1000.0 {
        return format!("{s}${}", to_fixed(a, if a < 10.0 { 2 } else { 0 }));
    }
    let (d, u) = if a < 1e6 {
        (1e3, "K")
    } else if a < 1e9 {
        (1e6, "M")
    } else {
        (1e9, "B")
    };
    let v = a / d;
    let places = if v < 10.0 {
        3
    } else if v < 100.0 {
        2
    } else {
        1
    };
    format!("{s}${}{u}", to_fixed(v, places))
}

/// A percent to one decimal, whole from 100 up: `+3.4%`, `-12.0%`, `+224%`. `signed` adds the plus sign.
pub fn pct(n: impl Into<Option<f64>>, signed: bool) -> String {
    let Some(n) = n.into().filter(|n| n.is_finite()) else {
        return DASH.to_string();
    };
    let s = if n < 0.0 {
        "-"
    } else if signed && n > 0.0 {
        "+"
    } else {
        ""
    };
    let a = n.abs();
    if a >= 100.0 {
        format!("{s}{}%", locale(js_round(a), 3))
    } else {
        format!("{s}{}%", to_fixed(a, 1))
    }
}

/// A token amount, short: `950`, `12.5K`, `34.20M`, `1.00B`.
pub fn tokens(n: impl Into<Option<f64>>) -> String {
    let Some(n) = n.into().filter(|n| n.is_finite()) else {
        return DASH.to_string();
    };
    let a = n.abs();
    if a < 1e3 {
        return to_fixed(n, if a < 10.0 { 2 } else { 0 });
    }
    if a < 1e6 {
        return format!("{}K", to_fixed(n / 1e3, 1));
    }
    if a < 1e9 {
        return format!("{}M", to_fixed(n / 1e6, 2));
    }
    format!("{}B", to_fixed(n / 1e9, 2))
}

/// An address shortened to its first and last `n` characters: `2chu7…Qpump`.
pub fn short<'a>(a: impl Into<Option<&'a str>>, n: usize) -> String {
    match a.into() {
        Some(a) if !a.is_empty() => {
            let len = utf16_len(a);
            // JavaScript's slice(-0) is the whole string
            let tail = if n == 0 { 0 } else { len.saturating_sub(n) };
            format!("{}…{}", utf16_slice(a, 0, n), utf16_slice(a, tail, len))
        }
        _ => DASH.to_string(),
    }
}

/// How long ago `t` was, both in milliseconds since 1970: `42s`, `5m`, `3h`, `2d`. A zero time is unknown.
pub fn ago(t: impl Into<Option<f64>>, now: f64) -> String {
    let Some(t) = t.into().filter(|t| *t != 0.0 && !t.is_nan()) else {
        return DASH.to_string();
    };
    let s = js_round((now - t) / 1000.0).max(0.0);
    if s < 60.0 {
        return format!("{}s", js_string(s));
    }
    let m = (s / 60.0).floor();
    if m < 60.0 {
        return format!("{}m", js_string(m));
    }
    let h = (m / 60.0).floor();
    if h < 48.0 {
        format!("{}h", js_string(h))
    } else {
        format!("{}d", js_string((h / 24.0).floor()))
    }
}

/// A row of block characters for a series, low to high: `▁▂▃▄▅▆▇█`. Empty under two finite values.
pub fn spark(values: &[f64]) -> String {
    const BARS: [char; 8] = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];
    let v: Vec<f64> = values.iter().copied().filter(|x| x.is_finite()).collect();
    if v.len() < 2 {
        return String::new();
    }
    let lo = v.iter().copied().fold(f64::INFINITY, f64::min);
    let hi = v.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    v.iter()
        .filter_map(|&x| {
            let i = if hi == lo {
                3.0
            } else {
                js_round((x - lo) / (hi - lo) * 7.0)
            };
            // a bar JavaScript cannot index joins as nothing
            if i.is_nan() {
                None
            } else {
                BARS.get(i as usize).copied()
            }
        })
        .collect()
}

// ---- JavaScript's number printing, which the TypeScript SDK's output is made of

/// `String(n)`: the shortest digits that read back as `n`, in exponent form from 1e21 and below 1e-6.
pub(crate) fn js_string(n: f64) -> String {
    if n.is_nan() {
        return "NaN".to_string();
    }
    if n == 0.0 {
        return "0".to_string();
    }
    let sign = if n < 0.0 { "-" } else { "" };
    if n.is_infinite() {
        return format!("{sign}Infinity");
    }
    let (digits, point) = shortest(n.abs());
    let k = digits.len() as i32;
    let body = if k <= point && point <= 21 {
        format!("{digits}{}", "0".repeat((point - k) as usize))
    } else if 0 < point && point <= 21 {
        let (int, frac) = digits.split_at(point as usize);
        format!("{int}.{frac}")
    } else if -6 < point && point <= 0 {
        format!("0.{}{digits}", "0".repeat(-point as usize))
    } else {
        let (first, rest) = digits.split_at(1);
        let dot = if rest.is_empty() { "" } else { "." };
        let e = point - 1;
        format!(
            "{first}{dot}{rest}e{}{}",
            if e < 0 { "-" } else { "+" },
            e.abs()
        )
    };
    format!("{sign}{body}")
}

/// `x.toFixed(places)`: the exact value of the double, rounded half up.
pub(crate) fn to_fixed(x: f64, places: usize) -> String {
    if x.is_nan() {
        return "NaN".to_string();
    }
    if x.abs() >= 1e21 {
        return js_string(x);
    }
    let sign = if x < 0.0 { "-" } else { "" };
    // 1100 places hold every digit a double has, so the rounding below sees its exact value
    let exact = format!("{:.1100}", x.abs());
    let (int, frac) = exact.split_once('.').unwrap_or((&exact, ""));
    let (int, frac) = round_half_up(int, frac, places);
    if places == 0 {
        format!("{sign}{int}")
    } else {
        format!("{sign}{int}.{frac}")
    }
}

/// `x.toLocaleString("en-US", { maximumFractionDigits })`: ICU rounds the shortest digits that read back as `x` half
/// away from zero, drops trailing zeros and groups the thousands.
pub(crate) fn locale(x: f64, max_fraction: usize) -> String {
    if x.is_nan() {
        return "NaN".to_string();
    }
    let sign = if x.is_sign_negative() { "-" } else { "" };
    if x.is_infinite() {
        return format!("{sign}∞");
    }
    let (digits, point) = if x == 0.0 {
        ("0".to_string(), 1)
    } else {
        shortest(x.abs())
    };
    let (int, frac) = if point <= 0 {
        (
            "0".to_string(),
            format!("{}{digits}", "0".repeat(-point as usize)),
        )
    } else if point as usize >= digits.len() {
        let zeros = "0".repeat(point as usize - digits.len());
        (format!("{digits}{zeros}"), String::new())
    } else {
        let (int, frac) = digits.split_at(point as usize);
        (int.to_string(), frac.to_string())
    };
    let (int, frac) = round_half_up(&int, &frac, max_fraction);
    let frac = frac.trim_end_matches('0');
    let mut grouped = String::new();
    for (i, c) in int.chars().enumerate() {
        if i > 0 && (int.len() - i) % 3 == 0 {
            grouped.push(',');
        }
        grouped.push(c);
    }
    if frac.is_empty() {
        format!("{sign}{grouped}")
    } else {
        format!("{sign}{grouped}.{frac}")
    }
}

/// `Math.round(x)`: halves go up, toward positive infinity.
pub(crate) fn js_round(x: f64) -> f64 {
    let f = x.floor();
    if x - f >= 0.5 {
        f + 1.0
    } else {
        f
    }
}

/// `Number(s)`: blank is 0, `0x`, `0o` and `0b` prefixes and `Infinity` are read, anything else unreadable is NaN.
pub(crate) fn js_number(s: &str) -> f64 {
    let t = s.trim_matches(is_js_space);
    if t.is_empty() {
        return 0.0;
    }
    let radix = match t.get(..2) {
        Some("0x" | "0X") => 16,
        Some("0o" | "0O") => 8,
        Some("0b" | "0B") => 2,
        _ => 10,
    };
    if radix != 10 {
        let digits = &t[2..];
        if digits.is_empty() {
            return f64::NAN;
        }
        return digits
            .chars()
            .try_fold(0.0, |n, c| {
                c.to_digit(radix)
                    .map(|d| n * f64::from(radix) + f64::from(d))
            })
            .unwrap_or(f64::NAN);
    }
    let unsigned = t.strip_prefix(['+', '-']).unwrap_or(t);
    if unsigned == "Infinity" {
        return if t.starts_with('-') {
            f64::NEG_INFINITY
        } else {
            f64::INFINITY
        };
    }
    if is_decimal(unsigned) {
        t.parse().unwrap_or(f64::NAN)
    } else {
        f64::NAN
    }
}

/// JavaScript's white space and line ends, which `trim()` and `Number()` skip.
pub(crate) fn is_js_space(c: char) -> bool {
    (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}'
}

/// A string's length as JavaScript counts it, in UTF-16 units.
pub(crate) fn utf16_len(s: &str) -> usize {
    s.encode_utf16().count()
}

/// `s.slice(start, end)` in UTF-16 units. A pair cut in half prints as U+FFFD, as Node writes it out.
pub(crate) fn utf16_slice(s: &str, start: usize, end: usize) -> String {
    let units: Vec<u16> = s.encode_utf16().collect();
    let end = end.min(units.len());
    String::from_utf16_lossy(&units[start.min(end)..end])
}

// The shortest digits that read back as `x` (positive and finite), with the point after `point` of them:
// x = 0.digits * 10^point. When x lies exactly halfway between two such strings, JavaScript keeps the one ending in an
// even digit where Rust's formatter keeps the upper one, so that case is settled here.
fn shortest(x: f64) -> (String, i32) {
    let (digits, point) = scientific(&format!("{x:e}"));
    // 800 places hold every digit a double has
    let (exact, exact_point) = scientific(&format!("{x:.800e}"));
    let k = digits.len();
    if exact.len() == k + 1 && exact.ends_with('5') && exact_point == point {
        let lower = &exact[..k];
        let (even, even_point) = if (lower.as_bytes()[k - 1] - b'0').is_multiple_of(2) {
            (lower.to_string(), point)
        } else {
            let (upper, _) = round_half_up(lower, "5", 0);
            if upper.len() > k {
                (upper[..k].to_string(), point + 1)
            } else {
                (upper, point)
            }
        };
        if format!("0.{even}e{even_point}").parse() == Ok(x) {
            return (even, even_point);
        }
    }
    (digits, point)
}

// Digits without trailing zeros, and the point, from Rust's exponent form: "1.25e3" is ("125", 4).
fn scientific(s: &str) -> (String, i32) {
    let (mantissa, exp) = s.split_once('e').unwrap_or((s, "0"));
    let digits: String = mantissa.chars().filter(|c| *c != '.').collect();
    let digits = digits.trim_end_matches('0');
    let digits = if digits.is_empty() { "0" } else { digits };
    (digits.to_string(), exp.parse::<i32>().unwrap_or(0) + 1)
}

// Rounds int.frac to `places` fraction digits, half up, and pads the fraction to exactly that many.
fn round_half_up(int: &str, frac: &str, places: usize) -> (String, String) {
    let mut digits: Vec<u8> = int.bytes().collect();
    digits.extend(frac.bytes().chain(std::iter::repeat(b'0')).take(places));
    if frac.as_bytes().get(places).is_some_and(|d| *d >= b'5') {
        let mut i = digits.len();
        loop {
            if i == 0 {
                digits.insert(0, b'1');
                break;
            }
            i -= 1;
            if digits[i] == b'9' {
                digits[i] = b'0';
            } else {
                digits[i] += 1;
                break;
            }
        }
    }
    let split = digits.len() - places;
    let text = String::from_utf8_lossy(&digits).into_owned();
    (text[..split].to_string(), text[split..].to_string())
}

// The decimal literal Number() reads: digits with an optional point and exponent, at least one digit before the e.
fn is_decimal(s: &str) -> bool {
    let all_digits = |p: &str| p.bytes().all(|b| b.is_ascii_digit());
    let (mantissa, exp) = match s.find(['e', 'E']) {
        Some(i) => (&s[..i], Some(&s[i + 1..])),
        None => (s, None),
    };
    let (int, frac) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let mantissa_ok = all_digits(int) && all_digits(frac) && !(int.is_empty() && frac.is_empty());
    let exp_ok = exp.is_none_or(|e| {
        let e = e.strip_prefix(['+', '-']).unwrap_or(e);
        !e.is_empty() && all_digits(e)
    });
    mantissa_ok && exp_ok
}

#[cfg(test)]
mod tests {
    use super::*;

    // Every expected string below is what Node 26 prints for the same call.
    #[test]
    fn string_of_a_number() {
        let cases = [
            (0.000001, "0.000001"),
            (1e-7, "1e-7"),
            (1e21, "1e+21"),
            (1e20, "100000000000000000000"),
            (-0.0, "0"),
            (123e-20, "1.23e-18"),
            (5e-324, "5e-324"),
            (f64::MAX, "1.7976931348623157e+308"),
            (0.1 + 0.2, "0.30000000000000004"),
            (34199203.154141, "34199203.154141"),
            (-1.5, "-1.5"),
            (85.005, "85.005"),
            (f64::INFINITY, "Infinity"),
            // exactly halfway between .2 and .3: JavaScript keeps the even digit, Rust's {} prints .3
            (1588623790005058.0 + 0.25, "1588623790005058.2"),
            (213153906090484.0 + 0.125, "213153906090484.12"),
        ];
        for (n, want) in cases {
            assert_eq!(js_string(n), want, "{n:e}");
        }
        assert_eq!(js_string(f64::NAN), "NaN");
        assert_eq!(
            locale(1588623790005058.0 + 0.25, 1),
            "1,588,623,790,005,058.2"
        );
    }

    #[test]
    fn fixed_rounds_the_exact_value_half_up() {
        assert_eq!(to_fixed(1.005, 2), "1.00");
        assert_eq!(to_fixed(1.0005, 3), "1.000");
        assert_eq!(to_fixed(0.125, 2), "0.13");
        assert_eq!(to_fixed(2.5, 0), "3");
        assert_eq!(to_fixed(-0.0001, 2), "-0.00");
        assert_eq!(to_fixed(9.9999, 2), "10.00");
        assert_eq!(to_fixed(1e21, 2), "1e+21");
        assert_eq!(to_fixed(0.95, 2), "0.95");
    }

    #[test]
    fn locale_rounds_the_shortest_digits_half_away_from_zero() {
        assert_eq!(locale(1.005, 2), "1.01");
        assert_eq!(locale(0.125, 2), "0.13");
        assert_eq!(locale(2.5, 0), "3");
        assert_eq!(locale(999.5, 0), "1,000");
        assert_eq!(locale(-0.0, 3), "-0");
        assert_eq!(locale(-0.0001, 3), "-0");
        assert_eq!(locale(1234.5678, 3), "1,234.568");
        assert_eq!(locale(1e21, 3), "1,000,000,000,000,000,000,000");
        assert_eq!(locale(98796.0, 3), "98,796");
        assert_eq!(locale(f64::INFINITY, 3), "∞");
        assert_eq!(locale(8.345, 2), "8.35");
        assert_eq!(locale(8.335, 2), "8.34");
    }

    #[test]
    fn number_of_a_string() {
        assert_eq!(js_number("0x1A"), 26.0);
        assert_eq!(js_number(" 1.5 "), 1.5);
        assert_eq!(js_number(""), 0.0);
        assert_eq!(js_number("+.5e1"), 5.0);
        assert_eq!(js_number("5."), 5.0);
        assert_eq!(js_number("1E3"), 1000.0);
        assert_eq!(js_number("Infinity"), f64::INFINITY);
        assert_eq!(js_number("\u{feff}2"), 2.0);
        for nan in [
            "1_0", "inf", "nan", "\u{85}1", ".", "-0x10", "1e", "0x", "abc",
        ] {
            assert!(js_number(nan).is_nan(), "{nan:?}");
        }
    }

    #[test]
    fn rounding_like_math_round() {
        assert_eq!(js_round(2.5), 3.0);
        assert_eq!(js_round(-2.5), -2.0);
        assert_eq!(js_round(0.49999999999999994), 0.0);
    }
}
