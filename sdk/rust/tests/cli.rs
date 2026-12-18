// The hassha command against a fake site. The expected lines are what the TypeScript CLI prints for the same answers.
mod common;

use common::{ok, status, Answer, Site};
use hassha::cli::{run, HELP};

const TERMS: &str = r#"{"venue":"pump.fun","creatorFeeBps":30,"protocolFeeBps":95,"holderRewards":false,"createV2":true,"supply":1000000000,"curveTokens":793100000,"virtualSol":30,"virtualTokens":1073000000,"graduationSol":85.005,"maxDevSol":85,"site":null,"at":1}"#;
const QUOTE: &str = r#"{"sol":1,"tokens":34199203.154141,"pct":3.4199203154141005}"#;

fn launch_site() -> Site {
    Site::new(|asked| match asked.target.as_str() {
        "/api/launch?action=terms" => ok(TERMS),
        "/api/launch?action=quote&sol=1" => ok(QUOTE),
        "/api/launch?action=quote&sol=0.5" => ok(r#"{"sol":0.5,"tokens":17.5,"pct":0.0000017}"#),
        _ => status(
            400,
            r#"{"error":"The dev buy is between 0 and 85 SOL.","code":"INVALID_INPUT"}"#,
        ),
    })
}

fn hassha(args: &[&str]) -> (Result<i32, hassha::Error>, String) {
    let mut out = Vec::new();
    let code = run(args, &mut out);
    (code, String::from_utf8(out).expect("utf-8"))
}

#[test]
fn quote() {
    let site = launch_site();
    let (code, out) = hassha(&["quote", "1", "--url", &site.url]);
    assert_eq!(code, Ok(0));
    assert_eq!(
        out,
        "1 SOL at launch buys 34.20M tokens, 3.42% of the supply\n\
         The curve math here gives 34199203.154141 tokens: the same as the site\n\
         Fees on the curve: 0.95% to pump.fun, 0.30% to the creator. The coin graduates at 85.005 SOL.\n"
    );
    assert_eq!(
        site.targets(),
        ["/api/launch?action=terms", "/api/launch?action=quote&sol=1"]
    );
}

#[test]
fn quote_names_a_site_that_disagrees() {
    let site = launch_site();
    let (code, out) = hassha(&["--url", &site.url, "quote", "0.5"]);
    assert_eq!(code, Ok(0));
    assert!(
        out.starts_with("0.5 SOL at launch buys 18 tokens, 0.00% of the supply\n"),
        "{out}"
    );
    assert!(
        out.contains("The curve math here gives 17376518.16691 tokens: the site answered 17.5\n"),
        "{out}"
    );
}

#[test]
fn quote_as_json() {
    let site = launch_site();
    let (code, out) = hassha(&["quote", "--json", "1", "--url", &site.url]);
    assert_eq!(code, Ok(0));
    assert_eq!(
        out,
        r#"{
  "site": {
    "sol": 1,
    "tokens": 34199203.154141,
    "pct": 3.4199203154141005
  },
  "local": {
    "tokens": "34199203.154141"
  }
}
"#
    );
}

#[test]
fn quote_refusals() {
    let site = launch_site();
    for bad in ["abc", "0", "-1", "", "Infinity"] {
        let (code, out) = hassha(&["quote", bad, "--url", &site.url]);
        let e = code.unwrap_err();
        assert_eq!(
            (e.code.as_str(), e.message.as_str()),
            (
                "USAGE",
                "Give the SOL for the first buy, e.g. hassha quote 1"
            )
        );
        assert!(out.is_empty());
    }
    assert!(site.asked().is_empty());
    let e = hassha(&["quote", "86", "--url", &site.url]).0.unwrap_err();
    assert_eq!((e.status, e.code.as_str()), (400, "INVALID_INPUT"));
    assert_eq!(e.to_string(), "The dev buy is between 0 and 85 SOL.");
}

#[test]
fn help_and_unknown_commands() {
    for args in [&[][..], &["help"], &["--help"], &["-h"]] {
        let (code, out) = hassha(args);
        assert_eq!((code, out), (Ok(0), format!("{HELP}\n")));
    }
    let (code, out) = hassha(&["nope", "--url", "https://hassha.example"]);
    assert_eq!((code, out), (Ok(2), format!("{HELP}\n")));
    // with no site the client is refused first, as the TypeScript CLI refuses it
    let e = hassha(&["nope", "--url", "hassha.example"]).0.unwrap_err();
    assert_eq!(e.code, "NO_BASE_URL");
}

#[test]
fn coin_lines() {
    let mint = "2chu7TJy2if1R234kBUdXgwA5YYN1ku56QYzQG2Qpump";
    let dev = "ETFtBr7yXhJpQ1nWvJ8cZ2ytV3uHmyGHf4bD9sKrqoGh";
    let created = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock")
        .as_millis()
        - 525 * 86_400_000;
    let body = format!(
        r#"{{"coin":{{"mint":"{mint}","symbol":"HASH","name":"Hassha","mcap":45133,"liquidity":14545.1,"holders":1234,"change":{{"h24":3.4199}},"curvePct":null,"createdAt":{created},"dev":"{dev}","audit":{{"devMints":1,"devMigrations":null,"mintAuthorityOff":true,"freezeAuthorityOff":false,"topHoldersPct":18.456,"devPct":null}}}},"day":{{"priceChange":null,"buys":98796,"sells":98983}},"at":1}}"#
    );
    let site = Site::queue(vec![ok(&body)]);
    let (code, out) = hassha(&["coin", mint, "--url", &site.url]);
    assert_eq!(code, Ok(0));
    assert_eq!(
        out,
        "$HASH  Hassha  2chu7T…2Qpump\n\
         Market cap $45.13K  24h +3.4%  liquidity $14.5K  holders 1,234\n\
         Curve —  age 525d  buys 98,796  sells 98,983\n\
         Creator ETFtB…rqoGh: 1 coin made, — graduated, holds — of this one\n\
         Top 10 hold 18.46%  mint authority off  freeze authority ON\n"
    );
}

#[test]
fn tools_and_calls() {
    let site = Site::queue(vec![
        ok(
            r#"{"jsonrpc":"2.0","id":1,"result":{"tools":[{"name":"board","description":"What is on pump.fun right now. New, stretch or graduated.","inputSchema":{}}]}}"#,
        ),
        ok(
            r#"{"jsonrpc":"2.0","id":2,"result":{"content":[{"type":"text","text":"That coin is not on pump.fun."}],"isError":true}}"#,
        ),
        ok(
            r#"{"jsonrpc":"2.0","id":3,"result":{"content":[{"type":"text","text":"ok"}],"isError":false}}"#,
        ),
        Answer::Reply(
            200,
            r#"{"jsonrpc":"2.0","id":4,"result":{"tools":[]}}"#.into(),
            vec![],
        ),
    ]);
    let (code, out) = hassha(&["tools", "--url", &site.url]);
    assert_eq!(
        (code, out.as_str()),
        (Ok(0), "board            What is on pump.fun right now\n")
    );
    let (code, out) = hassha(&[
        "call",
        "coin_check",
        r#"{"coin":"HASH"}"#,
        "--url",
        &site.url,
    ]);
    assert_eq!(
        (code, out.as_str()),
        (Ok(1), "That coin is not on pump.fun.\n")
    );
    let (code, out) = hassha(&["call", "board", "--url", &site.url]);
    assert_eq!((code, out.as_str()), (Ok(0), "ok\n"));
    let (code, out) = hassha(&["tools", "--json", "--url", &site.url]);
    assert_eq!((code, out.as_str()), (Ok(0), "[]\n"));
    // the arguments go as written, keys in their order
    let sent: Vec<String> = site.asked().into_iter().map(|a| a.body).collect();
    assert!(
        sent[1].ends_with(r#""params":{"name":"coin_check","arguments":{"coin":"HASH"}}}"#),
        "{}",
        sent[1]
    );
    assert!(
        sent[2].ends_with(r#""params":{"name":"board","arguments":{}}}"#),
        "{}",
        sent[2]
    );
    let e = hassha(&["call", "board", "not json", "--url", &site.url])
        .0
        .unwrap_err();
    assert_eq!(e.code, "USAGE");
    assert_eq!(
        hassha(&["call", "--url", &site.url]).0.unwrap_err().code,
        "USAGE"
    );
}
