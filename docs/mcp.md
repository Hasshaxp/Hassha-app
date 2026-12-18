# Hassha for agents (MCP)

Hassha runs an MCP server at `/api/mcp` on the site: Streamable HTTP with JSON answers and no session. Any agent that
speaks MCP can read pump.fun the way the site does. Every tool is read-only: none of them can sign, launch or trade.

## The tools

| Tool | Arguments | What it answers |
|---|---|---|
| `board` | `view`: `new`, `stretch` or `graduated` | the newest coins on their curve, the coins furthest along, or the newest graduates |
| `coin_check` | `coin`: ticker or address | price, market cap, curve, holders, age, and the creator's record |
| `holders` | `coin` | the largest holders outside the curve and pools, the top 10's share, and funder clusters |
| `trending` | `window`: `5m`, `1h`, `6h` or `24h` | the coins trending on Solana |
| `launch_terms` | | what a pump.fun launch costs and how it works right now |
| `dev_buy` | `sol` | what a creator's first buy gets at launch |
| `ticker_check` | `ticker` | coins already trading under a ticker |
| `launched_here` | | coins launched through Hassha |
| `hassha_token` | | `$HASH`, its contract once live, and what Hassha Pro opens |

`tools()` in every SDK lists them with their full input schemas, and `call(name, args)` runs one.

## Connect a client

Replace `https://<hassha-site>` with the Hassha site's address.

**Claude Code**

```sh
claude mcp add --transport http hassha https://<hassha-site>/api/mcp
```

**Cursor** (`.cursor/mcp.json`)

```json
{ "mcpServers": { "hassha": { "url": "https://<hassha-site>/api/mcp" } } }
```

**Codex** (`~/.codex/config.toml`)

```toml
[mcp_servers.hassha]
url = "https://<hassha-site>/api/mcp"
```

## From code

```ts
import { Hassha } from "@hassha/sdk";
const hassha = new Hassha({ baseUrl: "https://<hassha-site>" });
const tools = await hassha.tools();
const quote = await hassha.call("dev_buy", { sol: 1 });
```

Or by hand:

```sh
curl -s -X POST https://<hassha-site>/api/mcp -H 'content-type: application/json' \
  -d '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"dev_buy","arguments":{"sol":1}}}'
```

## Limits

Open: 60 calls an hour from one address. Hassha Pro: 1,500 calls an hour, by sending `Authorization: Bearer hs_...`
with a key made on the site's `$HASH` page. See [pro.md](pro.md).
