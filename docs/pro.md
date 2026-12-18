# $HASH and Hassha Pro

![The curve plate](../assets/06-curve.webp)

`$HASH` is Hassha's own token and the license for **Hassha Pro**. Launching, trading and every coin check stay free for
everyone.

| | Open | Hassha Pro |
|---|---|---|
| Who | every wallet | a wallet holding 250,000 `$HASH` |
| Questions to Ask Hassha | 20 a day | 200 a day |
| MCP calls | 60 an hour | 1,500 an hour |
| Launched on Hassha shelf | listed | listed first |

## How the plan is checked

- Pro is read from the wallet's balance every time it is used. Nothing is stored, so after a sale the plan falls back
  to Open within a minute.
- Signing in is one message from your wallet. It signs no transaction and moves nothing.
- An agent sends `Authorization: Bearer hs_...` with a 30 day key made on the site's `$HASH` page.

## The contract

`license()` answers `$HASH`'s contract once it is live, and `null` until then. The only contract is the one the site
and the Hassha account on X show, pinned. Older HASH coins on Solana live at other addresses and were made by other
people; `tickerCheck("HASH")` lists them.

Until the contract is live, the site runs Pro as a preview for every wallet.
