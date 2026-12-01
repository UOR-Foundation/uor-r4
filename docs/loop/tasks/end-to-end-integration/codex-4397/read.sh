#!/usr/bin/env bash
# [codex] Blind physical prediction on captured states, then join the sealed challenge labels.
set -euo pipefail
umask 077
w=$1
r=$2
out=$3
mode=$4
cd "$out"
sha() { sha256sum "$1" | cut -d' ' -f1; }
driver="$out/v4-geometric-reader"
cu="$out/reader.cubin"
capture="$r/capture.sha256"
manifest="$out/$mode.sha256"
test "$(sha "$manifest")" = "$5"
sha256sum --quiet --strict --check "$manifest"
(cd "$r" && sha256sum --quiet --strict --check "$capture")
export CUDA_VISIBLE_DEVICES=GPU-7c813ad0-2151-bb1d-5efb-a3340b9a6a41 CUDA_DISABLE_PTX_JIT=1 CUDA_DISABLE_JIT=1
unset CUDA_FORCE_JIT CUDA_FORCE_PTX_JIT
case "$mode" in
planted|blind)
  exec 9>/tmp/uor-r4-wick-gpu0.lock
  flock -n 9
  test -z "$(nvidia-smi --id="$CUDA_VISIBLE_DEVICES" --query-compute-apps=pid --format=csv,noheader)"
  ;;
grade) sha256sum --strict --quiet -c blind-outputs.sha256 ;;
*) exit 2 ;;
esac
if test "$mode" = planted; then
  "$driver" planted "$cu" "$(sha "$cu")" "$CUDA_VISIBLE_DEVICES" "$out/planted.json"
  exit 0
fi
for cut in requested both full; do
  cal="$r/calibration/$cut/observer.json"
  test_obs="$r/challenge/$cut/observer.json"
  labels="$w/panel/calibration/roster.jsonl"
  common=("$cal" "$(sha "$cal")" "$labels" "$(sha "$labels")" "$test_obs" "$(sha "$test_obs")")
  tape="$out/$cut.blind.json"
  if test "$mode" = blind; then
    "$driver" blind "$cut" "$cu" "$(sha "$cu")" "$CUDA_VISIBLE_DEVICES" "${common[@]}" "$tape"
  else
    held="$w/panel/challenge/roster.jsonl"
    "$driver" grade "$tape" "$(sha "$tape")" "${common[@]}" "$held" "$(sha "$held")" "$out/$cut.grade.json"
    for split in calibration challenge; do
      go="$r/go/$split-$cut.json"
      "$out/v4-boundary-grade" "$go" "$(sha "$go")" "$w/panel/$split/roster.jsonl" "$r/$split/$cut" "$out/$split-$cut.native.json"
    done
  fi
done
if test "$mode" = blind; then
  sha256sum *.blind.json > blind-outputs.sha256
fi
