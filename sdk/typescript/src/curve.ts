// pump.fun's bonding curve in whole numbers: SOL in lamports (1 SOL = 1,000,000,000) and tokens in raw units (6
// decimals, 1 token = 1,000,000). Every function rounds the way pump.fun's program and its SDK round, so a quote here is
// the quote the Hassha site shows for the same curve and fees.

/** A curve's reserves. `realTokens` is what is still for sale; when it reaches 0 the coin graduates into a pool. */
export interface Curve {
  virtualSol: bigint;
  virtualTokens: bigint;
  realTokens: bigint;
  supply: bigint;
}

/** Fees in basis points (1 bp = 0.01%). pump.fun takes `protocolBps` and pays the coin's creator `creatorBps`. */
export interface Fees {
  protocolBps: bigint;
  creatorBps: bigint;
}

export const LAMPORTS_PER_SOL = 1_000_000_000n;
export const TOKEN_UNIT = 1_000_000n;

/** A brand new pump.fun coin, as pump.fun's global account sets it (read live from `/api/launch?action=terms`). */
export const LAUNCH: Curve = {
  virtualSol: 30_000_000_000n,
  virtualTokens: 1_073_000_000_000_000n,
  realTokens: 793_100_000_000_000n,
  supply: 1_000_000_000_000_000n,
};

/** The fees a launch pays today: 0.95% to pump.fun and 0.30% to the creator (read live from the same terms). */
export const LAUNCH_FEES: Fees = { protocolBps: 95n, creatorBps: 30n };

const BPS = 10_000n;

/** A fee on `amount`, rounded up the way the program rounds it. */
export function fee(amount: bigint, bps: bigint): bigint {
  return (amount * bps + BPS - 1n) / BPS;
}

/** The curve and fees from the terms the site answers (`terms()`), whose figures are in SOL and whole tokens. */
export function fromTerms(t: { virtualSol: number; virtualTokens: number; curveTokens: number; supply: number; protocolFeeBps: number | null; creatorFeeBps: number | null }): { curve: Curve; fees: Fees } {
  const whole = (v: number, unit: bigint) => {
    const [i, f = ""] = String(v).split(".");
    const places = unit === LAMPORTS_PER_SOL ? 9 : 6;
    return BigInt(i) * unit + BigInt((f + "0".repeat(places)).slice(0, places));
  };
  if (t.protocolFeeBps == null || t.creatorFeeBps == null) throw new RangeError("The terms carry no fees, so no quote can be made.");
  return {
    curve: { virtualSol: whole(t.virtualSol, LAMPORTS_PER_SOL), virtualTokens: whole(t.virtualTokens, TOKEN_UNIT), realTokens: whole(t.curveTokens, TOKEN_UNIT), supply: whole(t.supply, TOKEN_UNIT) },
    fees: { protocolBps: BigInt(t.protocolFeeBps), creatorBps: BigInt(t.creatorFeeBps) },
  };
}

/** Tokens that `lamports` buys, fees included in the spend. Capped at what is left on the curve. */
export function buyTokens(lamports: bigint, curve: Curve = LAUNCH, fees: Fees = LAUNCH_FEES): bigint {
  if (lamports <= 0n || curve.virtualTokens === 0n) return 0n;
  const input = ((lamports - 1n) * BPS) / (BPS + fees.protocolBps + fees.creatorBps);
  const out = (input * curve.virtualTokens) / (curve.virtualSol + input);
  return out < curve.realTokens ? out : curve.realTokens;
}

/** Lamports it costs to buy exactly `tokens`, fees included. Capped at what is left on the curve. */
export function buyCost(tokens: bigint, curve: Curve = LAUNCH, fees: Fees = LAUNCH_FEES): bigint {
  if (tokens <= 0n || curve.virtualTokens === 0n) return 0n;
  const n = tokens < curve.realTokens ? tokens : curve.realTokens;
  const sol = (n * curve.virtualSol) / (curve.virtualTokens - n) + 1n;
  return sol + fee(sol, fees.protocolBps) + fee(sol, fees.creatorBps);
}

/** Lamports a sale of `tokens` pays out, after fees. */
export function sellProceeds(tokens: bigint, curve: Curve, fees: Fees = LAUNCH_FEES): bigint {
  if (tokens <= 0n || curve.virtualTokens === 0n) return 0n;
  const sol = (tokens * curve.virtualSol) / (curve.virtualTokens + tokens);
  return sol - fee(sol, fees.protocolBps) - fee(sol, fees.creatorBps);
}

/** The curve after someone buys exactly `tokens` (the reserves move by the price, never by the fees). */
export function afterBuy(curve: Curve, tokens: bigint): Curve {
  const n = tokens < curve.realTokens ? tokens : curve.realTokens;
  if (n <= 0n) return { ...curve };
  const sol = (n * curve.virtualSol) / (curve.virtualTokens - n) + 1n;
  return { virtualSol: curve.virtualSol + sol, virtualTokens: curve.virtualTokens - n, realTokens: curve.realTokens - n, supply: curve.supply };
}

/** The coin's market cap in lamports: the curve's price times the whole supply. */
export function marketCap(curve: Curve): bigint {
  if (curve.virtualTokens === 0n) throw new RangeError("A curve with no virtual tokens has no price.");
  return (curve.virtualSol * curve.supply) / curve.virtualTokens;
}

/** How far through the curve a coin is, in basis points (10,000 means graduated), against the launch's tokens for sale. */
export function progressBps(curve: Curve, start: bigint = LAUNCH.realTokens): bigint {
  if (start <= 0n) return 0n;
  const sold = start - curve.realTokens;
  return sold <= 0n ? 0n : (sold * BPS) / start;
}

/** True once every token on the curve has sold. */
export const graduated = (curve: Curve): boolean => curve.realTokens === 0n;

/** Whole SOL from lamports, or whole tokens from raw units, as a decimal string with every digit kept. */
export function units(raw: bigint, unit: bigint): string {
  const neg = raw < 0n, a = neg ? -raw : raw;
  const places = unit.toString().length - 1;
  const f = (a % unit).toString().padStart(places, "0").replace(/0+$/, "");
  return `${neg ? "-" : ""}${a / unit}${f ? "." + f : ""}`;
}
