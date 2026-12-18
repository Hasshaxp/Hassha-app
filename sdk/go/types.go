package hassha

import "encoding/json"

// The shapes the Hassha API answers with. Dollar figures are USD, SOL figures are whole SOL, token amounts are whole
// tokens, times are milliseconds since 1970 unless named otherwise. A figure the source could not give is nil, never 0.
// Field order follows the order the site writes, so a struct encodes back to the same JSON.

// Window is the span a ranked list covers.
type Window string

// The windows the lists take.
const (
	Window5m  Window = "5m"
	Window1h  Window = "1h"
	Window6h  Window = "6h"
	Window24h Window = "24h"
)

// Interval is the length of one chart candle.
type Interval string

// The candle lengths the chart takes.
const (
	Interval1s  Interval = "1s"
	Interval15s Interval = "15s"
	Interval1m  Interval = "1m"
	Interval5m  Interval = "5m"
	Interval15m Interval = "15m"
	Interval30m Interval = "30m"
	Interval1h  Interval = "1h"
	Interval4h  Interval = "4h"
	Interval1d  Interval = "1d"
	Interval1w  Interval = "1w"
)

// Coin is one coin as every list, search and coin read shows it.
type Coin struct {
	Mint   string `json:"mint"`
	Symbol string `json:"symbol"`
	Name   string `json:"name"`
	// Icon is a path on the Hassha site (/api/icon?m=...); Client.IconURL makes it absolute.
	Icon      *string  `json:"icon"`
	Decimals  *int64   `json:"decimals"`
	Price     *float64 `json:"price"`
	Mcap      *float64 `json:"mcap"`
	FDV       *float64 `json:"fdv"`
	Liquidity *float64 `json:"liquidity"`
	Holders   *int64   `json:"holders"`
	Change    *Change  `json:"change"`
	Volume    *Volume  `json:"volume"`
	Traders24 *int64   `json:"traders24"`
	Buys24    *int64   `json:"buys24"`
	Sells24   *int64   `json:"sells24"`
	Launchpad *string  `json:"launchpad"`
	CreatedAt *int64   `json:"createdAt"`
	// CurvePct is the percent of the bonding curve sold; 100 once the coin graduated into a pool.
	CurvePct     *float64 `json:"curvePct"`
	OrganicScore *float64 `json:"organicScore"`
	// Dev is the wallet that created the coin.
	Dev *string `json:"dev"`
	// Mayhem marks a pump.fun Mayhem mode coin, minted with a second billion for pump.fun's trading agent.
	Mayhem bool     `json:"mayhem"`
	Supply *float64 `json:"supply"`
	Links  *Links   `json:"links"`
	Audit  *Audit   `json:"audit"`
}

// Change is a coin's price change in percent over each window.
type Change struct {
	M5  *float64 `json:"m5"`
	H1  *float64 `json:"h1"`
	H6  *float64 `json:"h6"`
	H24 *float64 `json:"h24"`
}

// Volume is a coin's traded volume in USD.
type Volume struct {
	H1  *float64 `json:"h1"`
	H24 *float64 `json:"h24"`
}

// Links are the coin's own links, as its creator wrote them.
type Links struct {
	X        *string `json:"x"`
	Telegram *string `json:"telegram"`
	Website  *string `json:"website"`
}

// Audit is the creator's record and the coin's authorities.
type Audit struct {
	DevMints           *int64   `json:"devMints"`
	DevMigrations      *int64   `json:"devMigrations"`
	MintAuthorityOff   *bool    `json:"mintAuthorityOff"`
	FreezeAuthorityOff *bool    `json:"freezeAuthorityOff"`
	TopHoldersPct      *float64 `json:"topHoldersPct"`
	DevPct             *float64 `json:"devPct"`
}

// Day is a coin's last 24 hours.
type Day struct {
	Open               *float64 `json:"open"`
	High               *float64 `json:"high"`
	Low                *float64 `json:"low"`
	PriceChange        *float64 `json:"priceChange"`
	Volume             *float64 `json:"volume"`
	BuyVolume          *float64 `json:"buyVolume"`
	SellVolume         *float64 `json:"sellVolume"`
	Buys               *int64   `json:"buys"`
	Sells              *int64   `json:"sells"`
	Traders            *int64   `json:"traders"`
	NetBuyers          *int64   `json:"netBuyers"`
	HolderChangePct    *float64 `json:"holderChangePct"`
	LiquidityChangePct *float64 `json:"liquidityChangePct"`
	VolumeChangePct    *float64 `json:"volumeChangePct"`
}

// CoinRead is one coin with its last 24 hours.
type CoinRead struct {
	Coin Coin  `json:"coin"`
	Day  Day   `json:"day"`
	At   int64 `json:"at"`
}

// CoinList is a list of coins.
type CoinList struct {
	Coins []Coin `json:"coins"`
	At    int64  `json:"at"`
}

// WindowList is a ranked list over a window.
type WindowList struct {
	Window Window `json:"window"`
	Coins  []Coin `json:"coins"`
	At     int64  `json:"at"`
}

// Board is pump.fun's newest coins still on their curve (Recent) and its newest graduates; Coins is both.
type Board struct {
	Coins     []Coin `json:"coins"`
	Recent    []Coin `json:"recent"`
	Graduated []Coin `json:"graduated"`
	At        int64  `json:"at"`
}

// Launched is the coins launched through Hassha, newest first.
type Launched struct {
	Coins   []Coin `json:"coins"`
	Indexed bool   `json:"indexed"`
	ProLive *bool  `json:"proLive,omitempty"`
	At      int64  `json:"at"`
}

// Candle is one candle of a coin's market cap in USD; Time is in seconds.
type Candle struct {
	Time   int64   `json:"time"`
	Open   float64 `json:"open"`
	High   float64 `json:"high"`
	Low    float64 `json:"low"`
	Close  float64 `json:"close"`
	Volume float64 `json:"volume"`
}

// Chart is a coin's market cap candles, oldest first. Unit is always "mcap".
type Chart struct {
	Mint     string   `json:"mint"`
	Interval Interval `json:"interval"`
	Unit     string   `json:"unit"`
	Candles  []Candle `json:"candles"`
	At       int64    `json:"at"`
}

// Holder is one wallet holding the coin, with the wallet that first funded it.
type Holder struct {
	Address  string   `json:"address"`
	Amount   float64  `json:"amount"`
	Pct      *float64 `json:"pct"`
	Funder   *string  `json:"funder"`
	FundedAt *int64   `json:"fundedAt"`
}

// Cluster is two or more holders first funded by the same wallet.
type Cluster struct {
	Funder  string   `json:"funder"`
	Wallets []string `json:"wallets"`
	Count   int64    `json:"count"`
	Pct     *float64 `json:"pct"`
}

// Holders is a coin's largest holders outside the curve and pools, and its funder clusters.
type Holders struct {
	Mint     string   `json:"mint"`
	Total    *int64   `json:"total"`
	Supply   *float64 `json:"supply"`
	Holders  []Holder `json:"holders"`
	Top10Pct *float64 `json:"top10Pct"`
	// FundersKnown counts the listed holders with a known first funder. With 0, "no clusters" means unknown.
	FundersKnown int64     `json:"fundersKnown"`
	Clusters     []Cluster `json:"clusters"`
	Clustered    Clustered `json:"clustered"`
	Skipped      Skipped   `json:"skipped"`
	At           int64     `json:"at"`
}

// Clustered sums up every cluster.
type Clustered struct {
	Groups  int64    `json:"groups"`
	Wallets int64    `json:"wallets"`
	Pct     *float64 `json:"pct"`
}

// Skipped is the curve and pool accounts left out of the holders.
type Skipped struct {
	Wallets int64    `json:"wallets"`
	Pct     *float64 `json:"pct"`
}

// Tag is a wallet label on a trade.
type Tag string

// The wallet tags a trade can carry.
const (
	TagSniper  Tag = "sniper"
	TagInsider Tag = "insider"
	TagBundler Tag = "bundler"
	TagDev     Tag = "dev"
	TagCreator Tag = "creator"
	TagKOL     Tag = "kol"
	TagSmart   Tag = "smart"
)

// Trade is one trade on a coin. T is when it happened; Side is "buy" or "sell".
type Trade struct {
	T      int64    `json:"t"`
	Side   string   `json:"side"`
	USD    *float64 `json:"usd"`
	Sol    *float64 `json:"sol"`
	Amount *float64 `json:"amount"`
	Price  *float64 `json:"price"`
	Wallet string   `json:"wallet"`
	Tx     string   `json:"tx"`
	Tags   []Tag    `json:"tags"`
}

// Trades is a coin's newest trades, newest first.
type Trades struct {
	Mint   string  `json:"mint"`
	Trades []Trade `json:"trades"`
	At     int64   `json:"at"`
}

// Terms is what a pump.fun launch pays right now. Venue is always "pump.fun".
type Terms struct {
	Venue          string   `json:"venue"`
	CreatorFeeBps  *float64 `json:"creatorFeeBps"`
	ProtocolFeeBps *float64 `json:"protocolFeeBps"`
	HolderRewards  bool     `json:"holderRewards"`
	CreateV2       bool     `json:"createV2"`
	Supply         float64  `json:"supply"`
	CurveTokens    float64  `json:"curveTokens"`
	VirtualSol     float64  `json:"virtualSol"`
	VirtualTokens  float64  `json:"virtualTokens"`
	GraduationSol  float64  `json:"graduationSol"`
	MaxDevSol      float64  `json:"maxDevSol"`
	At             int64    `json:"at"`
}

// Quote is what a creator's first buy of Sol gets at launch; Pct is its share of the supply.
type Quote struct {
	Sol    float64 `json:"sol"`
	Tokens float64 `json:"tokens"`
	Pct    float64 `json:"pct"`
}

// TickerCheck is which coins already trade under a ticker, and whether it copies a major's.
type TickerCheck struct {
	Symbol     string       `json:"symbol"`
	Major      bool         `json:"major"`
	SameTicker int64        `json:"sameTicker"`
	Top        []TickerCoin `json:"top"`
	At         int64        `json:"at"`
}

// TickerCoin is one coin already trading under the ticker.
type TickerCoin struct {
	Mint string   `json:"mint"`
	Name string   `json:"name"`
	Icon *string  `json:"icon"`
	Mcap *float64 `json:"mcap"`
}

// Plan is what one plan allows: questions to Hassha a day, MCP calls an hour, and the lead on the Launched shelf.
type Plan struct {
	Name  string `json:"name"`
	Asks  int64  `json:"asks"`
	MCP   int64  `json:"mcp"`
	Shelf bool   `json:"shelf"`
}

// Plans are the Open and Pro plans.
type Plans struct {
	Open Plan `json:"open"`
	Pro  Plan `json:"pro"`
}

// License is $HASH's contract once it is live (nil before), and the plans.
type License struct {
	Contract *string `json:"contract"`
	Live     bool    `json:"live"`
	Ticker   string  `json:"ticker"`
	ProMin   float64 `json:"proMin"`
	Plans    Plans   `json:"plans"`
	At       int64   `json:"at"`
}

// Tool is one tool Hassha's MCP server offers. InputSchema is its JSON Schema as the server wrote it.
type Tool struct {
	Name        string          `json:"name"`
	Title       string          `json:"title,omitempty"`
	Description string          `json:"description"`
	InputSchema json.RawMessage `json:"inputSchema"`
}

// ToolResult is what one MCP tool answered.
type ToolResult struct {
	Content           []Content       `json:"content"`
	StructuredContent json.RawMessage `json:"structuredContent,omitempty"`
	IsError           bool            `json:"isError,omitempty"`
}

// Content is one part of a tool's answer; text parts carry Text.
type Content struct {
	Type string `json:"type"`
	Text string `json:"text,omitempty"`
}
