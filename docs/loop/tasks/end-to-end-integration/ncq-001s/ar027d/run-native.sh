#!/usr/bin/env bash
set -Eeuo pipefail
if [ "$#" -ne 2 ]; then
  echo "usage: $0 /absolute/path/frozen.uorbfy04 /absolute/path/pinned-tokenizer.json" >&2
  exit 64
fi
MODEL=$1
TOKENIZER=$2
[ -f "$MODEL" ] && [ -f "$TOKENIZER" ]
expected_model=672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e
expected_tokenizer=a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377
[ "$(sha256sum "$MODEL" | awk '{print $1}')" = "$expected_model" ] || { echo "frozen model SHA mismatch" >&2; exit 65; }
[ "$(sha256sum "$TOKENIZER" | awk '{print $1}')" = "$expected_tokenizer" ] || { echo "frozen tokenizer SHA mismatch" >&2; exit 65; }
ROOT=$(cd "$(dirname "$0")" && pwd)
source /mnt/nvme2tb/r4-research/env.sh
OUT=/mnt/nvme2tb/r4-research/run-logs
mkdir -p "$OUT"
# Pass an immutable, explicit RUN_LABEL to avoid overwriting prior runs.
: "${RUN_LABEL:?set RUN_LABEL to a unique immutable run identifier}"
case "$RUN_LABEL" in *[!a-zA-Z0-9_.-]*|'') echo "invalid RUN_LABEL" >&2; exit 64;; esac
[ ! -e "$OUT/$RUN_LABEL.jsonl" ] || { echo "run label already exists" >&2; exit 73; }
cargo run --release --offline --jobs 2 --manifest-path "$ROOT/Cargo.toml" -- "$MODEL" "$TOKENIZER" > "$OUT/$RUN_LABEL.jsonl" 2> "$OUT/$RUN_LABEL.stderr"
sha256sum "$OUT/$RUN_LABEL.jsonl" "$OUT/$RUN_LABEL.stderr" > "$OUT/$RUN_LABEL.sha256"
cp -n "$OUT/$RUN_LABEL.jsonl" "$OUT/$RUN_LABEL.stderr" "$OUT/$RUN_LABEL.sha256" /mnt/plexpool/uor-r4-corpus/ncq-ar-scratch/
echo "Native evidence preserved: $OUT/$RUN_LABEL.jsonl"
