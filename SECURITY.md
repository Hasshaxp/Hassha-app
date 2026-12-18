# Security

## What is in scope

- The SDKs and the CLIs in this repository (TypeScript, Python, Go, Rust).
- The public Hassha API they call: `/api/market`, `/api/launch`, `/api/license` and the MCP server at `/api/mcp`.
- The curve math in `spec/` and every SDK's `curve` module, since quotes are built from it.

## How to report

Please do not open a public issue for a vulnerability. Open a private report with GitHub's **Report a vulnerability**
button on the Security tab of this repository. Say what you found, how to reproduce it and what it could reach.

We answer within three days and keep you posted until it is fixed. Please give us time to ship a fix before you tell
anyone else.

## By design

- The SDKs only read. Nothing here signs, sends or holds a key, and no function asks for one.
- On the site, a launch and a swap are signed by the visitor's own wallet in the browser. Hassha builds the transaction,
  runs it once on Solana as a dry run, and never sees a key that can move funds.
- A new coin's own key is made in the browser for that one launch and forgotten after it signs.
- The MCP server offers read tools only: none of them can sign, send or trade.
- Hassha adds no fee to launches or swaps.

## Supported versions

Only the newest release of each SDK gets fixes.
