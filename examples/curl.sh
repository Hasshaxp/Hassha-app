#!/usr/bin/env sh
# A tour of the Hassha API with nothing but curl. Every call is a public read.
#   sh examples/curl.sh          (HASSHA_URL=<another site> to point it elsewhere)
set -eu
H="${HASSHA_URL:-https://hassha.fun}"
H="${H%/}"

echo "What a pump.fun launch pays right now"
curl -fsS "$H/api/launch?action=terms"; echo

echo "What a 1 SOL first buy gets at launch"
curl -fsS "$H/api/launch?action=quote&sol=1"; echo

echo "The newest coins on pump.fun (the first 600 characters)"
curl -fsS "$H/api/market?op=gems" | head -c 600; echo

echo "The coins furthest along their curve (the first 600 characters)"
curl -fsS "$H/api/market?op=stretch" | head -c 600; echo

echo "Coins already trading as HASH"
curl -fsS "$H/api/launch?action=check&symbol=HASH"; echo

echo "The MCP tools agents get"
curl -fsS -X POST "$H/api/mcp" -H 'content-type: application/json' \
  -d '{"jsonrpc":"2.0","id":1,"method":"tools/list"}' | head -c 600; echo
