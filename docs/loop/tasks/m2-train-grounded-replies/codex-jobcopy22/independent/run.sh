#!/usr/bin/env bash
set -euo pipefail
run=$(realpath "${1:?run directory}")
recipes=$(cd "$(dirname "$0")" && pwd)
mode=${2:-fresh}
out=$(realpath -m "${3:-$run/independent}")
mkdir -p "$out"
test ! -e "$out/independent.sha256"
cd "$run"
prior=results/prior
advance=results/advance
copy=results/persistent
historical=false
case "$mode" in
  fresh) calibration=writer/calibration ;;
  historical) prior=$advance; copy=$advance; historical=true ;;
  calibration)
    calibration=$(realpath "${4:?candidate calibration directory}")
    prior=$advance
    advance="$calibration/advance"
    copy="$calibration/persistent"
    ;;
  *) exit 2 ;;
esac
test "$(wc -l < results/raw.sha256)" -eq 6
for state in nothing home; do
  for file in "$prior-$state.json" "$advance-$state.json" "$copy-$state.json"; do
    if [[ "$file" == results/* ]]; then
      awk -v target="${file#results/}" '$2==target {n++} END {exit n!=1}' results/raw.sha256
    fi
  done
done
(cd results && sha256sum -c raw.sha256 inputs.sha256) > "$out/seals.txt"
(cd capture && sha256sum -c PRESEAL.sha256 CAPTURE.sha256 QUESTION.sha256 git-novelty.sha256) >> "$out/seals.txt"
(cd audit && sha256sum -c FIT.sha256) >> "$out/seals.txt"
extra=()
if [[ "$mode" != historical ]]; then
  (cd "$calibration" && sha256sum -c calibration.sha256 inputs.sha256) >> "$out/seals.txt"
  for state in nothing home; do
    jq -e --slurpfile prior "$calibration/off-predecessor-$state.json" \
      --slurpfile persistent "$calibration/off-persistent-$state.json" '
        length==1 and .==$persistent[0] and
        (map(del(.baseline.passes[].job_copy))==$prior[0]) and
        all(.[].baseline.passes[]; (.steps|length)>0 and .job_copy==null and .job_advance.event==null)
      ' "$calibration/off-advance-$state.json" > "$out/$state.off-boundary.check"
    extra+=("$state.off-boundary.check")
  done
fi
for state in nothing home; do
  jq -e --argjson historical "$historical" \
     --slurpfile gold capture/reference-final.json \
     --slurpfile spans capture/terminal-role-spans.json \
     --slurpfile sources capture/source-spans.json \
     --slurpfile openers capture/expected-first-assistant-openers.json \
     --slurpfile writer capture/home-writer-input.json \
     --slurpfile prior "$prior-$state.json" \
     --slurpfile persistent "$copy-$state.json" \
     -f "$recipes/readback.jq" "$advance-$state.json" \
     > "$out/$state.json" 2> "$out/$state.validation.log"
done
jq -es -f "$recipes/counts.jq" "$out"/{nothing,home}.json > "$out/counts.json"
jq -es -f "$recipes/witnesses.jq" "$out"/{nothing,home}.json > "$out/witnesses.json"
jq -e --slurpfile witnesses "$out/witnesses.json" -f "$recipes/summary.jq" "$out/counts.json" > "$out/summary.json"
(
  cd "$out"
  sha256sum "$recipes"/{run.sh,readback.jq,counts.jq,witnesses.jq,summary.jq,SOURCE.md} \
    seals.txt nothing.validation.log home.validation.log nothing.json home.json counts.json witnesses.json summary.json \
    "${extra[@]}" > independent.sha256
)
