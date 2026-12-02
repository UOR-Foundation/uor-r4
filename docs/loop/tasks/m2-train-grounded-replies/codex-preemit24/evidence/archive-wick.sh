#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "$1")
a=$(realpath -m "$2")
prev="$(dirname "$r")/20261123-codex-homeseed"
bash "$prev/analysis/archive-wick.sh" "$r" "$a"
(cd "$a/verify/grade/results" && sha256sum --strict --quiet -c READBACK.sha256)
(cd "$a/verify/capture" && sha256sum --strict --quiet -c WITNESSES.sha256)
cmp "$a/verify/writer/target/release/direct-retry-writer" "$r/writer/target/release/direct-retry-writer"
echo 'Extracted grade arrays, both authentic witness packets, stock transcripts and stderr, and dispatched executable verified.'
