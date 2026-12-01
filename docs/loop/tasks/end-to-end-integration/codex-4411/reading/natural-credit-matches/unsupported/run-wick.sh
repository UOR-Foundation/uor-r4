#!/usr/bin/env bash
set -euo pipefail
umask 077
[[ "$(hostname -s)" == wick && "$#" == 1 ]] || { echo 'usage on Wick: run-wick.sh NEW_DIRECTORY' >&2; exit 2; }
unit="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)"
root=/mnt/plexpool/uor-r4-corpus/runs/codex-4411-natural-credit.nbwttXcj
out="$1"
[[ "$out" == "$root"/unsupported-* && "$(realpath -m -- "$out")" == "$out" ]] || exit 2
sha(){ sha256sum -- "$1" | cut -d' ' -f1; }
[[ "$(sha "$root/run-v4/members.sha256")" == c9e4029d7482c2a2da1a6e5f18954d68b58c9f1bf4a08a2b19f2483b04798877 ]]
[[ "$(sha "$root/reconcile-readers-v2/members.sha256")" == 1657a86ac06e25f6394c198c7045121ce5295e00371c6643069be2dcfdafa2e3 ]]
(cd "$root/run-v4"; awk '$NF=="projected-source.json" || $NF=="census/private-candidates.jsonl"' members.sha256 | sha256sum --strict -c --quiet)
(cd "$root"; awk '$NF=="reconcile-readers-v2/aggregate.json"' reconcile-readers-v2/members.sha256 | sha256sum --strict -c --quiet)
mkdir -m 700 -- "$out"
jq -n --slurpfile decision "$root/reconcile-readers-v2/aggregate.json" \
  --slurpfile candidates "$root/run-v4/census/private-candidates.jsonl" \
  --slurpfile source "$root/run-v4/projected-source.json" -f "$unit/project.jq" > "$out/selected.json"
export CARGO_TARGET_DIR="$out/target"
cargo run --quiet --offline --locked --release --manifest-path "$unit/Cargo.toml" -- "$out/selected.json" \
  /mnt/plexpool/uor-r4-corpus/runs/codex-4395-full-reply.BU5MmM4b/dispatch/inputs/tokenizer.json > "$out/site-inventory.json"
jq -f "$unit/summary.jq" "$out/site-inventory.json" > "$out/receipt.json"
(cd "$out"; sha256sum selected.json site-inventory.json receipt.json > members.sha256; sha256sum --strict -c --quiet members.sha256)
