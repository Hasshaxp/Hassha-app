// The curve against spec/curve-vectors.json, and the launch quotes the Hassha site answered on 2026-12-18.
use std::collections::HashMap;

use hassha::curve::{
    after_buy, buy_cost, buy_tokens, fee, from_terms, graduated, market_cap, progress_bps,
    sell_proceeds, units, Curve, Fees, LAMPORTS_PER_SOL, LAUNCH, LAUNCH_FEES, TOKEN_UNIT,
};
use hassha::Terms;
use serde_json::Value;

fn spec() -> Value {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../spec/curve-vectors.json");
    let text = std::fs::read_to_string(path).expect("spec/curve-vectors.json");
    serde_json::from_str(&text).expect("vectors are JSON")
}

// Every number in the vectors is a string.
fn int(v: &Value) -> u128 {
    v.as_str().expect("a string").parse().expect("an integer")
}

fn curve_of(v: &Value) -> Curve {
    Curve {
        virtual_sol: int(&v["virtualSol"]),
        virtual_tokens: int(&v["virtualTokens"]),
        real_tokens: int(&v["realTokens"]),
        supply: int(&v["supply"]),
    }
}

fn fees_of(v: &Value) -> Fees {
    Fees {
        protocol_bps: int(&v["protocolBps"]),
        creator_bps: int(&v["creatorBps"]),
    }
}

fn cases<'a>(spec: &'a Value, name: &str, count: usize) -> &'a Vec<Value> {
    let list = spec[name].as_array().expect(name);
    assert_eq!(list.len(), count, "{name} cases");
    list
}

fn states(spec: &Value) -> HashMap<String, Curve> {
    cases(spec, "states", 5)
        .iter()
        .map(|s| {
            (
                s["name"].as_str().expect("name").to_string(),
                curve_of(&s["curve"]),
            )
        })
        .collect()
}

#[test]
fn the_launch_curve_is_the_specs() {
    assert_eq!(curve_of(&spec()["launch"]), LAUNCH);
}

#[test]
fn fees_round_up() {
    let spec = spec();
    for v in cases(&spec, "fee", 30) {
        assert_eq!(
            fee(int(&v["amount"]), int(&v["bps"])),
            int(&v["fee"]),
            "{v}"
        );
    }
}

#[test]
fn market_cap_and_progress_for_every_state() {
    let spec = spec();
    for s in cases(&spec, "states", 5) {
        let c = curve_of(&s["curve"]);
        assert_eq!(
            progress_bps(c, LAUNCH.real_tokens),
            int(&s["progressBps"]),
            "{}",
            s["name"]
        );
        let want = (!s["marketCap"].is_null()).then(|| int(&s["marketCap"]));
        assert_eq!(market_cap(c), want, "{}", s["name"]);
    }
    let states = states(&spec);
    assert!(graduated(states["graduated"]));
    assert!(!graduated(states["launch"]));
    assert_eq!(
        market_cap(Curve {
            virtual_tokens: 0,
            ..LAUNCH
        }),
        None
    );
}

#[test]
fn the_curve_after_a_buy() {
    let spec = spec();
    for v in cases(&spec, "afterBuy", 8) {
        assert_eq!(
            after_buy(LAUNCH, int(&v["tokens"])),
            curve_of(&v["curve"]),
            "{v}"
        );
    }
}

#[test]
fn buys_by_sol() {
    let spec = spec();
    let states = states(&spec);
    for v in cases(&spec, "buyTokens", 210) {
        let state = states[v["state"].as_str().expect("state")];
        assert_eq!(
            buy_tokens(int(&v["lamports"]), state, fees_of(v)),
            int(&v["tokens"]),
            "{v}"
        );
    }
}

#[test]
fn buys_by_tokens() {
    let spec = spec();
    let states = states(&spec);
    for v in cases(&spec, "buyCost", 96) {
        let state = states[v["state"].as_str().expect("state")];
        assert_eq!(
            buy_cost(int(&v["tokens"]), state, fees_of(v)),
            int(&v["lamports"]),
            "{v}"
        );
    }
}

#[test]
fn sales() {
    let spec = spec();
    let states = states(&spec);
    for v in cases(&spec, "sellProceeds", 72) {
        let state = states[v["state"].as_str().expect("state")];
        assert_eq!(
            sell_proceeds(int(&v["tokens"]), state, fees_of(v)),
            int(&v["lamports"]),
            "{v}"
        );
    }
}

#[test]
fn the_sites_own_launch_quotes_2026_12_18() {
    let site = [
        (0.1, "3520918.746848"),
        (1.0, "34199203.154141"),
        (5.0, "151660777.334045"),
        (50.0, "667496111.968053"),
    ];
    for (sol, want) in site {
        let lamports = (sol * LAMPORTS_PER_SOL as f64).round() as u128;
        assert_eq!(
            units(buy_tokens(lamports, LAUNCH, LAUNCH_FEES), TOKEN_UNIT),
            want,
            "{sol} SOL"
        );
    }
}

#[test]
fn terms_from_the_site_become_the_launch_curve() {
    let terms = Terms {
        virtual_sol: 30.0,
        virtual_tokens: 1073000000.0,
        curve_tokens: 793100000.0,
        supply: 1000000000.0,
        protocol_fee_bps: Some(95.0),
        creator_fee_bps: Some(30.0),
        ..Terms::default()
    };
    assert_eq!(from_terms(&terms), Some((LAUNCH, LAUNCH_FEES)));
    // digits past the unit are cut, as the TypeScript SDK cuts them
    let fine = Terms {
        virtual_sol: 30.0000000019,
        ..terms.clone()
    };
    assert_eq!(
        from_terms(&fine).map(|(c, _)| c.virtual_sol),
        Some(30_000_000_001)
    );
    assert_eq!(
        from_terms(&Terms {
            protocol_fee_bps: None,
            ..terms.clone()
        }),
        None
    );
    assert_eq!(
        from_terms(&Terms {
            creator_fee_bps: Some(2.5),
            ..terms.clone()
        }),
        None
    );
    assert_eq!(
        from_terms(&Terms {
            supply: -1.0,
            ..terms.clone()
        }),
        None
    );
    assert_eq!(
        from_terms(&Terms {
            supply: 1e21,
            ..terms
        }),
        None
    );
}

#[test]
fn units_keep_every_digit() {
    assert_eq!(units(34_199_203_154_141, 1_000_000), "34199203.154141");
    assert_eq!(units(1_500_000_000, 1_000_000_000), "1.5");
    assert_eq!(units(7, 1_000_000), "0.000007");
    assert_eq!(units(2_000_000, 1_000_000), "2");
    assert_eq!(units(0, LAMPORTS_PER_SOL), "0");
}

#[test]
fn edges_the_vectors_leave_out() {
    // nothing spent buys nothing, and a graduated curve sells nothing more
    assert_eq!(buy_tokens(0, LAUNCH, LAUNCH_FEES), 0);
    assert_eq!(
        buy_tokens(
            LAMPORTS_PER_SOL,
            Curve {
                real_tokens: 0,
                ..LAUNCH
            },
            LAUNCH_FEES
        ),
        0
    );
    // a curve with no SOL and a spend too small to count buys nothing, where TypeScript divides by zero
    assert_eq!(
        buy_tokens(
            1,
            Curve {
                virtual_sol: 0,
                ..LAUNCH
            },
            LAUNCH_FEES
        ),
        0
    );
    // a 1 lamport sale whose fees eat it pays 0, where TypeScript answers -1
    let tiny = Curve {
        virtual_sol: 2,
        virtual_tokens: 1,
        ..LAUNCH
    };
    assert_eq!(sell_proceeds(1, tiny, LAUNCH_FEES), 0);
    assert_eq!(progress_bps(LAUNCH, 0), 0);
}
