// The shapes the Hassha API answers with. Dollar figures are USD, SOL figures are whole SOL, token amounts are whole
// tokens, times are milliseconds since 1970 unless named otherwise. A figure the source could not give is null, never 0.

export type Window = "5m" | "1h" | "6h" | "24h";
export type Interval = "1s" | "15s" | "1m" | "5m" | "15m" | "30m" | "1h" | "4h" | "1d" | "1w";

export interface Coin {
  mint: string;
  symbol: string;
  name: string;
  /** A path on the Hassha site (`/api/icon?m=...`); `Hassha.iconUrl()` makes it absolute. */
  icon: string | null;
  decimals: number | null;
  price: number | null;
  mcap: number | null;
  fdv: number | null;
  liquidity: number | null;
  holders: number | null;
  change: { m5: number | null; h1: number | null; h6: number | null; h24: number | null } | null;
  volume: { h1: number | null; h24: number | null } | null;
  traders24: number | null;
  buys24: number | null;
  sells24: number | null;
  launchpad: string | null;
  createdAt: number | null;
  /** Percent of the bonding curve sold; 100 once the coin graduated into a pool. */
  curvePct: number | null;
  organicScore: number | null;
  /** The wallet that created the coin. */
  dev: string | null;
  /** A pump.fun Mayhem mode coin, minted with a second billion for pump.fun's trading agent. */
  mayhem: boolean;
  supply: number | null;
  links: { x: string | null; telegram: string | null; website: string | null } | null;
  audit: {
    devMints: number | null;
    devMigrations: number | null;
    mintAuthorityOff: boolean | null;
    freezeAuthorityOff: boolean | null;
    topHoldersPct: number | null;
    devPct: number | null;
  } | null;
}

export interface Day {
  open: number | null;
  high: number | null;
  low: number | null;
  priceChange: number | null;
  volume: number | null;
  buyVolume: number | null;
  sellVolume: number | null;
  buys: number | null;
  sells: number | null;
  traders: number | null;
  netBuyers: number | null;
  holderChangePct: number | null;
  liquidityChangePct: number | null;
  volumeChangePct: number | null;
}

export interface CoinRead { coin: Coin; day: Day; at: number }
export interface CoinList { coins: Coin[]; at: number }
export interface WindowList extends CoinList { window: Window }
export interface Board extends CoinList { recent: Coin[]; graduated: Coin[] }
export interface Launched extends CoinList { indexed: boolean; proLive?: boolean }

/** One candle of a coin's market cap in USD; `time` is in seconds. */
export interface Candle { time: number; open: number; high: number; low: number; close: number; volume: number }
export interface Chart { mint: string; interval: Interval; unit: "mcap"; candles: Candle[]; at: number }

export interface Holder { address: string; amount: number; pct: number | null; funder: string | null; fundedAt: number | null }
export interface Cluster { funder: string; wallets: string[]; count: number; pct: number | null }
export interface Holders {
  mint: string;
  total: number | null;
  supply: number | null;
  holders: Holder[];
  top10Pct: number | null;
  /** How many listed holders have a known first funder. With 0, "no clusters" means unknown. */
  fundersKnown: number;
  clusters: Cluster[];
  clustered: { groups: number; wallets: number; pct: number | null };
  skipped: { wallets: number; pct: number | null };
  at: number;
}

export type Tag = "sniper" | "insider" | "bundler" | "dev" | "creator" | "kol" | "smart";
export interface Trade { t: number; side: "buy" | "sell"; usd: number | null; sol: number | null; amount: number | null; price: number | null; wallet: string; tx: string; tags: Tag[] }
export interface Trades { mint: string; trades: Trade[]; at: number }

export interface Terms {
  venue: "pump.fun";
  creatorFeeBps: number | null;
  protocolFeeBps: number | null;
  holderRewards: boolean;
  createV2: boolean;
  supply: number;
  curveTokens: number;
  virtualSol: number;
  virtualTokens: number;
  graduationSol: number;
  maxDevSol: number;
  at: number;
}
export interface Quote { sol: number; tokens: number; pct: number }
export interface TickerCheck { symbol: string; major: boolean; sameTicker: number; top: { mint: string; name: string; icon: string | null; mcap: number | null }[]; at: number }

export interface Plan { name: string; asks: number; mcp: number; shelf: boolean }
export interface License {
  /** $HASH's contract once it is live, else null. */
  contract: string | null;
  live: boolean;
  ticker: string;
  proMin: number;
  plans: { open: Plan; pro: Plan };
  at: number;
}

export interface Tool { name: string; title?: string; description: string; inputSchema: Record<string, unknown> }
export interface ToolResult { content: { type: string; text?: string }[]; structuredContent?: unknown; isError?: boolean }
