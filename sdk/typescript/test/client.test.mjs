// The client against a fake site: the URLs it asks for, its errors, its retries and the MCP calls.
import { test } from "node:test";
import assert from "node:assert/strict";
import { Hassha, HasshaError } from "../dist/index.js";

const MINT = "2chu7TJy2if1R234kBUdXgwA5YYN1ku56QYzQG2Qpump";

function fake(answers) {
  const calls = [];
  const fetch = async (url, init = {}) => {
    calls.push({ url, init });
    const a = answers.shift();
    if (a instanceof Error) throw a;
    const { status = 200, body = {}, headers = {} } = a;
    return new Response(typeof body === "string" ? body : JSON.stringify(body), { status, headers: { "content-type": "application/json", ...headers } });
  };
  return { fetch, calls };
}

test("the site is hassha.fun unless told otherwise", () => {
  const saved = process.env.HASSHA_URL;
  delete process.env.HASSHA_URL;
  try {
    assert.equal(new Hassha().baseUrl, "https://hassha.fun");
    process.env.HASSHA_URL = "https://hassha.example/";
    assert.equal(new Hassha().baseUrl, "https://hassha.example");
    assert.throws(() => new Hassha({ baseUrl: "hassha.fun" }), (e) => e instanceof HasshaError && e.code === "NO_BASE_URL");
    delete process.env.HASSHA_URL;
  } finally {
    if (saved !== undefined) process.env.HASSHA_URL = saved;
  }
});

test("reads go to the right op with the right query", async () => {
  const f = fake([{ body: { coins: [], recent: [], graduated: [], at: 1 } }, { body: { coin: {}, day: {}, at: 1 } }, { body: { mint: MINT, interval: "1h", unit: "mcap", candles: [], at: 1 } }, { body: { sol: 1, tokens: 34199203.154141, pct: 3.42 } }]);
  const api = new Hassha({ baseUrl: "https://hassha.example/", fetch: f.fetch });
  await api.board();
  await api.coin(MINT);
  await api.chart(MINT, "1h", 24);
  await api.quote(1);
  assert.deepEqual(f.calls.map((c) => c.url), [
    "https://hassha.example/api/market?op=gems",
    `https://hassha.example/api/market?op=coin&m=${MINT}`,
    `https://hassha.example/api/market?op=chart&m=${MINT}&i=1h&n=24`,
    "https://hassha.example/api/launch?action=quote&sol=1",
  ]);
});

test("a bad address never leaves the machine", async () => {
  const f = fake([]);
  const api = new Hassha({ baseUrl: "https://hassha.example", fetch: f.fetch });
  assert.throws(() => api.coin("not-a-mint"), (e) => e.code === "INVALID_MINT");
  assert.throws(() => api.chart(MINT, "5m", 0), (e) => e.code === "INVALID_COUNT");
  assert.equal(f.calls.length, 0);
});

test("a refusal carries the API's message and code", async () => {
  const f = fake([{ status: 404, body: { error: "No coin was found at that address.", code: "NOT_FOUND" } }]);
  const api = new Hassha({ baseUrl: "https://hassha.example", fetch: f.fetch });
  await assert.rejects(api.coin(MINT), (e) => e instanceof HasshaError && e.status === 404 && e.code === "NOT_FOUND" && /No coin/.test(e.message));
});

test("429 and 5xx are asked again, honouring Retry-After", async () => {
  const f = fake([{ status: 429, body: { error: "Slow down", code: "RATE_LIMITED" }, headers: { "retry-after": "0" } }, { status: 502, body: "bad gateway" }, { body: { coins: [], at: 2 } }]);
  const api = new Hassha({ baseUrl: "https://hassha.example", fetch: f.fetch, retries: 2 });
  const r = await api.filling();
  assert.equal(r.at, 2);
  assert.equal(f.calls.length, 3);
});

test("it stops asking after the retries", async () => {
  const f = fake([{ status: 503, body: { error: "down", code: "UPSTREAM" }, headers: { "retry-after": "0" } }, { status: 503, body: { error: "still down", code: "UPSTREAM" }, headers: { "retry-after": "0" } }]);
  const api = new Hassha({ baseUrl: "https://hassha.example", fetch: f.fetch, retries: 1 });
  await assert.rejects(api.terms(), (e) => e.status === 503 && e.code === "UPSTREAM");
  assert.equal(f.calls.length, 2);
});

test("MCP tools are JSON-RPC posts to /api/mcp", async () => {
  const f = fake([
    { body: { jsonrpc: "2.0", id: 1, result: { tools: [{ name: "board", description: "pump.fun right now", inputSchema: {} }] } } },
    { body: { jsonrpc: "2.0", id: 2, result: { content: [{ type: "text", text: "ok" }] } } },
    { body: { jsonrpc: "2.0", id: 3, error: { code: -32602, message: "Unknown tool" } } },
  ]);
  const api = new Hassha({ baseUrl: "https://hassha.example", fetch: f.fetch });
  assert.equal((await api.tools())[0].name, "board");
  assert.equal((await api.call("dev_buy", { sol: 1 })).content[0].text, "ok");
  await assert.rejects(api.call("nope"), (e) => e.code === "RPC_-32602");
  const sent = JSON.parse(f.calls[1].init.body);
  assert.equal(f.calls[1].url, "https://hassha.example/api/mcp");
  assert.equal(f.calls[1].init.method, "POST");
  assert.deepEqual(sent.params, { name: "dev_buy", arguments: { sol: 1 } });
});

test("icons become absolute", () => {
  const api = new Hassha({ baseUrl: "https://hassha.example", fetch: fake([]).fetch });
  assert.equal(api.iconUrl(`/api/icon?m=${MINT}`), `https://hassha.example/api/icon?m=${MINT}`);
  assert.equal(api.iconUrl(null), null);
});
