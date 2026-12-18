// How Hassha writes numbers: dollars short where a row is narrow, market caps to four figures, ages short, addresses
// shortened. Unknown stays a dash.
const DASH = "—";

export function usd(n: number | null | undefined): string {
  if (n == null || !Number.isFinite(n)) return DASH;
  const s = n < 0 ? "-" : "", a = Math.abs(n);
  if (a < 1000) return `${s}$${a.toLocaleString("en-US", { maximumFractionDigits: a < 10 ? 2 : 0 })}`;
  if (a < 1e6) return `${s}$${(a / 1e3).toFixed(a < 1e4 ? 2 : a < 1e5 ? 1 : 0)}K`;
  if (a < 1e9) return `${s}$${(a / 1e6).toFixed(a < 1e8 ? 2 : 1)}M`;
  return `${s}$${(a / 1e9).toFixed(2)}B`;
}

/** A market cap with four figures: $45.13K, $1.204M. */
export function mc(n: number | null | undefined): string {
  if (n == null || !Number.isFinite(n)) return DASH;
  const s = n < 0 ? "-" : "", a = Math.abs(n);
  if (a < 1000) return `${s}$${a.toFixed(a < 10 ? 2 : 0)}`;
  const [d, u] = a < 1e6 ? [1e3, "K"] : a < 1e9 ? [1e6, "M"] : [1e9, "B"];
  const v = a / d;
  return `${s}$${v.toFixed(v < 10 ? 3 : v < 100 ? 2 : 1)}${u}`;
}

export function pct(n: number | null | undefined, signed = true): string {
  if (n == null || !Number.isFinite(n)) return DASH;
  const s = signed ? (n > 0 ? "+" : n < 0 ? "-" : "") : n < 0 ? "-" : "";
  const a = Math.abs(n);
  return `${s}${a >= 100 ? Math.round(a).toLocaleString("en-US") : a.toFixed(1)}%`;
}

export function tokens(n: number | null | undefined): string {
  if (n == null || !Number.isFinite(n)) return DASH;
  const a = Math.abs(n);
  if (a < 1e3) return n.toFixed(a < 10 ? 2 : 0);
  if (a < 1e6) return `${(n / 1e3).toFixed(1)}K`;
  if (a < 1e9) return `${(n / 1e6).toFixed(2)}M`;
  return `${(n / 1e9).toFixed(2)}B`;
}

export const short = (a: string | null | undefined, n = 4): string => (a ? `${a.slice(0, n)}…${a.slice(-n)}` : DASH);

export function ago(t: number | null | undefined, now = Date.now()): string {
  if (!t) return DASH;
  const s = Math.max(0, Math.round((now - t) / 1000));
  if (s < 60) return `${s}s`;
  const m = Math.floor(s / 60);
  if (m < 60) return `${m}m`;
  const h = Math.floor(m / 60);
  return h < 48 ? `${h}h` : `${Math.floor(h / 24)}d`;
}

/** A row of block characters for a series, low to high: ▁▂▃▄▅▆▇█. */
export function spark(values: number[]): string {
  const v = values.filter((x) => Number.isFinite(x));
  if (v.length < 2) return "";
  const lo = Math.min(...v), hi = Math.max(...v), bars = "▁▂▃▄▅▆▇█";
  return v.map((x) => bars[hi === lo ? 3 : Math.round(((x - lo) / (hi - lo)) * 7)]).join("");
}
