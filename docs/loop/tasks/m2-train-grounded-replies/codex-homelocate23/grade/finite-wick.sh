#!/usr/bin/env bash
set -euo pipefail

root=$(realpath "${1:?owned run root}")
stage=$(realpath "${2:?empty preflight stage}")
store=$(dirname "$root")
previous="$store/20261123-codex-homevalue/writer/finite"
fixture="$root/writer/finite"
pieces="$store/20261122-codex-negator-action/audit/token-pieces.json"
cd "$root/grade"
cmp "$previous/baseline.json" "$fixture/historical-baseline.json"
cmp "$previous/auth.json" "$fixture/historical-supplied.json"
cmp "$previous/wrong.json" "$fixture/historical-late-wrong.json"
cmp <(jq -cS '.[] | del(.home_locator)' "$fixture/historical-discovery.json") \
    <(jq -cS '.[]' "$fixture/historical-supplied.json")
jq -e 'length==138 and all(.[]; .home_locator.status=="accepted" and .home_locator.source_verified)' \
    "$fixture/historical-discovery.json" >/dev/null
jq -n '[inputs | {key:(input_filename|split("/")|last|rtrimstr(".json")),value:.}] | from_entries' \
    "$fixture"/scripts/finite-*.json | jq 'with_entries(select(.key|endswith(".fixture")|not))' > "$stage/finite-scripts.json"
jq -n --slurpfile scripts "$stage/finite-scripts.json" '
  [inputs | (input_filename|split("/")|last|rtrimstr(".json")) as $id |
   {id:$id,script:$scripts[0][$id],stock:.}]' "$fixture"/stock/finite-*.json > "$stage/finite-stock.json"
jq -ec --slurpfile pieces "$pieces" --slurpfile transport "$stage/finite-stock.json" \
  --slurpfile auth "$fixture/fixture-auth.json" --slurpfile wrong "$fixture/fixture-early-wrong.json" \
  -f finite.jq "$fixture/fixture-input.json" > "$stage/finite-provenance.json"
jq -e 'length==17 and all(.[]; if .auth.status=="accepted" then .auth.generated_attempts>0 else .auth.generated_attempts==0 end)' \
    "$stage/finite-provenance.json" >/dev/null
test "$(wc -l < "$fixture/strict-input.check")" -eq 16
test "$(cat "$fixture/id-relabel.check")" = true
