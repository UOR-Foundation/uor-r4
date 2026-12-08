#!/usr/bin/env bash
# AR-018b public-source arithmetic audit. Does not load checkpoint or train model.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")" && pwd)"
SCRATCH="$(mktemp -d /tmp/ar018b-verify.XXXXXXXX)"
trap 'rm -rf -- "$SCRATCH"' EXIT
mkdir -p "$SCRATCH/corpus"
for id in 11 84 98 345 1342 1661 1952 2701; do
  curl -fsSL --retry 2 --max-time 50 \
    "https://www.gutenberg.org/cache/epub/$id/pg$id.txt" \
    -o "$SCRATCH/corpus/$id.txt"
done
python3 "$ROOT/split_trace.py" join \
  "$ROOT/evidence/trace-parts" "$SCRATCH/native-all.jsonl.gz"
python3 "$ROOT/verify.py" \
  "$ROOT/evidence/corpus-manifest.json" \
  "$SCRATCH/native-all.jsonl.gz" \
  "$ROOT/evidence/metrology-native.jsonl" \
  "$SCRATCH/corpus"
echo "AR018b independent saved-data audit PASS; original checkpoint not required"
