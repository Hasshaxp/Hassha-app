// The Hassha API from TypeScript: every public read the site itself runs on (the board, a coin, its chart, holders and
// trade tape, launch terms and quotes, the ticker check, the launched shelf, the plans) and the site's MCP tools. Reads
// only: nothing here signs, sends or holds a key. Launches and swaps are signed by the visitor's own wallet on the site.
import type { Board, Chart, CoinList, CoinRead, Holders, Interval, Launched, License, Quote, Terms, TickerCheck, Tool, ToolResult, Trades, Window, WindowList } from "./types.js";

export interface Options {
  /** The Hassha site's address. Falls back to the HASSHA_URL environment variable, then to https://hassha.fun. */
  baseUrl?: string;
  /** A fetch to use instead of the global one (tests, proxies). */
  fetch?: typeof fetch;
  /** Give up on one request after this long. Default 20 seconds. */
  timeoutMs?: number;
  /** Ask again this many times after a 429 or a 5xx. Default 2. */
  retries?: number;
}

/** An answer the API refused, with its HTTP status and its code (INVALID_MINT, RATE_LIMITED, NOT_FOUND, ...). */
export class HasshaError extends Error {
  constructor(message: string, readonly status: number, readonly code: string) {
    super(message);
    this.name = "HasshaError";
  }
}

/** The Hassha site the SDK talks to unless told otherwise. */
export const DEFAULT_BASE_URL = "https://hassha.fun";

const MINT = /^[1-9A-HJ-NP-Za-km-z]{32,44}$/;
const sleep = (ms: number) => new Promise((ok) => setTimeout(ok, ms));

export class Hassha {
  readonly baseUrl: string;
  private readonly fetcher: typeof fetch;
  private readonly timeoutMs: number;
  private readonly retries: number;
  private rpcId = 0;

  constructor(options: Options = {}) {
    const env = (globalThis as { process?: { env?: Record<string, string | undefined> } }).process?.env;
    const base = (options.baseUrl ?? (env?.HASSHA_URL || DEFAULT_BASE_URL)).trim();
    if (!/^https?:\/\//.test(base)) throw new HasshaError("Set baseUrl (or the HASSHA_URL environment variable) to the Hassha site's address.", 0, "NO_BASE_URL");
    this.baseUrl = base.replace(/\/+$/, "");
    this.fetcher = options.fetch ?? fetch;
    this.timeoutMs = options.timeoutMs ?? 20_000;
    this.retries = options.retries ?? 2;
  }

  /** The newest pump.fun coins still on their curve (`recent`) and the newest graduates (`graduated`). */
  board(): Promise<Board> { return this.get("/api/market", { op: "gems" }); }
  /** pump.fun coins furthest along their curve on the board, most sold first. */
  filling(): Promise<CoinList> { return this.get("/api/market", { op: "stretch" }); }
  /** The 50 coins trending on Solana in a window. */
  trending(window: Window = "1h"): Promise<WindowList> { return this.get("/api/market", { op: "trending", w: window }); }
  /** The 50 most traded coins in a window. */
  traded(window: Window = "1h"): Promise<WindowList> { return this.get("/api/market", { op: "traded", w: window }); }
  /** The 50 coins with the most organic trading in a window. */
  organic(window: Window = "1h"): Promise<WindowList> { return this.get("/api/market", { op: "organic", w: window }); }
  /** Coins by name or ticker, or by one or more addresses separated by commas. */
  search(query: string): Promise<CoinList> { return this.get("/api/market", { op: "search", q: query }); }
  /** One coin with its creator's record and its last 24 hours. */
  coin(mint: string): Promise<CoinRead> { return this.get("/api/market", { op: "coin", m: mintOf(mint) }); }
  /** A coin's market cap candles in USD, oldest first. */
  chart(mint: string, interval: Interval = "5m", count = 150): Promise<Chart> {
    if (!Number.isInteger(count) || count < 1 || count > 500) throw new HasshaError("The candle count is a whole number from 1 to 500.", 0, "INVALID_COUNT");
    return this.get("/api/market", { op: "chart", m: mintOf(mint), i: interval, n: String(count) });
  }
  /** The largest holders outside the curve and pools, and wallets first funded by the same wallet (clusters). */
  holders(mint: string): Promise<Holders> { return this.get("/api/market", { op: "holders", m: mintOf(mint) }); }
  /** The newest trades on a coin, each with its wallet's tags (sniper, insider, bundler, ...). */
  trades(mint: string): Promise<Trades> { return this.get("/api/market", { op: "trades", m: mintOf(mint) }); }
  /** Coins launched through Hassha, newest first. */
  launched(): Promise<Launched> { return this.get("/api/market", { op: "launched" }); }

  /** What a pump.fun launch pays right now: the fees, the supply, the curve and where a coin graduates. */
  terms(): Promise<Terms> { return this.get("/api/launch", { action: "terms" }); }
  /** What a creator's first buy of `sol` gets at launch, from pump.fun's curve. */
  quote(sol: number): Promise<Quote> { return this.get("/api/launch", { action: "quote", sol: String(sol) }); }
  /** Which coins already trade under a ticker, and whether it copies a major's. */
  tickerCheck(symbol: string): Promise<TickerCheck> { return this.get("/api/launch", { action: "check", symbol }); }
  /** $HASH's contract when it is live, and the Open and Pro plans. */
  license(): Promise<License> { return this.get("/api/license", { action: "check" }); }

  /** The tools Hassha's MCP server offers (the same ones Ask Hassha runs on). */
  async tools(): Promise<Tool[]> { return (await this.rpc<{ tools: Tool[] }>("tools/list", {})).tools; }
  /** Run one MCP tool by name. */
  call(name: string, args: Record<string, unknown> = {}): Promise<ToolResult> { return this.rpc("tools/call", { name, arguments: args }); }

  /** A coin's icon path made absolute. */
  iconUrl(icon: string | null): string | null { return icon ? new URL(icon, this.baseUrl + "/").toString() : null; }

  private async rpc<T>(method: string, params: Record<string, unknown>): Promise<T> {
    const body = JSON.stringify({ jsonrpc: "2.0", id: ++this.rpcId, method, params });
    const j = await this.send<{ result?: T; error?: { code: number; message: string } }>("/api/mcp", { method: "POST", headers: { "content-type": "application/json", accept: "application/json" }, body });
    if (j.error) throw new HasshaError(j.error.message, 200, `RPC_${j.error.code}`);
    return j.result as T;
  }

  private get<T>(path: string, params: Record<string, string>): Promise<T> {
    return this.send<T>(`${path}?${new URLSearchParams(params)}`, { method: "GET", headers: { accept: "application/json" } });
  }

  private async send<T>(path: string, init: RequestInit): Promise<T> {
    for (let attempt = 0; ; attempt++) {
      const ctl = new AbortController();
      const timer = setTimeout(() => ctl.abort(), this.timeoutMs);
      let res: Response;
      try {
        res = await this.fetcher(this.baseUrl + path, { ...init, signal: ctl.signal });
      } catch (e) {
        clearTimeout(timer);
        if (attempt < this.retries) { await sleep(backoff(attempt, null)); continue; }
        throw new HasshaError(ctl.signal.aborted ? `No answer from ${this.baseUrl} within ${this.timeoutMs} ms.` : `Could not reach ${this.baseUrl}: ${(e as Error).message}`, 0, ctl.signal.aborted ? "TIMEOUT" : "NETWORK");
      }
      clearTimeout(timer);
      if ((res.status === 429 || res.status >= 500) && attempt < this.retries) { await sleep(backoff(attempt, res.headers.get("retry-after"))); continue; }
      const text = await res.text();
      let j: unknown = null;
      try { j = text ? JSON.parse(text) : null; } catch { /* not JSON: reported below */ }
      if (!res.ok) {
        const e = (j ?? {}) as { error?: string; code?: string };
        throw new HasshaError(e.error || `The API answered ${res.status}.`, res.status, e.code || `HTTP_${res.status}`);
      }
      if (j === null) throw new HasshaError("The API answered with something that is not JSON.", res.status, "NOT_JSON");
      return j as T;
    }
  }
}

/** Wait before asking again: the server's Retry-After when it names one, else 0.5 s, 1 s, 2 s, ... */
function backoff(attempt: number, retryAfter: string | null): number {
  const s = retryAfter == null ? NaN : Number(retryAfter);
  return Number.isFinite(s) && s >= 0 ? Math.min(s, 60) * 1000 : 500 * 2 ** attempt;
}

function mintOf(v: string): string {
  const s = String(v ?? "").trim();
  if (!MINT.test(s)) throw new HasshaError("That is not a Solana token address (base58, 32 to 44 characters).", 0, "INVALID_MINT");
  return s;
}
