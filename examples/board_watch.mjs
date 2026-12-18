// Watches pump.fun's newest launches through Hassha and prints each new coin once, with its creator's record.
//   cd sdk/typescript && npm install && npm run build && cd ../..
//   node examples/board_watch.mjs          (HASSHA_URL=<another site> to point it elsewhere)
import { Hassha, HasshaError, mc, short } from "../sdk/typescript/dist/index.js";

const hassha = new Hassha();
const seen = new Set();
let first = true;

async function tick() {
  try {
    const { recent } = await hassha.board();
    for (const c of [...recent].reverse()) {
      if (seen.has(c.mint)) continue;
      seen.add(c.mint);
      if (first) continue; // the first read only learns what is already there
      const made = c.audit?.devMints, grads = c.audit?.devMigrations;
      console.log(`${new Date().toLocaleTimeString("en-US")}  $${c.symbol.padEnd(10)} ${mc(c.mcap).padStart(8)}  creator ${short(c.dev, 4)} made ${made ?? "—"}, ${grads ?? "—"} graduated  ${c.mint}`);
    }
    first = false;
  } catch (e) {
    console.error(e instanceof HasshaError ? `${e.code}: ${e.message}` : e);
  }
}

await tick();
console.log(`Watching ${hassha.baseUrl} for new pump.fun coins. Ctrl+C to stop.`);
setInterval(tick, 12_000);
