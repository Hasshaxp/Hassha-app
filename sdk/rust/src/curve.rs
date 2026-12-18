//! pump.fun's bonding curve in whole numbers: SOL in lamports (1 SOL = 1,000,000,000) and tokens in raw units (6
//! decimals, 1 token = 1,000,000). Every function rounds the way pump.fun's program and its SDK round, so a quote here
//! is the quote the Hassha site shows for the same curve and fees.
//!
//! The math is `u128`. Every amount pump.fun keeps fits in a `u64`, and for those the products here never overflow.
//!
//! ```
//! use hassha::curve::{buy_tokens, units, LAMPORTS_PER_SOL, LAUNCH, LAUNCH_FEES, TOKEN_UNIT};
//!
//! // a creator's first buy of 1 SOL at launch
//! let tokens = buy_tokens(LAMPORTS_PER_SOL, LAUNCH, LAUNCH_FEES);
//! assert_eq!(units(tokens, TOKEN_UNIT), "34199203.154141");
//! ```

use crate::format::js_string;
use crate::types::Terms;

/// A curve's reserves. `real_tokens` is what is still for sale; when it reaches 0 the coin graduates into a pool.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Curve {
    pub virtual_sol: u128,
    pub virtual_tokens: u128,
    pub real_tokens: u128,
    pub supply: u128,
}

/// Fees in basis points (1 bp = 0.01%). pump.fun takes `protocol_bps` and pays the coin's creator `creator_bps`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fees {
    pub protocol_bps: u128,
    pub creator_bps: u128,
}

pub const LAMPORTS_PER_SOL: u128 = 1_000_000_000;
pub const TOKEN_UNIT: u128 = 1_000_000;

/// A brand new pump.fun coin, as pump.fun's global account sets it (read live from `/api/launch?action=terms`).
pub const LAUNCH: Curve = Curve {
    virtual_sol: 30_000_000_000,
    virtual_tokens: 1_073_000_000_000_000,
    real_tokens: 793_100_000_000_000,
    supply: 1_000_000_000_000_000,
};

/// The fees a launch pays today: 0.95% to pump.fun and 0.30% to the creator (read live from the same terms).
pub const LAUNCH_FEES: Fees = Fees {
    protocol_bps: 95,
    creator_bps: 30,
};

const BPS: u128 = 10_000;

/// A fee on `amount`, rounded up the way the program rounds it.
pub fn fee(amount: u128, bps: u128) -> u128 {
    (amount * bps).div_ceil(BPS)
}

/// The curve and fees from the terms the site answers ([`Client::terms`](crate::Client::terms)), whose figures are in
/// SOL and whole tokens. `None` when the terms carry no fees or a figure that is not a plain non-negative decimal.
pub fn from_terms(terms: &Terms) -> Option<(Curve, Fees)> {
    let fees = Fees {
        protocol_bps: whole_number(terms.protocol_fee_bps?)?,
        creator_bps: whole_number(terms.creator_fee_bps?)?,
    };
    let curve = Curve {
        virtual_sol: raw_units(terms.virtual_sol, 9)?,
        virtual_tokens: raw_units(terms.virtual_tokens, 6)?,
        real_tokens: raw_units(terms.curve_tokens, 6)?,
        supply: raw_units(terms.supply, 6)?,
    };
    Some((curve, fees))
}

/// Tokens that `lamports` buys, fees included in the spend. Capped at what is left on the curve.
pub fn buy_tokens(lamports: u128, curve: Curve, fees: Fees) -> u128 {
    if lamports == 0 || curve.virtual_tokens == 0 {
        return 0;
    }
    let input = (lamports - 1) * BPS / (BPS + fees.protocol_bps + fees.creator_bps);
    // a curve with no SOL and a spend too small to count buys nothing
    let out = (input * curve.virtual_tokens)
        .checked_div(curve.virtual_sol + input)
        .unwrap_or(0);
    out.min(curve.real_tokens)
}

/// Lamports it costs to buy exactly `tokens`, fees included. Capped at what is left on the curve.
///
/// # Panics
///
/// When the curve's virtual tokens do not exceed the tokens bought, which no pump.fun curve allows.
pub fn buy_cost(tokens: u128, curve: Curve, fees: Fees) -> u128 {
    if tokens == 0 || curve.virtual_tokens == 0 {
        return 0;
    }
    let n = tokens.min(curve.real_tokens);
    let sol = price(n, curve);
    sol + fee(sol, fees.protocol_bps) + fee(sol, fees.creator_bps)
}

/// Lamports a sale of `tokens` pays out, after fees. A sale too small to cover its fees pays 0.
pub fn sell_proceeds(tokens: u128, curve: Curve, fees: Fees) -> u128 {
    if tokens == 0 || curve.virtual_tokens == 0 {
        return 0;
    }
    let sol = tokens * curve.virtual_sol / (curve.virtual_tokens + tokens);
    sol.saturating_sub(fee(sol, fees.protocol_bps))
        .saturating_sub(fee(sol, fees.creator_bps))
}

/// The curve after someone buys exactly `tokens` (the reserves move by the price, never by the fees).
///
/// # Panics
///
/// When the curve's virtual tokens do not exceed the tokens bought, which no pump.fun curve allows.
pub fn after_buy(curve: Curve, tokens: u128) -> Curve {
    let n = tokens.min(curve.real_tokens);
    if n == 0 {
        return curve;
    }
    Curve {
        virtual_sol: curve.virtual_sol + price(n, curve),
        virtual_tokens: curve.virtual_tokens - n,
        real_tokens: curve.real_tokens - n,
        supply: curve.supply,
    }
}

/// The coin's market cap in lamports: the curve's price times the whole supply. `None` for a curve with no virtual
/// tokens, which has no price.
pub fn market_cap(curve: Curve) -> Option<u128> {
    if curve.virtual_tokens == 0 {
        return None;
    }
    Some(curve.virtual_sol * curve.supply / curve.virtual_tokens)
}

/// How far through the curve a coin is, in basis points (10,000 means graduated), against `start`, the tokens for sale
/// at launch (`LAUNCH.real_tokens` for a pump.fun coin).
pub fn progress_bps(curve: Curve, start: u128) -> u128 {
    if start == 0 {
        return 0;
    }
    let sold = start.saturating_sub(curve.real_tokens);
    sold * BPS / start
}

/// True once every token on the curve has sold.
pub fn graduated(curve: Curve) -> bool {
    curve.real_tokens == 0
}

/// Whole SOL from lamports, or whole tokens from raw units, as a decimal string with every digit kept.
///
/// # Panics
///
/// When `unit` is 0.
pub fn units(raw: u128, unit: u128) -> String {
    let places = unit.to_string().len() - 1;
    let whole = raw / unit;
    let frac = format!("{:0>places$}", raw % unit);
    let frac = frac.trim_end_matches('0');
    if frac.is_empty() {
        whole.to_string()
    } else {
        format!("{whole}.{frac}")
    }
}

// Lamports the curve asks for `n` tokens before fees: n * virtual SOL / (virtual tokens - n), plus one. A denominator
// of zero or less panics on the division, as the TypeScript SDK throws.
fn price(n: u128, curve: Curve) -> u128 {
    n * curve.virtual_sol / curve.virtual_tokens.saturating_sub(n) + 1
}

// A figure in whole SOL or tokens as raw units, read from its decimal digits the way the TypeScript SDK reads them
// (extra digits are cut, not rounded).
fn raw_units(v: f64, places: usize) -> Option<u128> {
    let text = js_string(v);
    let (int, frac) = text.split_once('.').unwrap_or((&text, ""));
    if int.is_empty() || !int.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let frac: String = frac
        .chars()
        .chain(std::iter::repeat('0'))
        .take(places)
        .collect();
    if !frac.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let scale = 10u128.pow(places as u32);
    int.parse::<u128>()
        .ok()?
        .checked_mul(scale)?
        .checked_add(frac.parse().ok()?)
}

// A fee in basis points as an integer, which only a whole non-negative number is.
fn whole_number(v: f64) -> Option<u128> {
    (v.fract() == 0.0 && (0.0..3.4e38).contains(&v)).then_some(v as u128)
}
