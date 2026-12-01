#!/usr/bin/env bash
# [codex] Cold-load the three released artifacts, then join separately sealed labels.
set -euo pipefail
umask 077
w=$1
old=$2
out=$3
pin=$4
cd "$out"
go="$out/eval-go.json"
printf '%s  %s\n' "$pin" "$go" | sha256sum --strict --check -
source "$out/paths"
client="$w/client-target/release/v4-determinate-client"
printf '%s  %s\n' "$(jq -er .client_sha256 "$go")" "$client" | sha256sum --strict --check -
project="$w/panel/client/projection.jsonl"
tok="$prior/dispatch/inputs/tokenizer.json"
cu="$prior/dispatch/inputs/ordinary.sm89.cubin"
args=("$go" "$pin" "$project" "$tok")
export CUDA_VISIBLE_DEVICES=GPU-7c813ad0-2151-bb1d-5efb-a3340b9a6a41 CUDA_DISABLE_JIT=1 CUDA_DISABLE_PTX_JIT=1
unset CUDA_FORCE_PTX_JIT CUDA_FORCE_JIT
exec 9>/tmp/uor-r4-wick-gpu0.lock
flock -n 9
test -z "$(nvidia-smi --query-compute-apps=pid --format=csv,noheader)"
(cd "$w/fit" && sha256sum --quiet --strict -c members.sha256)
mkdir ordinary physical
"$client" preflight "${args[@]}"
for arm in frozen true exchanged; do
  ck="$w/fit/$arm/model.uorbfy04"
  (cd "$w/fit/$arm" && sha256sum --quiet --strict -c members.sha256)
  "$client" ordinary "${args[@]}" "$stock" "$arm" "$ck" "$old/client/canonical.manifest.json" "$out/ordinary/$arm" >"ordinary-$arm.log" 2>&1 &
  host_pid=$!
  "$client" physical "${args[@]}" "$arm" "$ck" "$cu" "$out/physical/$arm"
  wait "$host_pid"
  echo "[codex] captured $arm"
done
"$client" parity "${args[@]}" "$out/ordinary" "$out/physical" "$out/parity.json"
find ordinary physical -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > captures.sha256
sha256sum --strict --quiet -c captures.sha256
"$client" grade "${args[@]}" "$w/panel/truth.jsonl" 31668f0d00cde23891d0344d1202e34525c1a44bb9ac07cf74187fc200c11741 "$out/ordinary" "$out/physical" "$out/grade.json"
sha256sum grade.json parity.json captures.sha256
