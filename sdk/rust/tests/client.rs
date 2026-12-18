// The client against a fake site: the URLs it asks for, its errors, its retries and the MCP calls.
mod common;

use std::net::TcpListener;
use std::time::{Duration, Instant};

use common::{ok, status, Answer, Site};
use hassha::Client;
use serde_json::{json, Value};

const MINT: &str = "2chu7TJy2if1R234kBUdXgwA5YYN1ku56QYzQG2Qpump";

fn client(site: &Site) -> Client {
    Client::new(Some(&format!("{}/", site.url))).expect("client")
}

#[test]
fn the_site_is_hassha_fun_unless_told_otherwise() {
    // the only test in this file that reads HASSHA_URL, so it can change it safely
    let saved = std::env::var_os("HASSHA_URL");
    std::env::remove_var("HASSHA_URL");
    assert_eq!(
        Client::new(None).expect("default").base_url(),
        "https://hassha.fun"
    );
    std::env::set_var("HASSHA_URL", " https://hassha.example/ ");
    assert_eq!(
        Client::new(None).expect("from env").base_url(),
        "https://hassha.example"
    );
    std::env::set_var("HASSHA_URL", "hassha.example");
    assert_eq!(Client::new(None).unwrap_err().code, "NO_BASE_URL");
    match saved {
        Some(v) => std::env::set_var("HASSHA_URL", v),
        None => std::env::remove_var("HASSHA_URL"),
    }
    for bad in ["", "   ", "ftp://hassha.example", "HTTPS://hassha.example"] {
        let e = Client::new(Some(bad)).unwrap_err();
        assert_eq!((e.status, e.code.as_str()), (0, "NO_BASE_URL"), "{bad:?}");
    }
}

#[test]
fn reads_go_to_the_right_op_with_the_right_query() {
    let site = Site::queue(vec![
        ok(r#"{"coins":[],"recent":[],"graduated":[],"at":1}"#),
        ok(r#"{"coin":{},"day":{},"at":1}"#),
        ok(&format!(
            r#"{{"mint":"{MINT}","interval":"1h","unit":"mcap","candles":[],"at":1}}"#
        )),
        ok(r#"{"sol":1,"tokens":34199203.154141,"pct":3.42}"#),
        ok(r#"{"sol":0.1,"tokens":3520918.746848,"pct":0.35}"#),
        ok(r#"{"coins":[]}"#),
        ok(r#"{"window":"24h","coins":[],"at":1}"#),
        ok(r#"{"symbol":"HASH","major":false,"sameTicker":4,"top":[],"at":1}"#),
        ok(r#"{"contract":null,"live":false,"ticker":"HASH","proMin":250000,"plans":{},"at":1}"#),
    ]);
    let api = client(&site);
    api.board().expect("board");
    api.coin(MINT).expect("coin");
    api.chart(MINT, "1h", 24).expect("chart");
    assert_eq!(api.quote(1.0).expect("quote").tokens, 34199203.154141);
    api.quote(0.1).expect("quote");
    api.search("pepe the frog, $X").expect("search");
    assert_eq!(api.trending("24h").expect("trending").window, "24h");
    assert_eq!(api.ticker_check("HASH").expect("ticker").same_ticker, 4.0);
    let license = api.license().expect("license");
    assert_eq!((license.contract, license.pro_min), (None, 250000.0));
    assert_eq!(
        site.targets(),
        [
            "/api/market?op=gems".to_string(),
            format!("/api/market?op=coin&m={MINT}"),
            format!("/api/market?op=chart&m={MINT}&i=1h&n=24"),
            "/api/launch?action=quote&sol=1".to_string(),
            "/api/launch?action=quote&sol=0.1".to_string(),
            "/api/market?op=search&q=pepe+the+frog%2C+%24X".to_string(),
            "/api/market?op=trending&w=24h".to_string(),
            "/api/launch?action=check&symbol=HASH".to_string(),
            "/api/license?action=check".to_string(),
        ]
    );
    for asked in site.asked() {
        assert_eq!(asked.method, "GET");
        assert_eq!(asked.header("accept"), Some("application/json"));
    }
}

#[test]
fn the_rest_of_the_reads() {
    let site = Site::queue(vec![
        ok(r#"{"coins":[],"at":1}"#),
        ok(r#"{"window":"1h","coins":[],"at":1}"#),
        ok(r#"{"window":"5m","coins":[],"at":1}"#),
        ok(
            r#"{"mint":"m","total":null,"supply":null,"holders":[],"top10Pct":null,"fundersKnown":0,"clusters":[],"clustered":{"groups":0,"wallets":0,"pct":null},"skipped":{"wallets":0,"pct":null},"at":1}"#,
        ),
        ok(
            r#"{"mint":"m","trades":[{"t":null,"side":"buy","usd":1.5,"sol":0.01,"amount":5,"price":0.3,"wallet":null,"tx":null,"tags":["sniper"]}],"at":1}"#,
        ),
        ok(
            r#"{"coins":[{"mint":"m","symbol":"HASH","name":null,"icon":"/api/icon?m=m","creator":"c","launchedAt":1,"pro":false}],"indexed":true,"proLive":false,"at":1}"#,
        ),
        ok(
            r#"{"venue":"pump.fun","creatorFeeBps":30,"protocolFeeBps":95,"holderRewards":false,"createV2":true,"supply":1000000000,"curveTokens":793100000,"virtualSol":30,"virtualTokens":1073000000,"graduationSol":85.005,"maxDevSol":85,"site":null,"at":1}"#,
        ),
    ]);
    let api = client(&site);
    api.filling().expect("filling");
    api.traded("1h").expect("traded");
    api.organic("5m").expect("organic");
    let h = api.holders(MINT).expect("holders");
    assert_eq!((h.total, h.funders_known), (None, 0.0));
    // a trade with no time or wallet still reads, as empty values
    let t = api.trades(MINT).expect("trades");
    assert_eq!((t.trades[0].t, t.trades[0].wallet.as_str()), (0.0, ""));
    // a coin on the shelf that the market source does not know yet carries only a few fields
    let shelf = api.launched().expect("launched");
    assert_eq!(
        (
            shelf.coins[0].symbol.as_str(),
            shelf.coins[0].name.as_str(),
            shelf.coins[0].mcap
        ),
        ("HASH", "", None)
    );
    assert_eq!(shelf.pro_live, Some(false));
    let terms = api.terms().expect("terms");
    assert_eq!(
        (terms.protocol_fee_bps, terms.create_v2, terms.max_dev_sol),
        (Some(95.0), true, 85.0)
    );
    assert_eq!(
        site.targets(),
        [
            "/api/market?op=stretch".to_string(),
            "/api/market?op=traded&w=1h".to_string(),
            "/api/market?op=organic&w=5m".to_string(),
            format!("/api/market?op=holders&m={MINT}"),
            format!("/api/market?op=trades&m={MINT}"),
            "/api/market?op=launched".to_string(),
            "/api/launch?action=terms".to_string(),
        ]
    );
}

#[test]
fn a_bad_address_never_leaves_the_machine() {
    let site = Site::queue(vec![]);
    let api = client(&site);
    assert_eq!(api.coin("not-a-mint").unwrap_err().code, "INVALID_MINT");
    assert_eq!(api.holders("").unwrap_err().code, "INVALID_MINT");
    assert_eq!(
        api.trades(&MINT.replace('Q', "0")).unwrap_err().code,
        "INVALID_MINT"
    );
    assert_eq!(api.chart(MINT, "5m", 0).unwrap_err().code, "INVALID_COUNT");
    assert_eq!(
        api.chart(MINT, "5m", 501).unwrap_err().code,
        "INVALID_COUNT"
    );
    // the count is checked before the address, as the TypeScript client does
    assert_eq!(
        api.chart("nope", "5m", 0).unwrap_err().code,
        "INVALID_COUNT"
    );
    let e = api.chart("nope", "5m", 500).unwrap_err();
    assert_eq!((e.status, e.code.as_str()), (0, "INVALID_MINT"));
    assert_eq!(
        e.message,
        "That is not a Solana token address (base58, 32 to 44 characters)."
    );
    assert!(site.asked().is_empty());
}

#[test]
fn a_refusal_carries_the_apis_message_and_code() {
    let site = Site::queue(vec![
        status(
            404,
            r#"{"error":"No coin was found at that address.","code":"NOT_FOUND"}"#,
        ),
        status(400, "<html>Bad Request</html>"),
        ok("<html>a login page</html>"),
        ok(""),
        ok(r#"{"coins":"not a list"}"#),
    ]);
    let api = client(&site);
    let e = api.coin(MINT).unwrap_err();
    assert_eq!((e.status, e.code.as_str()), (404, "NOT_FOUND"));
    assert!(e.message.contains("No coin"), "{e}");
    assert_eq!(e.to_string(), e.message);
    let e = api.terms().unwrap_err();
    assert_eq!(
        (e.status, e.code.as_str(), e.message.as_str()),
        (400, "HTTP_400", "The API answered 400.")
    );
    let e = api.terms().unwrap_err();
    assert_eq!((e.status, e.code.as_str()), (200, "NOT_JSON"));
    assert_eq!(
        e.message,
        "The API answered with something that is not JSON."
    );
    assert_eq!(api.terms().unwrap_err().code, "NOT_JSON");
    assert_eq!(api.filling().unwrap_err().code, "NOT_JSON");
}

#[test]
fn rate_limits_and_5xx_are_asked_again_honouring_retry_after() {
    let site = Site::queue(vec![
        Answer::Reply(
            429,
            r#"{"error":"Slow down","code":"RATE_LIMITED"}"#.into(),
            vec![("retry-after", "0")],
        ),
        status(502, "bad gateway"),
        ok(r#"{"coins":[],"at":2}"#),
    ]);
    let api = client(&site).with_retries(2);
    let started = Instant::now();
    assert_eq!(api.filling().expect("filling").at, 2.0);
    assert_eq!(site.asked().len(), 3);
    // Retry-After 0 is no wait; the 502 named none, so the second wait is 500 ms times 2
    assert!(
        started.elapsed() >= Duration::from_millis(1000),
        "{:?}",
        started.elapsed()
    );
}

#[test]
fn it_stops_asking_after_the_retries() {
    let site = Site::queue(vec![
        Answer::Reply(
            503,
            r#"{"error":"down","code":"UPSTREAM"}"#.into(),
            vec![("retry-after", "0")],
        ),
        Answer::Reply(
            503,
            r#"{"error":"still down","code":"UPSTREAM"}"#.into(),
            vec![("retry-after", "0")],
        ),
    ]);
    let api = client(&site).with_retries(1);
    let e = api.terms().unwrap_err();
    assert_eq!(
        (e.status, e.code.as_str(), e.message.as_str()),
        (503, "UPSTREAM", "still down")
    );
    assert_eq!(site.asked().len(), 2);
}

#[test]
fn network_errors_are_asked_again_then_reported() {
    let site = Site::queue(vec![Answer::Drop, ok(r#"{"coins":[],"at":3}"#)]);
    assert_eq!(
        client(&site).with_retries(1).filling().expect("filling").at,
        3.0
    );
    assert_eq!(site.asked().len(), 2);

    // a port nobody listens on
    let closed = TcpListener::bind("127.0.0.1:0")
        .expect("bind")
        .local_addr()
        .expect("address");
    let api = Client::new(Some(&format!("http://{closed}")))
        .expect("client")
        .with_retries(0);
    let e = api.terms().unwrap_err();
    assert_eq!((e.status, e.code.as_str()), (0, "NETWORK"));
    assert!(
        e.message
            .starts_with(&format!("Could not reach http://{closed}: ")),
        "{e}"
    );
}

#[test]
fn a_slow_site_times_out() {
    let site = Site::queue(vec![Answer::Hang]);
    let api = client(&site)
        .with_timeout(Duration::from_millis(300))
        .with_retries(0);
    let e = api.board().unwrap_err();
    assert_eq!((e.status, e.code.as_str()), (0, "TIMEOUT"));
    assert_eq!(
        e.message,
        format!("No answer from {} within 300 ms.", site.url)
    );
}

#[test]
fn mcp_tools_are_json_rpc_posts_to_api_mcp() {
    let site = Site::queue(vec![
        ok(
            r#"{"jsonrpc":"2.0","id":1,"result":{"tools":[{"name":"board","description":"pump.fun right now","inputSchema":{}}]}}"#,
        ),
        ok(r#"{"jsonrpc":"2.0","id":2,"result":{"content":[{"type":"text","text":"ok"}]}}"#),
        ok(r#"{"jsonrpc":"2.0","id":3,"error":{"code":-32602,"message":"Unknown tool"}}"#),
    ]);
    let api = client(&site);
    assert_eq!(api.tools().expect("tools")[0].name, "board");
    let r = api.call("dev_buy", json!({ "sol": 1 })).expect("call");
    assert_eq!(r.content[0].text.as_deref(), Some("ok"));
    assert_eq!(r.content[0].kind, "text");
    let e = api.call("nope", json!({})).unwrap_err();
    assert_eq!(
        (e.status, e.code.as_str(), e.message.as_str()),
        (200, "RPC_-32602", "Unknown tool")
    );

    let asked = site.asked();
    assert!(asked
        .iter()
        .all(|a| a.method == "POST" && a.target == "/api/mcp"));
    assert_eq!(asked[1].header("content-type"), Some("application/json"));
    assert_eq!(asked[1].header("accept"), Some("application/json"));
    let sent: Value = serde_json::from_str(&asked[1].body).expect("json body");
    assert_eq!(
        sent,
        json!({"jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": {"name": "dev_buy", "arguments": {"sol": 1}}})
    );
    let listed: Value = serde_json::from_str(&asked[0].body).expect("json body");
    assert_eq!(
        listed,
        json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list", "params": {}})
    );
}

#[test]
fn icons_become_absolute() {
    let api = Client::new(Some("https://hassha.example")).expect("client");
    assert_eq!(
        api.icon_url(Some(&format!("/api/icon?m={MINT}")))
            .as_deref(),
        Some(format!("https://hassha.example/api/icon?m={MINT}").as_str())
    );
    assert_eq!(api.icon_url(None), None);
    assert_eq!(api.icon_url(Some("")), None);
    // resolved as new URL(icon, base + "/") resolves it
    let nested = Client::new(Some("https://hassha.example/app/")).expect("client");
    assert_eq!(
        nested.icon_url(Some("/api/icon?m=x")).as_deref(),
        Some("https://hassha.example/api/icon?m=x")
    );
    assert_eq!(
        nested.icon_url(Some("icon.png")).as_deref(),
        Some("https://hassha.example/app/icon.png")
    );
    assert_eq!(
        nested
            .icon_url(Some("https://cdn.example/a.png"))
            .as_deref(),
        Some("https://cdn.example/a.png")
    );
}
