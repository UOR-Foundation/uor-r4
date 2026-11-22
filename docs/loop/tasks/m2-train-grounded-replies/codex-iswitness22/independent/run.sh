#!/usr/bin/env bash
set -euo pipefail
shopt -s nullglob
run=$(realpath "${1:?sealed experiment root}")
raw=$(realpath "${2:?sealed raw directory}")
out=$(realpath -m "${3:?new output directory}")
phase=${4:?historical or fresh}
recipes=$(cd "$(dirname "$0")" && pwd)
mkdir "$out"
(
  cd "$out"
  test -s "$run/capture/CAPTURE.sha256"
  (cd "$run/capture" && sha256sum -c CAPTURE.sha256 && sha256sum -c QUESTION.sha256) > capture.check
  (cd "$raw" && sha256sum -c raw.sha256) > raw.check
  for state in nothing home; do
    modes=(prior)
    if [[ $phase == fresh || $phase == calibration ]]; then
      modes+=(baseline authenticated wrong)
    elif [[ $phase != historical ]]; then
      exit 2
    fi
    for mode in "${modes[@]}"; do
      file="$raw/$mode-$state.json"
      if [[ $phase == historical ]]; then file="$raw/persistent-$state.json"; fi
      jq -e --arg mode "$mode" --slurpfile gold "$run/capture/reference-final.json" \
        --slurpfile writer "$run/capture/home-writer-input.json" \
        -f "$recipes/readback.jq" "$file" > "$mode-$state.json"
    done
    if (( ${#modes[@]} > 1 )); then
      jq -cS 'sort_by(.id)' "$raw/prior-$state.json" | sha256sum | cut -d ' ' -f1 > "prior-$state.parity"
      jq -cS 'del(.[].baseline.passes[].is_witness)|sort_by(.id)' "$raw/baseline-$state.json" |
        sha256sum | cut -d ' ' -f1 > "baseline-$state.parity"
      cmp "prior-$state.parity" "baseline-$state.parity"
      for mode in "${modes[@]}"; do
        jq -cS 'sort_by(.id)[]|{id,prompt,form_route:.baseline.form_route,
            first:(.baseline.passes[0]|del(.is_witness,.discarded,.unresolved_missed,.miss_events[].resolution))}' \
            "$raw/$mode-$state.json" | sha256sum | cut -d ' ' -f1 > "$mode-$state.first"
        cmp "prior-$state.first" "$mode-$state.first"
        jq -cS --slurpfile receipt "$mode-$state.json" '
          ([$receipt[0][]|select(.retry)|{key:.id,value:true}]|from_entries) as $ids |
          sort_by(.id)[]|select($ids[.id])|
          {id,second:(.baseline.passes[1]|del(.is_witness,.unresolved_missed,.miss_events[].resolution))}' \
            "$raw/$mode-$state.json" | sha256sum | cut -d ' ' -f1 > "$mode-$state.second"
        jq -cS --slurpfile receipt "$mode-$state.json" '
          ([$receipt[0][]|select(.retry)|{key:.id,value:true}]|from_entries) as $ids |
          sort_by(.id)[]|select($ids[.id])|
          {id,second:(.baseline.passes[1]|del(.is_witness,.unresolved_missed,.miss_events[].resolution))}' \
            "$raw/prior-$state.json" | sha256sum | cut -d ' ' -f1 > "$mode-$state.second-reference"
        cmp "$mode-$state.second" "$mode-$state.second-reference"
      done
    fi
  done
  for mode in "${modes[@]}"; do
    jq -se '
      [(.[0][]|. + {state:"nothing",matched:(.intent=="stop")}),
       (.[1][]|. + {state:"home",matched:(.intent=="continue")})]' "$mode-nothing.json" "$mode-home.json" |
      jq -e -f "$recipes/counts.jq" > "$mode-counts.json"
  done
  sha256sum "$recipes/"{readback.jq,counts.jq,run.sh} *.check ./*.json ./*.parity ./*.first ./*.second ./*.second-reference |
    sed -E '/ \.[\/][*]/d' > AUDIT.sha256
  sha256sum -c AUDIT.sha256 >/dev/null
)
