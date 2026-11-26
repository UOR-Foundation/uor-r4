#!/usr/bin/env bash
# Redirection and writer preflight using the previously demonstrated adversarial pair.
set -euo pipefail
study=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-bound-instruction-state
source "$study/panel-input/predecessor-paths.sh"
frozen_panel=$(realpath "${1:?sealed panel}")
binary=$(realpath "${2:?fixed ordinary binary}")
out=$(realpath -m "${3:?new preflight directory}")
on_wick
test ! -e "$out"
mkdir "$out"
ids=(e74b0d7b73b13469a5a4921314843b484f0d7c13f503375e36289b309b969f7f ce3cc2d0d2008d5110029f1ea2cd573f47ba3a9dc0031b951de3c5501574e7fc)
for id in "${ids[@]}"; do
    fold=$(awk -v key="$id" '$2==key {print $1}' "$frozen_panel/dev/jobs.tsv")
    [[ $fold =~ ^[0-7]$ ]]
    model="$root/relation-models-v1/matched/fold-$fold/ordered-all.d11"
    for arm in native correct scope-swap role-swap pending-swap invalid; do
        extra=()
        if [[ $arm != native ]]; then extra+=(--instruction-state-file "$frozen_panel/dev/states/$arm/$id.json"); fi
        "$binary" --discrete "$model" --tokenizer "$codec" --protocol 2 --max-tokens 48 \
            --script "$frozen_panel/dev/scripts/$id.json" --question-reader-trace "${extra[@]}" \
            > "$out/$id-$arm.json"
        jq -c --arg id "$id" '{id:$id,exit:0,record:.}' "$out/$id-$arm.json" >> "$out/$arm.jsonl"
    done
done
printf '%s\n' "$model" > "$out/model"
sha256sum "$binary" "$model" "$codec" "$frozen_panel/SHA256SUMS" "$0" > "$out/inputs.sha256"
(cd "$out" && sha256sum *.json *.jsonl model inputs.sha256 > SHA256SUMS)
