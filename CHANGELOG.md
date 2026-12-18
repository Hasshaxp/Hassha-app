# Changelog

All notable changes to this repository. Versions follow [Semantic Versioning](https://semver.org).

## [0.2.0] - 2026-12-18

### Changed
- Every SDK and CLI talks to https://hassha.fun unless `baseUrl` (or `--url`, or `HASSHA_URL`) names another site. An
  address that is not http(s) is still refused with `NO_BASE_URL`.

### Added
- `$HASH`'s contract, `7iabZ5hSTV5VCAVVnwg9iJv7pD4hGjd2kGHiXnFdpump`, in the README and the docs; `license()` answers it live.
- `DEFAULT_BASE_URL` in TypeScript, Python, Go and Rust.

## [0.1.0] - 2026-12-18

### Added
- SDKs in TypeScript, Python, Go and Rust for the Hassha API: the pump.fun board, the coins filling their curve, the
  trending lists, search, a coin with its creator's record, market cap charts from 1 second to 1 week, holders with
  funder clusters, the trade tape with wallet tags, launch terms, launch quotes, the ticker check, the launched shelf,
  the plans, and Hassha's MCP tools.
- pump.fun's bonding curve in whole numbers in every SDK: buys by SOL, buys by tokens, sales, the curve after a buy,
  market cap, progress and fees, rounded the way pump.fun's program rounds.
- `spec/curve-vectors.json`, written by the TypeScript reference, which all four SDKs must match. Its launch cases
  match the site's own quotes (1 SOL at launch buys 34,199,203.154141 tokens).
- A `hassha` CLI in every language: `board`, `filling`, `trending`, `search`, `coin`, `holders`, `tape`, `chart`,
  `quote`, `ticker`, `terms`, `tools`, `call`.
- Docs for the API, the curve, the coin check, launching, MCP and Hassha Pro.
- CI for every SDK on every push.

[0.2.0]: https://github.com/Hasshaxp/Hassha-app/releases/tag/v0.2.0
[0.1.0]: https://github.com/Hasshaxp/Hassha-app/releases/tag/v0.1.0
