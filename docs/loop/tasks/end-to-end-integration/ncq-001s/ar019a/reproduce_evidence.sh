#!/usr/bin/env bash
# AR-019a saved-only original native metrology audit, no model weights.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")" && pwd)"
SCRATCH="$(mktemp -d "${TMPDIR:-/tmp}/ar019a-audit.XXXXXXXX")"
trap 'rm -rf -- "$SCRATCH"' EXIT
python3 "$ROOT/split_trace.py" join \
  "$ROOT/evidence/trace-parts" "$SCRATCH/original-native.jsonl.gz"
python3 "$ROOT/verify.py" \
  "$ROOT/../ar018b/evidence/corpus-manifest.json" \
  "$ROOT/evidence/manifest.json" \
  "$SCRATCH/original-native.jsonl.gz" \
  "$ROOT/evidence/metrology.jsonl"
echo "AR019a source and metric audit PASS; no model weights loaded"
