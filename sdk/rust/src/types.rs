//! The shapes the Hassha API answers with. Dollar figures are USD, SOL figures are whole SOL, token amounts are whole
//! tokens, times are milliseconds since 1970 unless named otherwise. A figure the source could not give is `None`,
//! never 0.
//!
//! Numbers are `f64`, as they are on the site. A field the site leaves out, or sends as null where the TypeScript types
//! promise a value (a fresh coin with no name yet, a trade with no wallet), reads as its empty value instead of failing
//! the whole answer. Fields the site adds later are ignored.

use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{Map, Value};

/// The windows `trending`, `traded` and `organic` take.
pub const WINDOWS: [&str; 4] = ["5m", "1h", "6h", "24h"];
/// The candle intervals `chart` takes.
pub const INTERVALS: [&str; 10] = [
    "1s", "15s", "1m", "5m", "15m", "30m", "1h", "4h", "1d", "1w",
];
/// The wallet tags a trade can carry.
pub const TAGS: [&str; 7] = [
    "sniper", "insider", "bundler", "dev", "creator", "kol", "smart",
];

// A null where a value is promised reads as that value's empty form.
pub(crate) fn or_default<'de, D, T>(d: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de> + Default,
{
    Ok(Option::<T>::deserialize(d)?.unwrap_or_default())
}

/// One coin in the shape every list, search and coin read shares.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Coin {
    #[serde(deserialize_with = "or_default")]
    pub mint: String,
    #[serde(deserialize_with = "or_default")]
    pub symbol: String,
    #[serde(deserialize_with = "or_default")]
    pub name: String,
    /// A path on the Hassha site (`/api/icon?m=...`); [`Client::icon_url`](crate::Client::icon_url) makes it absolute.
    pub icon: Option<String>,
    pub decimals: Option<f64>,
    pub price: Option<f64>,
    pub mcap: Option<f64>,
    pub fdv: Option<f64>,
    pub liquidity: Option<f64>,
    pub holders: Option<f64>,
    pub change: Option<Change>,
    pub volume: Option<Volume>,
    pub traders24: Option<f64>,
    pub buys24: Option<f64>,
    pub sells24: Option<f64>,
    pub launchpad: Option<String>,
    pub created_at: Option<f64>,
    /// Percent of the bonding curve sold; 100 once the coin graduated into a pool.
    pub curve_pct: Option<f64>,
    pub organic_score: Option<f64>,
    /// The wallet that created the coin.
    pub dev: Option<String>,
    /// A pump.fun Mayhem mode coin, minted with a second billion for pump.fun's trading agent.
    #[serde(deserialize_with = "or_default")]
    pub mayhem: bool,
    pub supply: Option<f64>,
    pub links: Option<Links>,
    pub audit: Option<Audit>,
}

/// Price change in percent over 5 minutes, 1, 6 and 24 hours.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Change {
    pub m5: Option<f64>,
    pub h1: Option<f64>,
    pub h6: Option<f64>,
    pub h24: Option<f64>,
}

/// Volume in USD over 1 and 24 hours.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Volume {
    pub h1: Option<f64>,
    pub h24: Option<f64>,
}

/// A coin's own links, as its creator wrote them into its metadata.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Links {
    pub x: Option<String>,
    pub telegram: Option<String>,
    pub website: Option<String>,
}

/// The creator's record and the coin's authorities and concentration.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Audit {
    pub dev_mints: Option<f64>,
    pub dev_migrations: Option<f64>,
    pub mint_authority_off: Option<bool>,
    pub freeze_authority_off: Option<bool>,
    pub top_holders_pct: Option<f64>,
    pub dev_pct: Option<f64>,
}

/// A coin's last 24 hours: the range from hourly candles (USD) and the flow of trades.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Day {
    pub open: Option<f64>,
    pub high: Option<f64>,
    pub low: Option<f64>,
    pub price_change: Option<f64>,
    pub volume: Option<f64>,
    pub buy_volume: Option<f64>,
    pub sell_volume: Option<f64>,
    pub buys: Option<f64>,
    pub sells: Option<f64>,
    pub traders: Option<f64>,
    pub net_buyers: Option<f64>,
    pub holder_change_pct: Option<f64>,
    pub liquidity_change_pct: Option<f64>,
    pub volume_change_pct: Option<f64>,
}

/// One coin with its last 24 hours.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CoinRead {
    #[serde(deserialize_with = "or_default")]
    pub coin: Coin,
    #[serde(deserialize_with = "or_default")]
    pub day: Day,
    #[serde(deserialize_with = "or_default")]
    pub at: f64,
}

/// A list of coins.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CoinList {
    #[serde(deserialize_with = "or_default")]
    pub coins: Vec<Coin>,
    #[serde(deserialize_with = "or_default")]
    pub at: f64,
}

/// A list of coins for one window (5m, 1h, 6h or 24h).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WindowList {
    #[serde(deserialize_with = "or_default")]
    pub window: String,
    #[serde(deserialize_with = "or_default")]
    pub coins: Vec<Coin>,
    #[serde(deserialize_with = "or_default")]
    pub at: f64,
}

/// The board: `recent` (still on the curve) then `graduated`, both together in `coins`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Board {
    #[serde(deserialize_with = "or_default")]
    pub coins: Vec<Coin>,
    #[serde(deserialize_with = "or_default")]
    pub recent: Vec<Coin>,
    #[serde(deserialize_with = "or_default")]
    pub graduated: Vec<Coin>,
    #[serde(deserialize_with = "or_default")]
    pub at: f64,
}

/// Coins launched through Hassha; `indexed` says the launch index was read.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Launched {
    #[serde(deserialize_with = "or_default")]
    pub coins: Vec<Coin>,
    #[serde(deserialize_with = "or_default")]
    pub indexed: bool,
    pub pro_live: Option<bool>,
    #[serde(deserialize_with = "or_default")]
    pub at: f64,
}

/// One candle of a coin's market cap in USD; `time` is in seconds.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Candle {
    #[serde(deserialize_with = "or_default")]
    pub time: f64,
    #[serde(deserialize_with = "or_default")]
    pub open: f64,
    #[serde(deserialize_with = "or_default")]
    pub high: f64,
    #[serde(deserialize_with = "or_default")]
    pub low: f64,
    #[serde(deserialize_with = "or_default")]
    pub close: f64,
    #[serde(deserialize_with = "or_default")]
    pub volume: f64,
}

/// A coin's market cap candles, oldest first.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Chart {
    #[serde(deserialize_with = "or_default")]
    pub mint: String,
    #[serde(deserialize_with = "or_default")]
    pub interval: String,
    /// Always "mcap": the candles are market caps.
    #[serde(deserialize_with = "or_default")]
    pub unit: String,
    #[serde(deserialize_with = "or_default")]
    pub candles: Vec<Candle>,
    #[serde(deserialize_with = "or_default")]
    pub at: f64,
}

/// One holder; `amount` is in whole tokens, `pct` of the whole supply.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Holder {
    #[serde(deserialize_with = "or_default")]
    pub address: String,
    #[serde(deserialize_with = "or_default")]
    pub amount: f64,
    pub pct: Option<f64>,
    pub funder: Option<String>,
    pub funded_at: Option<f64>,
}

/// Two or more holders first funded by the same wallet.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Cluster {
    #[serde(deserialize_with = "or_default")]
    pub funder: String,
    #[serde(deserialize_with = "or_default")]
    pub wallets: Vec<String>,
    #[serde(deserialize_with = "or_default")]
    pub count: f64,
    pub pct: Option<f64>,
}

/// All clusters together.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Clustered {
    #[serde(deserialize_with = "or_default")]
    pub groups: f64,
    #[serde(deserialize_with = "or_default")]
    pub wallets: f64,
    pub pct: Option<f64>,
}

/// Curve and pool accounts left out of the holder list.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Skipped {
    #[serde(deserialize_with = "or_default")]
    pub wallets: f64,
    pub pct: Option<f64>,
}

/// The largest holders outside the curve and pools, and the clusters among them.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Holders {
    #[serde(deserialize_with = "or_default")]
    pub mint: String,
    pub total: Option<f64>,
    pub supply: Option<f64>,
    #[serde(deserialize_with = "or_default")]
    pub holders: Vec<Holder>,
    pub top10_pct: Option<f64>,
    /// How many listed holders have a known first funder. With 0, "no clusters" means unknown.
    #[serde(deserialize_with = "or_default")]
    pub funders_known: f64,
    #[serde(deserialize_with = "or_default")]
    pub clusters: Vec<Cluster>,
    #[serde(deserialize_with = "or_default")]
    pub clustered: Clustered,
    #[serde(deserialize_with = "or_default")]
    pub skipped: Skipped,
    #[serde(deserialize_with = "or_default")]
    pub at: f64,
}

/// One trade; `side` is "buy" or "sell" and `tags` come from [`TAGS`].
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Trade {
    #[serde(deserialize_with = "or_default")]
    pub t: f64,
    #[serde(deserialize_with = "or_default")]
    pub side: String,
    pub usd: Option<f64>,
    pub sol: Option<f64>,
    pub amount: Option<f64>,
    pub price: Option<f64>,
    #[serde(deserialize_with = "or_default")]
    pub wallet: String,
    #[serde(deserialize_with = "or_default")]
    pub tx: String,
    #[serde(deserialize_with = "or_default")]
    pub tags: Vec<String>,
}

/// A coin's newest trades, newest first.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Trades {
    #[serde(deserialize_with = "or_default")]
    pub mint: String,
    #[serde(deserialize_with = "or_default")]
    pub trades: Vec<Trade>,
    #[serde(deserialize_with = "or_default")]
    pub at: f64,
}

/// What a pump.fun launch pays right now.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Terms {
    /// Always "pump.fun".
    #[serde(deserialize_with = "or_default")]
    pub venue: String,
    pub creator_fee_bps: Option<f64>,
    pub protocol_fee_bps: Option<f64>,
    #[serde(deserialize_with = "or_default")]
    pub holder_rewards: bool,
    #[serde(deserialize_with = "or_default")]
    pub create_v2: bool,
    #[serde(deserialize_with = "or_default")]
    pub supply: f64,
    #[serde(deserialize_with = "or_default")]
    pub curve_tokens: f64,
    #[serde(deserialize_with = "or_default")]
    pub virtual_sol: f64,
    #[serde(deserialize_with = "or_default")]
    pub virtual_tokens: f64,
    #[serde(deserialize_with = "or_default")]
    pub graduation_sol: f64,
    #[serde(deserialize_with = "or_default")]
    pub max_dev_sol: f64,
    #[serde(deserialize_with = "or_default")]
    pub at: f64,
}

/// What a creator's first buy of `sol` gets at launch.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Quote {
    #[serde(deserialize_with = "or_default")]
    pub sol: f64,
    #[serde(deserialize_with = "or_default")]
    pub tokens: f64,
    #[serde(deserialize_with = "or_default")]
    pub pct: f64,
}

/// Who already trades under a ticker.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct TickerCheck {
    #[serde(deserialize_with = "or_default")]
    pub symbol: String,
    #[serde(deserialize_with = "or_default")]
    pub major: bool,
    #[serde(deserialize_with = "or_default")]
    pub same_ticker: f64,
    #[serde(deserialize_with = "or_default")]
    pub top: Vec<TickerCoin>,
    #[serde(deserialize_with = "or_default")]
    pub at: f64,
}

/// One of the largest coins already trading under a ticker.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TickerCoin {
    #[serde(deserialize_with = "or_default")]
    pub mint: String,
    #[serde(deserialize_with = "or_default")]
    pub name: String,
    pub icon: Option<String>,
    pub mcap: Option<f64>,
}

/// One plan: questions a day, MCP calls an hour, and whether its launches lead the shelf.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Plan {
    #[serde(deserialize_with = "or_default")]
    pub name: String,
    #[serde(deserialize_with = "or_default")]
    pub asks: f64,
    #[serde(deserialize_with = "or_default")]
    pub mcp: f64,
    #[serde(deserialize_with = "or_default")]
    pub shelf: bool,
}

/// The Open and Pro plans.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Plans {
    #[serde(deserialize_with = "or_default")]
    pub open: Plan,
    #[serde(deserialize_with = "or_default")]
    pub pro: Plan,
}

/// The token and the plans.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct License {
    /// $HASH's contract once it is live, else `None`.
    pub contract: Option<String>,
    #[serde(deserialize_with = "or_default")]
    pub live: bool,
    #[serde(deserialize_with = "or_default")]
    pub ticker: String,
    #[serde(deserialize_with = "or_default")]
    pub pro_min: f64,
    #[serde(deserialize_with = "or_default")]
    pub plans: Plans,
    #[serde(deserialize_with = "or_default")]
    pub at: f64,
}

/// One of the tools Hassha's MCP server offers.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Tool {
    #[serde(deserialize_with = "or_default")]
    pub name: String,
    pub title: Option<String>,
    #[serde(deserialize_with = "or_default")]
    pub description: String,
    #[serde(deserialize_with = "or_default")]
    pub input_schema: Map<String, Value>,
}

/// What one MCP tool answered.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ToolResult {
    #[serde(deserialize_with = "or_default")]
    pub content: Vec<Content>,
    pub structured_content: Option<Value>,
    pub is_error: Option<bool>,
}

/// One part of a tool's answer; `kind` is the MCP content type, usually "text".
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Content {
    #[serde(rename = "type", deserialize_with = "or_default")]
    pub kind: String,
    pub text: Option<String>,
}
