#!/usr/bin/env bash
# Write the sha256 of everything a run depends on into its output directory, so any two runs can be
# compared against each other by hex and not by name, date, or memory.
#
#   scripts/run-identity.sh <out-dir> [extra key=value ...]
set -euo pipefail
out=${1:?usage: run-identity.sh <out-dir> [key=value ...]}
shift || true
cd "$(dirname "$0")/.."
bin=./local/probe-target/release/train-in-space
D=/mnt/plexpool/uor-r4-corpus
{
    echo "written $(date -u +%FT%TZ)"
    echo "git_head $(git rev-parse HEAD)"
    echo "git_dirty $(git status --porcelain | wc -l)"
    echo "binary_sha256 $(sha256sum "$bin" | cut -d' ' -f1)"
    echo "tokenizer_sha256 $(sha256sum "$D/runs/20261122-slot-name/tokenizer-8k.json" | cut -d' ' -f1)"
    echo "corpus_tokens_sha256 $(sha256sum "$D/tokens-8k-reasoning/tokens.u16" | cut -d' ' -f1)"
    echo "corpus_mask_sha256 $(sha256sum "$D/tokens-8k-reasoning/response_mask.u8" | cut -d' ' -f1)"
    echo "dev_tokens_sha256 $(sha256sum "$D/tokens-8k-clean-2026-11-17/tokens.u16" | cut -d' ' -f1)"
    echo "dev_mask_sha256 $(sha256sum "$D/tokens-8k-clean-2026-11-17/response_mask.u8" | cut -d' ' -f1)"
    for kv in "$@"; do echo "$kv"; done
} > "$out/RUN-IDENTITY.txt"
cat "$out/RUN-IDENTITY.txt"
