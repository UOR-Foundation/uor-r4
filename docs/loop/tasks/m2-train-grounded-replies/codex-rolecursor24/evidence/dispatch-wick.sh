#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?Wick root}"); out=$(realpath -m "${2:?new raw output directory}"); seal=${3:?detached SHA of FIT manifest}
p="$r/panel/frozen"; bin="$r/build/target/release/uor-chat"; recipe="$r/panel/recipe/run-wick.sh"
(cd "$r/evidence" && echo "$seal  FIT.sha256" |sha256sum --strict --quiet -c - && sha256sum --strict --quiet -c FIT.sha256)
(cd "$r/build/source" && sha256sum --strict --quiet -c "$r/evidence/source.sha256")
mkdir "$out"; cd "$out"
run_one() {
  local setname=$1 arm=$2
  shift 2
  local raw="$out/$setname-$arm"
  bash "$recipe" "$p" "$setname" "$bin" "$raw" "$@"
  cmp "$raw/ablation.txt" <(printf '%s\n' "$bin" --question-reader-pair-agreement "$@")
  (cd "$raw" && sha256sum --strict --quiet -c raw.sha256 runtime.sha256)
}
date -u +%FT%T.%NZ > start.utc
for setname in roles long regress; do
  run_one "$setname" baseline & left=$!
  run_one "$setname" role --question-reader-role & right=$!
  a=0; b=0; wait "$left" || a=$?; wait "$right" || b=$?; test "$a" = 0 && test "$b" = 0 || exit 1
  run_one "$setname" cursor --question-reader-cursor & left=$!
  run_one "$setname" combined --question-reader-role --question-reader-cursor & right=$!
  a=0; b=0; wait "$left" || a=$?; wait "$right" || b=$?; test "$a" = 0 && test "$b" = 0 || exit 1
done
sha256sum */{raw.sha256,runtime.sha256,ablation.txt} > streams.sha256
test "$(wc -l < streams.sha256)" -eq 36
date -u +%FT%T.%NZ > end.utc
