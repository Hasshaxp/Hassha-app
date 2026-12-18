// The number formats against the TypeScript SDK's format tests, plus edges whose answers came from running format.ts.
use hassha::format::{ago, mc, pct, short, spark, tokens, usd};

#[test]
fn dollars() {
    assert_eq!(usd(None), "—");
    assert_eq!(usd(1.4), "$1.4");
    assert_eq!(usd(953.2), "$953");
    assert_eq!(usd(14545.1), "$14.5K");
    assert_eq!(usd(892672089.8), "$892.7M");
    assert_eq!(usd(5.36e9), "$5.36B");
}

#[test]
fn market_caps_keep_four_figures() {
    assert_eq!(mc(1.4016), "$1.40");
    assert_eq!(mc(1553.58), "$1.554K");
    assert_eq!(mc(45133.0), "$45.13K");
    assert_eq!(mc(451300.0), "$451.3K");
    assert_eq!(mc(1204000.0), "$1.204M");
}

#[test]
fn percent_tokens_addresses_ages_and_sparks() {
    assert_eq!(pct(3.4199, true), "+3.4%");
    assert_eq!(pct(-12.0, true), "-12.0%");
    assert_eq!(pct(224.4, true), "+224%");
    assert_eq!(pct(91.4, false), "91.4%");
    assert_eq!(tokens(34199203.154141), "34.20M");
    assert_eq!(
        short("2chu7TJy2if1R234kBUdXgwA5YYN1ku56QYzQG2Qpump", 5),
        "2chu7…Qpump"
    );
    assert_eq!(ago(1_000.0, 61_000.0), "1m");
    assert_eq!(ago(0.0, 61_000.0), "—");
    assert_eq!(spark(&[1.0, 2.0, 3.0]), "▁▅█");
    assert_eq!(spark(&[5.0]), "");
}

#[test]
fn dollar_edges() {
    let cases = [
        (0.0, "$0"),
        (-0.0, "$0"),
        (0.005, "$0.01"),
        (1.005, "$1.01"),
        (9.999, "$10"),
        (999.5, "$1,000"),
        (999.4, "$999"),
        (1000.0, "$1.00K"),
        (9999.99, "$10.00K"),
        (99999.0, "$100.0K"),
        (999999.0, "$1000K"),
        (99999999.0, "$100.00M"),
        (999999999.0, "$1000.0M"),
        (1.5e12, "$1500.00B"),
        (-1234.5, "-$1.23K"),
        (-0.4, "-$0.4"),
        (5e21, "$5000000000000.00B"),
    ];
    for (n, want) in cases {
        assert_eq!(usd(n), want, "{n}");
    }
    assert_eq!(usd(f64::NAN), "—");
    assert_eq!(usd(f64::INFINITY), "—");
}

#[test]
fn market_cap_edges() {
    let cases = [
        (0.0, "$0.00"),
        (9.995, "$9.99"),
        (10.0, "$10"),
        (999.5, "$1000"),
        (1000.0, "$1.000K"),
        (9999.5, "$9.999K"),
        (99999.5, "$100.00K"),
        (999999.0, "$1000.0K"),
        (5e9, "$5.000B"),
        (-45133.0, "-$45.13K"),
        (0.125, "$0.13"),
    ];
    for (n, want) in cases {
        assert_eq!(mc(n), want, "{n}");
    }
    assert_eq!(mc(None), "—");
}

#[test]
fn percent_edges() {
    let cases = [
        (0.0, true, "0.0%"),
        (0.05, true, "+0.1%"),
        (-0.05, true, "-0.1%"),
        (99.95, true, "+100.0%"),
        (100.0, true, "+100%"),
        (100.5, true, "+101%"),
        (1234.5, true, "+1,235%"),
        (-1234.5, false, "-1,235%"),
        (-0.04, false, "-0.0%"),
        (12.25, true, "+12.3%"),
        (12.35, true, "+12.3%"),
    ];
    for (n, signed, want) in cases {
        assert_eq!(pct(n, signed), want, "{n} {signed}");
    }
}

#[test]
fn token_edges() {
    let cases = [
        (0.0, "0.00"),
        (5.0, "5.00"),
        (-5.0, "-5.00"),
        (9.995, "9.99"),
        (10.0, "10"),
        (999.5, "1000"),
        (1000.0, "1.0K"),
        (999950.0, "1000.0K"),
        (999999999.0, "1000.00M"),
        (1e9, "1.00B"),
        (-2.5e9, "-2.50B"),
        (0.125, "0.13"),
    ];
    for (n, want) in cases {
        assert_eq!(tokens(n), want, "{n}");
    }
}

#[test]
fn addresses_count_like_javascript() {
    assert_eq!(short("abc", 4), "abc…abc");
    assert_eq!(short("abcdefghij", 3), "abc…hij");
    assert_eq!(short("abc", 0), "…abc");
    // a character outside the BMP is two UTF-16 units, as JavaScript counts it
    assert_eq!(short("𝔸frogcoin𝔸", 3), "𝔸f…n𝔸");
    assert_eq!(short("", 4), "—");
    assert_eq!(short(None, 4), "—");
}

#[test]
fn ages() {
    let cases = [
        (1000.0, 1000.0, "0s"),
        (1000.0, 1499.0, "0s"),
        (1000.0, 1500.0, "1s"),
        (1000.0, 500.0, "0s"),
        (1.0, 60000.0, "1m"),
        (1.0, 3600000.0, "1h"),
        (1.0, 172799999.0, "2d"),
        (1.0, 525.0 * 86400000.0 + 1.0, "525d"),
    ];
    for (t, now, want) in cases {
        assert_eq!(ago(t, now), want, "{t} {now}");
    }
    assert_eq!(ago(None, 5.0), "—");
    assert_eq!(ago(f64::NAN, 5.0), "—");
}

#[test]
fn sparks() {
    assert_eq!(spark(&[2.0, 2.0, 2.0]), "▄▄▄");
    assert_eq!(spark(&[1.0, f64::NAN, 3.0, 2.0]), "▁█▅");
    assert_eq!(spark(&[0.0, 7.0, 3.5, 1.0]), "▁█▅▂");
    assert_eq!(spark(&[]), "");
}
