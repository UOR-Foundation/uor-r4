#!/usr/bin/env bash
set -euo pipefail
umask 077
[[ "$(hostname -s)" == wick && "$#" == 1 ]] || { echo 'usage on Wick: run-wick.sh NEW_PRIVATE_STAGE' >&2; exit 2; }
unit="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd -P)"
out="$1"
[[ "$out" == /mnt/plexpool/uor-r4-corpus/runs/* && "$(realpath -m -- "$out")" == "$out" ]] || exit 2
root=/mnt/plexpool/uor-r4-corpus/runs
natural="$root/codex-4411-natural-credit.nbwttXcj"
train="$root/codex-4411-recurrent.zh5StPOb/train-v1"
source="$root/codex-4411-supply.ZvBSyBP4/TRAIN-SEALED-v1/train.jsonl"
tokenizer="$root/codex-4395-full-reply.BU5MmM4b/dispatch/inputs/tokenizer.json"
mkdir -m 700 -- "$out"
export CARGO_TARGET_DIR="$out/target"
cargo run --release --offline --locked --manifest-path "$unit/Cargo.toml" -- \
  "$tokenizer" "$natural/reconcile-readers-v2/aggregate.json" \
  "$natural/run-v4/census/private-candidates.jsonl" "$source" "$train/projection.json" "$out/packet"
(
  cd "$out/packet"
  sha256sum -c SEALED
  sha256sum -c members.sha256
)
