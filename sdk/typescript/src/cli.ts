#!/usr/bin/env node
// hassha: the Hassha board, coins, holders, trade tape, charts and launch quotes in a terminal.
//   hassha board | filling | trending 24h | coin <mint> | holders <mint> | tape <mint> | chart <mint> 1h
//   hassha quote 1 | ticker HASH | terms | tools | call <tool> '{"coin":"..."}'
//   --url <site> (or HASSHA_URL) picks the Hassha site, --json prints the raw answer.
import { Hassha, HasshaError } from "./client.js";
import { buyTokens, fromTerms, units } from "./curve.js";
import { ago, mc, pct, short, spark, tokens, usd } from "./format.js";
import type { Coin, Interval, Window } from "./types.js";

const HELP = `hassha <command> [args] [--url <site>] [--json]

  board [new|graduated]     the newest pump.fun coins on their curve, or the newest graduates
  filling                   coins furthest along their curve, most sold first
  trending [5m|1h|6h|24h]   coins trending on Solana
  search <text>             coins by name, ticker or address
  coin <mint>               one coin, its last 24 hours and its creator's record
  holders <mint>            the top holders and wallets funded by the same wallet
  tape <mint>               the newest trades with their wallet tags
  chart <mint> [interval]   market cap candles (1s 15s 1m 5m 15m 30m 1h 4h 1d 1w)
  quote <sol>               what a first buy of <sol> gets at launch
  ticker <SYMBOL>           coins already trading under a ticker
  terms                     what a pump.fun launch pays right now
  tools                     the MCP tools Hassha offers agents
  call <tool> [json]        run one MCP tool

The site is https://hassha.fun, or the one --url or the HASSHA_URL environment variable names.`;

const pad = (s: string, n: number) => (s.length > n ? s.slice(0, n - 1) + "…" : s.padEnd(n));
const lpad = (s: string, n: number) => s.padStart(n);
const row = (c: Coin, now: number) => `${pad("$" + c.symbol, 12)} ${pad(c.name, 22)} ${lpad(mc(c.mcap), 9)} ${lpad(c.curvePct == null ? "—" : c.curvePct === 100 ? "graduated" : pct(c.curvePct, false), 9)} ${lpad(ago(c.createdAt, now), 5)}  ${short(c.mint, 5)}`;

export async function run(argv: string[], out: (s: string) => void = console.log): Promise<number> {
  const args = [...argv];
  const flag = (name: string) => { const i = args.indexOf(name); if (i < 0) return undefined; const v = args[i + 1]; args.splice(i, 2); return v; };
  const json = args.includes("--json"); if (json) args.splice(args.indexOf("--json"), 1);
  const url = flag("--url");
  const [cmd, a1, a2] = args;
  if (!cmd || cmd === "help" || cmd === "--help" || cmd === "-h") { out(HELP); return 0; }
  const api = new Hassha({ baseUrl: url });
  const now = Date.now();
  const show = (v: unknown) => (out(JSON.stringify(v, null, 2)), 0);
  switch (cmd) {
    case "board": {
      const b = await api.board();
      if (json) return show(b);
      const list = a1 === "graduated" ? b.graduated : b.recent;
      out(a1 === "graduated" ? "Newest graduates" : "Just launched on pump.fun");
      list.slice(0, 20).forEach((c) => out(row(c, now)));
      return 0;
    }
    case "filling": {
      const f = await api.filling();
      if (json) return show(f);
      out("Filling the curve, most sold first");
      f.coins.slice(0, 20).forEach((c) => out(row(c, now)));
      return 0;
    }
    case "trending": {
      const t = await api.trending((a1 as Window) || "1h");
      if (json) return show(t);
      out(`Trending on Solana, ${t.window}`);
      t.coins.slice(0, 20).forEach((c) => out(row(c, now)));
      return 0;
    }
    case "search": {
      if (!a1) throw new HasshaError("Give a name, a ticker or an address.", 0, "USAGE");
      const s = await api.search(args.slice(1).join(" "));
      if (json) return show(s);
      s.coins.forEach((c) => out(row(c, now)));
      return 0;
    }
    case "coin": {
      const r = await api.coin(a1);
      if (json) return show(r);
      const c = r.coin, a = c.audit;
      out(`$${c.symbol}  ${c.name}  ${short(c.mint, 6)}`);
      out(`Market cap ${mc(c.mcap)}  24h ${pct(r.day.priceChange ?? c.change?.h24)}  liquidity ${usd(c.liquidity)}  holders ${c.holders?.toLocaleString("en-US") ?? "—"}`);
      const n = (v: number | null | undefined) => (v == null ? "—" : v.toLocaleString("en-US"));
      out(`Curve ${c.curvePct == null ? "—" : c.curvePct === 100 ? "graduated" : pct(c.curvePct, false)}  age ${ago(c.createdAt, now)}  buys ${n(r.day.buys)}  sells ${n(r.day.sells)}`);
      out(`Creator ${short(c.dev, 5)}: ${n(a?.devMints)} coin${a?.devMints === 1 ? "" : "s"} made, ${n(a?.devMigrations)} graduated, holds ${a?.devPct == null ? "—" : a.devPct.toFixed(2) + "%"} of this one`);
      out(`Top 10 hold ${a?.topHoldersPct == null ? "—" : a.topHoldersPct.toFixed(2) + "%"}  mint authority ${a?.mintAuthorityOff ? "off" : a?.mintAuthorityOff === false ? "ON" : "—"}  freeze authority ${a?.freezeAuthorityOff ? "off" : a?.freezeAuthorityOff === false ? "ON" : "—"}`);
      return 0;
    }
    case "holders": {
      const h = await api.holders(a1);
      if (json) return show(h);
      out(`Top 10 hold ${h.top10Pct == null ? "—" : h.top10Pct.toFixed(2) + "%"}, ${h.total?.toLocaleString("en-US") ?? "—"} holders`);
      h.holders.slice(0, 15).forEach((x, i) => out(`${lpad(String(i + 1), 2)}  ${short(x.address, 5)}  ${lpad(tokens(x.amount), 9)}  ${lpad(x.pct == null ? "—" : x.pct.toFixed(2) + "%", 7)}  funded by ${short(x.funder, 4)}`));
      if (h.clusters.length) out(`Clusters: ${h.clusters.map((c) => `${c.count} wallets from ${short(c.funder, 4)} hold ${c.pct == null ? "—" : c.pct.toFixed(2) + "%"}`).join("; ")}`);
      else out(h.fundersKnown ? "No two of these holders share a first funder." : "First funders are unknown for these holders.");
      return 0;
    }
    case "tape": {
      const t = await api.trades(a1);
      if (json) return show(t);
      t.trades.slice(0, 25).forEach((x) => out(`${lpad(ago(x.t, now), 4)}  ${pad(x.side === "buy" ? "Buy" : "Sell", 4)}  ${lpad(usd(x.usd), 7)}  ${lpad(x.sol == null ? "—" : x.sol.toFixed(3), 8)} SOL  ${short(x.wallet, 4)}  ${x.tags.join(" ")}`));
      return 0;
    }
    case "chart": {
      const k = await api.chart(a1, (a2 as Interval) || "5m", 120);
      if (json) return show(k);
      if (!k.candles.length) { out("No candles yet."); return 0; }
      const closes = k.candles.map((c) => c.close), last = closes[closes.length - 1];
      out(`Market cap, ${k.interval} candles: ${mc(Math.min(...k.candles.map((c) => c.low)))} to ${mc(Math.max(...k.candles.map((c) => c.high)))}, now ${mc(last)}`);
      out(spark(closes) || "One candle so far.");
      return 0;
    }
    case "quote": {
      const sol = Number(a1);
      if (!Number.isFinite(sol) || sol <= 0) throw new HasshaError("Give the SOL for the first buy, e.g. hassha quote 1", 0, "USAGE");
      const [t, q] = await Promise.all([api.terms(), api.quote(sol)]);
      const { curve, fees } = fromTerms(t);
      const mine = buyTokens(BigInt(Math.round(sol * 1e9)), curve, fees);
      if (json) return show({ site: q, local: { tokens: units(mine, 1_000_000n) } });
      out(`${sol} SOL at launch buys ${tokens(q.tokens)} tokens, ${q.pct.toFixed(2)}% of the supply`);
      out(`The curve math here gives ${units(mine, 1_000_000n)} tokens: ${units(mine, 1_000_000n) === String(q.tokens) ? "the same as the site" : "the site answered " + q.tokens}`);
      out(`Fees on the curve: ${(Number(fees.protocolBps) / 100).toFixed(2)}% to pump.fun, ${(Number(fees.creatorBps) / 100).toFixed(2)}% to the creator. The coin graduates at ${t.graduationSol} SOL.`);
      return 0;
    }
    case "ticker": {
      if (!a1) throw new HasshaError("Give a ticker, e.g. hassha ticker HASH", 0, "USAGE");
      const c = await api.tickerCheck(a1);
      if (json) return show(c);
      out(`$${c.symbol}: ${c.sameTicker} coin${c.sameTicker === 1 ? " already trades" : "s already trade"} under it${c.major ? ", and it copies a major's ticker" : ""}`);
      c.top.forEach((x) => out(`  ${pad(x.name, 24)} ${lpad(mc(x.mcap), 9)}  ${x.mint}`));
      return 0;
    }
    case "terms": {
      const t = await api.terms();
      if (json) return show(t);
      out(`pump.fun: ${t.supply.toLocaleString("en-US")} tokens, ${t.curveTokens.toLocaleString("en-US")} on the curve`);
      out(`Fees: ${t.protocolFeeBps == null ? "—" : (t.protocolFeeBps / 100).toFixed(2) + "%"} protocol, ${t.creatorFeeBps == null ? "—" : (t.creatorFeeBps / 100).toFixed(2) + "%"} creator; Hassha adds none`);
      out(`A coin graduates at ${t.graduationSol} SOL. A first buy at launch can be up to ${t.maxDevSol} SOL.`);
      return 0;
    }
    case "tools": {
      const tools = await api.tools();
      if (json) return show(tools);
      tools.forEach((x) => out(`${pad(x.name, 16)} ${x.description.split(". ")[0]}`));
      return 0;
    }
    case "call": {
      if (!a1) throw new HasshaError("Name a tool: hassha tools lists them.", 0, "USAGE");
      const r = await api.call(a1, a2 ? JSON.parse(a2) : {});
      if (json) return show(r);
      r.content.forEach((c) => c.text && out(c.text));
      return r.isError ? 1 : 0;
    }
    default:
      out(HELP);
      return 2;
  }
}

const isMain = (() => { try { return import.meta.url === new URL(`file://${process.argv[1]}`).href || process.argv[1]?.endsWith("/hassha"); } catch { return false; } })();
if (isMain) {
  // exitCode, not exit(): a pipe gets the whole answer before the process ends
  run(process.argv.slice(2)).then((code) => { process.exitCode = code; }, (e) => {
    console.error(e instanceof HasshaError ? `hassha: ${e.message}` : e);
    process.exitCode = 1;
  });
}
