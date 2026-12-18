#!/usr/bin/env sh
# A tour of the Hassha API with nothing but curl. Every call is a public read.
#   HASSHA_URL=https://<hassha-site> sh examples/curl.sh
set -eu
: "${HASSHA_URL:?set HASSHA_URL to the Hassha site, e.g. https://<hassha-site>}"
H="${HASSHA_URL%/}"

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
