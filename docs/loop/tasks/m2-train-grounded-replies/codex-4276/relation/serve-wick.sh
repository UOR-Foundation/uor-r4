#!/usr/bin/env bash
set -euo pipefail
source "${1:?registered fixed-window paths.sh}"
build=$(realpath "${2:?dedicated relation build}")
models=$(realpath "${3:?fitted relation artifacts}")
destination=$(realpath -m "${4:?new output directory}")
arm=${5:?matched or displaced}
cohort=${6:?dev or regress}
on_wick
verify_chain
case "$destination" in "$root"/relation-ordinary-*) ;; *) exit 2 ;; esac
case "$arm" in matched|displaced) ;; *) exit 2 ;; esac
case "$cohort" in
    dev) folds=(0 1 2 3 4 5 6 7) ;;
    regress) folds=(8) ;;
    *) exit 2 ;;
esac
(cd "$models" && sha256sum --strict --quiet -c models.sha256)
client="$build/target/release/uor-chat"
client_sha=$(digest "$client")
mkdir -p "$destination/$arm"
out="$destination/$arm/$cohort"
mkdir "$out"
date -u +%FT%T.%NZ > "$out/start.utc"
sha256sum "$0" "$client" "$codec" "$models/models.sha256" \
    "$recipe/capture-wick.sh" "$recipe/grade-wick.sh" "$recipe/grade.jq" "$recipe/raw.jq" > "$out/inputs.sha256"
for fold in "${folds[@]}"; do
    capture="$out/fold-$fold"
    frozen_panel="$panel/fold-$fold"
    label=held
    count=64
    if [[ $fold == 8 ]]; then
        frozen_panel=$frozen
        label=regress
        count=16
    fi
    model="$models/$arm/fold-$fold/ordered-all.d11"
    mkdir "$capture"
    /usr/bin/time -f 'wall_s=%e user_s=%U system_s=%S peak_rss_kib=%M' -o "$capture/client.time" \
        bash "$recipe/capture-wick.sh" "$frozen_panel" "$label" "$client" "$model" "$codec" "$capture/raw"
    bash "$recipe/grade-wick.sh" "$frozen_panel" "$label" "$capture/raw" "$capture/grade"
    date -u +%FT%T.%NZ > "$capture/complete.utc"
    sha256sum "$frozen_panel/$label/reference.json" "$capture/raw/raw.sha256" "$capture/grade/grade.sha256" > "$capture/readback.sha256"
    verify_capture "$capture" "$model" "$frozen_panel/$label" "$count"
done
expected=16
[[ $cohort != dev ]] || expected=512
jq -se --argjson expected "$expected" 'add|select(length==$expected and (map(.id)|unique|length)==$expected)' \
    "$out"/fold-*/grade/rows.json > "$out/rows.json"
date -u +%FT%T.%NZ > "$out/complete.utc"
(cd "$out" && sha256sum rows.json inputs.sha256 fold-*/{readback.sha256,client.time} > lane.sha256)
