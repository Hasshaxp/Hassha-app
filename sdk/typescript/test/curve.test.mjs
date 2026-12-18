// The curve against spec/curve-vectors.json, and the launch quotes the Hassha site answered on 2026-12-18.
import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import { LAUNCH, LAUNCH_FEES, afterBuy, buyCost, buyTokens, fee, fromTerms, graduated, marketCap, progressBps, sellProceeds, units } from "../dist/index.js";

const V = JSON.parse(fs.readFileSync(new URL("../../../spec/curve-vectors.json", import.meta.url), "utf8"));
const B = (v) => BigInt(v);
const curveOf = (c) => ({ virtualSol: B(c.virtualSol), virtualTokens: B(c.virtualTokens), realTokens: B(c.realTokens), supply: B(c.supply) });
const states = Object.fromEntries(V.states.map((s) => [s.name, curveOf(s.curve)]));
const feesOf = (v) => ({ protocolBps: B(v.protocolBps), creatorBps: B(v.creatorBps) });

test("the launch curve is the spec's", () => {
  assert.deepEqual(curveOf(V.launch), LAUNCH);
});

test("fees round up", () => {
  for (const v of V.fee) assert.equal(fee(B(v.amount), B(v.bps)), B(v.fee), `${v.amount} at ${v.bps} bps`);
});

test("market cap and progress for every state", () => {
  for (const s of V.states) {
    const c = curveOf(s.curve);
    assert.equal(progressBps(c), B(s.progressBps), s.name);
    if (s.marketCap !== null) assert.equal(marketCap(c), B(s.marketCap), s.name);
  }
  assert.equal(graduated(states.graduated), true);
  assert.equal(graduated(states.launch), false);
});

test("the curve after a buy", () => {
  for (const v of V.afterBuy) assert.deepEqual(afterBuy(LAUNCH, B(v.tokens)), curveOf(v.curve), `${v.tokens} tokens`);
});

test("buys by SOL", () => {
  for (const v of V.buyTokens) assert.equal(buyTokens(B(v.lamports), states[v.state], feesOf(v)), B(v.tokens), `${v.lamports} lamports, ${v.state}, ${v.fees}`);
});

test("buys by tokens", () => {
  for (const v of V.buyCost) assert.equal(buyCost(B(v.tokens), states[v.state], feesOf(v)), B(v.lamports), `${v.tokens} tokens, ${v.state}, ${v.fees}`);
});

test("sales", () => {
  for (const v of V.sellProceeds) assert.equal(sellProceeds(B(v.tokens), states[v.state], feesOf(v)), B(v.lamports), `${v.tokens} tokens, ${v.state}, ${v.fees}`);
});

test("the site's own launch quotes, 2026-12-18", () => {
  const site = { "0.1": "3520918.746848", "1": "34199203.154141", "5": "151660777.334045", "50": "667496111.968053" };
  for (const [sol, want] of Object.entries(site)) assert.equal(units(buyTokens(BigInt(Math.round(Number(sol) * 1e9)), LAUNCH, LAUNCH_FEES), 1_000_000n), want, `${sol} SOL`);
});

test("terms from the site become the launch curve", () => {
  const { curve, fees } = fromTerms({ virtualSol: 30, virtualTokens: 1073000000, curveTokens: 793100000, supply: 1000000000, protocolFeeBps: 95, creatorFeeBps: 30 });
  assert.deepEqual(curve, LAUNCH);
  assert.deepEqual(fees, LAUNCH_FEES);
  assert.throws(() => fromTerms({ virtualSol: 30, virtualTokens: 1, curveTokens: 1, supply: 1, protocolFeeBps: null, creatorFeeBps: 30 }), RangeError);
});

test("units keeps every digit", () => {
  assert.equal(units(34_199_203_154_141n, 1_000_000n), "34199203.154141");
  assert.equal(units(1_500_000_000n, 1_000_000_000n), "1.5");
  assert.equal(units(7n, 1_000_000n), "0.000007");
  assert.equal(units(-2_000_000n, 1_000_000n), "-2");
});
