// Writes spec/curve-vectors.json from the TypeScript reference (build it first: cd sdk/typescript && npm run build).
// Every SDK reads this file in its tests and must give the same integers. The launch cases were checked against the
// Hassha site's own quote (/api/launch?action=quote) on 2026-12-18: 1 SOL buys 34,199,203.154141 tokens.
//   node spec/generate-vectors.mjs
import fs from "node:fs";
import path from "node:path";
import { LAUNCH, LAUNCH_FEES, afterBuy, buyCost, buyTokens, fee, marketCap, progressBps, sellProceeds } from "../sdk/typescript/dist/index.js";

const here = import.meta.dirname;
const s = (v) => v.toString();
const curveOf = (c) => ({ virtualSol: s(c.virtualSol), virtualTokens: s(c.virtualTokens), realTokens: s(c.realTokens), supply: s(c.supply) });
const SOL = 1_000_000_000n, TOK = 1_000_000n;

// a launch, then the same coin after 100M, 400M, 700M and every curve token sold
const states = [
  { name: "launch", curve: LAUNCH },
  { name: "after 100M tokens", curve: afterBuy(LAUNCH, 100_000_000n * TOK) },
  { name: "after 400M tokens", curve: afterBuy(LAUNCH, 400_000_000n * TOK) },
  { name: "after 700M tokens", curve: afterBuy(LAUNCH, 700_000_000n * TOK) },
  { name: "graduated", curve: afterBuy(LAUNCH, LAUNCH.realTokens) },
];
const feeSets = [
  { name: "launch", fees: LAUNCH_FEES },
  { name: "no creator fee", fees: { protocolBps: 95n, creatorBps: 0n } },
  { name: "lower tier", fees: { protocolBps: 75n, creatorBps: 5n } },
];
const lamports = [1n, 2n, 1_000_000n, 10_000_000n, 100_000_000n, 500_000_000n, SOL, 2_500_000_000n, 5n * SOL, 10n * SOL, 25n * SOL, 50n * SOL, 85n * SOL, 200n * SOL];
const tokenAmounts = [1n, TOK, 1_000_000n * TOK, 10_000_000n * TOK, 100_000_000n * TOK, 500_000_000n * TOK, 793_100_000n * TOK, 900_000_000n * TOK];

const out = {
  about: "pump.fun bonding curve vectors. SOL in lamports, tokens in raw units (6 decimals), fees in basis points, every number a string. Each SDK must give exactly these integers.",
  rounding: {
    fee: "ceil(amount * bps / 10000)",
    buyTokens: "input = (lamports - 1) * 10000 / (10000 + protocolBps + creatorBps); tokens = min(input * virtualTokens / (virtualSol + input), realTokens)",
    buyCost: "n = min(tokens, realTokens); sol = n * virtualSol / (virtualTokens - n) + 1; cost = sol + fee(sol, protocolBps) + fee(sol, creatorBps)",
    sellProceeds: "sol = tokens * virtualSol / (virtualTokens + tokens); proceeds = sol - fee(sol, protocolBps) - fee(sol, creatorBps)",
    afterBuy: "n = min(tokens, realTokens); virtualSol += n * virtualSol / (virtualTokens - n) + 1; virtualTokens -= n; realTokens -= n",
    marketCap: "virtualSol * supply / virtualTokens (lamports)",
    progressBps: "(launch realTokens - realTokens) * 10000 / launch realTokens",
  },
  launch: curveOf(LAUNCH),
  fee: [100n, 9_999n, 10_000n, 1_000_001n, 987_654_320n].flatMap((a) => [0n, 1n, 30n, 95n, 125n, 10_000n].map((b) => ({ amount: s(a), bps: s(b), fee: s(fee(a, b)) }))),
  states: states.map((st) => ({
    name: st.name,
    curve: curveOf(st.curve),
    marketCap: st.curve.virtualTokens === 0n ? null : s(marketCap(st.curve)),
    progressBps: s(progressBps(st.curve)),
  })),
  afterBuy: tokenAmounts.map((t) => ({ tokens: s(t), curve: curveOf(afterBuy(LAUNCH, t)) })),
  buyTokens: states.flatMap((st) => feeSets.flatMap((f) => lamports.map((l) => ({ state: st.name, fees: f.name, protocolBps: s(f.fees.protocolBps), creatorBps: s(f.fees.creatorBps), lamports: s(l), tokens: s(buyTokens(l, st.curve, f.fees)) })))),
  buyCost: states.filter((st) => st.curve.realTokens > 0n).flatMap((st) => feeSets.flatMap((f) => tokenAmounts.map((t) => ({ state: st.name, fees: f.name, protocolBps: s(f.fees.protocolBps), creatorBps: s(f.fees.creatorBps), tokens: s(t), lamports: s(buyCost(t, st.curve, f.fees)) })))),
  sellProceeds: states.filter((st) => st.name !== "launch").flatMap((st) => feeSets.flatMap((f) => tokenAmounts.slice(0, 6).map((t) => ({ state: st.name, fees: f.name, protocolBps: s(f.fees.protocolBps), creatorBps: s(f.fees.creatorBps), tokens: s(t), lamports: s(sellProceeds(t, st.curve, f.fees)) })))),
};

const file = path.join(here, "curve-vectors.json");
fs.writeFileSync(file, JSON.stringify(out, null, 1) + "\n");
console.log(`wrote ${path.relative(process.cwd(), file)}: ${out.buyTokens.length} buys, ${out.buyCost.length} costs, ${out.sellProceeds.length} sales, ${out.fee.length} fees`);
