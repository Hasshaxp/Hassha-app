//! The Hassha API from Rust: the pump.fun board, coin checks, holders and clusters, the trade tape, market cap charts,
//! launch quotes from pump.fun's bonding-curve math, and Hassha's MCP tools. Reads only: nothing here signs, sends or
//! holds a key.
//!
//! ```no_run
//! let api = hassha::Client::new(None)?; // https://hassha.fun, or the site in HASSHA_URL
//! let coin = api.coin("2chu7TJy2if1R234kBUdXgwA5YYN1ku56QYzQG2Qpump")?.coin;
//! println!("${} {} curve {}", coin.symbol, hassha::mc(coin.mcap), hassha::pct(coin.curve_pct, false));
//! # Ok::<(), hassha::Error>(())
//! ```

pub mod cli;
pub mod client;
pub mod curve;
pub mod format;
mod json;
pub mod types;

pub use client::{Client, Error};
pub use curve::*;
pub use format::*;
pub use types::*;
