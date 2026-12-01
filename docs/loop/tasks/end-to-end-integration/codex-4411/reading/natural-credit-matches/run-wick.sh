#!/usr/bin/env bash
set -euo pipefail
umask 077
[[ "$(hostname -s)" == wick && "$#" == 1 ]] || { echo 'usage on Wick: run-wick.sh NEW_WICK_OUTPUT' >&2; exit 2; }
unit="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)"
output="$1"
[[ "$output" == /mnt/plexpool/uor-r4-corpus/runs/* && "$(realpath -m -- "$output")" == "$output" ]] || exit 2
source=/mnt/plexpool/uor-r4-corpus/runs/20261127-codex-whole-turn-census/supply-inputs/squad-train-v2.0.json
tokenizer=/mnt/plexpool/uor-r4-corpus/runs/codex-4395-full-reply.BU5MmM4b/dispatch/inputs/tokenizer.json
released=/mnt/plexpool/uor-r4-corpus/runs/codex-4411-supply.ZvBSyBP4/TRAIN-SEALED-v1/train.jsonl
printf '%s  %s\n' \
  68dcfbb971bd3e96d5b46c7177b16c1a4e7d4bdef19fb204502738552dede002 "$source" \
  a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377 "$tokenizer" \
  b64ccfdf68a2440b86908b7f6de7fa2218f953a5a5f61a1f1669fb59f80254a0 "$released" | sha256sum -c --quiet
mkdir -m 700 -- "$output"
# Whitelist comes only from the released tape. No unrelated article payload is
# projected, traversed by the census executable, or retained in its outputs.
jq -ce --slurpfile released "$released" '
  ($released | map(.article) | unique) as $ids
  | {data: [.data[] | select(.title as $title | $ids | index($title))]}
  | select([.data[].title] | sort == $ids)
' "$source" > "$output/projected-source.json"
export CARGO_TARGET_DIR="$output/target"
cargo run --offline --locked --release --manifest-path "$unit/Cargo.toml" -- \
  "$output/projected-source.json" "$released" "$tokenizer" "$output/census"
(
  cd "$output"
  sha256sum projected-source.json census/aggregate.json census/private-candidates.jsonl > members.sha256
  sha256sum -c --quiet members.sha256
)
