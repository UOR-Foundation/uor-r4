#!/usr/bin/env bash
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
source "$here/paths-wick.sh"
on_wick
export LC_ALL=C
export CARGO_TARGET_DIR="$held/target"
binary="$CARGO_TARGET_DIR/release/governing-scope-held"
study="$held/primary"
mode=${1:?prepare, stock, bind, controls, baseline, candidate, or compare}
version=${2:?positive integer result version}
[[ $version =~ ^[1-9][0-9]*$ ]]
design="$study/panel-design-v1"
panel="$study/panel-v1"
mkdir -p "$study"
check_hash "$codec_sha" "$codec"

require_design() {
    local design_sha=$1
    [[ $design_sha =~ ^[0-9a-f]{64}$ ]]
    check_hash "$design_sha" "$design/SHA256SUMS"
    verify_seal "$design"
}

require_panel() {
    local panel_sha=$1
    [[ $panel_sha =~ ^[0-9a-f]{64}$ ]]
    check_hash "$panel_sha" "$panel/SHA256SUMS"
    verify_seal "$panel"
}

record_plans() {
    local plan=$1
    shift
    (
        set -o noclobber
        printf '%s\n' "$@" > "$plan"
    )
}

case "$mode" in
prepare)
    design="$study/panel-design-v$version"
    test ! -e "$design"
    cargo build --release --locked --offline --manifest-path "$here/Cargo.toml"
    mkdir "$design"
    "$binary" prepare "$codec" "$design/fresh" | tee "$design/fixture.txt"
    jq -e '
      . as $rows |
      group_by([.family,.fact]) | map({family:.[0].family,fact:.[0].fact,rows:length}) |
      if length==8 and all(.[];.rows==32) then
        {cells:.,rows:($rows|length),take:([$rows[]|select(.admission=="take")]|length),
         defer:([$rows[]|select(.admission=="defer")]|length),
         matched_polarity_pairs:([$rows|group_by(.admission_pair)[]|
           select((map(.admission)|sort)==["defer","take"])]|length),
         matched_wording_cells:([$rows|group_by([.fact,.cell])[]|select(length==4)]|length)}
      else error("wrong factorial enrollment") end' "$design/fresh/reference.json" > "$design/enrollment.json"
    jq -e '.rows==256 and .take==128 and .defer==128 and
        .matched_polarity_pairs==128 and .matched_wording_cells==64' "$design/enrollment.json" >/dev/null
    crate_root=$(realpath "$here/../../../../../../crates")
    sha256sum "$here/"{Cargo.toml,Cargo.lock,run-wick.sh,paths-wick.sh,capture-wick.sh,grade-wick.sh,src/main.rs} \
        "$crate_root/uor-r4-integer/src/role_action/instruction/learned/query.rs" \
        "$binary" "$codec" > "$design/authority.sha256"
    seal "$design"
    sha256sum "$design/"{SHA256SUMS,fresh/reference.json}
    ;;
stock)
    require_design "${3:?FIT-pinned design seal sha256}"
    plan="$study/plan-stock-v$version.tsv"
    record_plans "$plan" "$(printf 'stock\tfresh\t%s' "$stock_model")"
    bash "$here/capture-wick.sh" "$client" "$design" "$plan" "$study/capture-stock-v$version"
    sha256sum "$study/capture-stock-v$version/SHA256SUMS"
    ;;
bind)
    require_design "${3:?FIT-pinned design seal sha256}"
    capture=$(realpath "${4:?sealed stock capture}")
    panel="$study/panel-v$version"
    [[ $capture == "$study"/capture-stock-v* && ! -e $panel ]]
    verify_seal "$capture"
    test "$(cat "$capture/stock/fresh/processes.ok")" = true
    check_hash "$history_sha" "$history/SHA256SUMS"
    (cd "$history" && awk '$2 ~ /^\.\/regress\// {print}' SHA256SUMS | sha256sum --strict --quiet -c -)
    check_hash "$parent_sha" "$stock_model"
    check_hash "$client_sha" "$client"
    grep -Fqx "$parent_sha  $stock_model" "$capture/artifacts.sha256"
    grep -Fqx "$client_sha  $client" "$capture/dispatch.sha256"
    grep -Fqx "$(digest "$design/SHA256SUMS")  $design/SHA256SUMS" "$capture/dispatch.sha256"
    grep -Fqx "$(digest "$binary")  $binary" "$design/authority.sha256"
    mkdir "$panel"
    cp -a "$history/regress" "$panel/"
    test "$(wc -l < "$panel/regress/jobs.tsv")" -eq 16
    jq -se . "$capture/stock/fresh/rows.jsonl" > "$panel/fresh-stock.json"
    "$binary" bind "$design/fresh/reference.json" "$panel/fresh-stock.json" "$panel/fresh"
    cmp "$design/fresh/ids.txt" "$panel/fresh/ids.txt"
    cmp "$design/fresh/jobs.tsv" "$panel/fresh/jobs.tsv"
    diff -qr "$design/fresh/scripts" "$panel/fresh/scripts"
    jq -e --slurpfile designed "$design/fresh/reference.json" '
        map(del(.stock))==$designed[0]' "$panel/fresh/reference.json" >/dev/null
    mkdir "$panel/fresh/states/scope-swap"
    while read -r id; do
        jq -ce '.affirmed as $original | .affirmed=.excluded | .excluded=$original' \
            "$panel/fresh/states/correct/$id.json" > "$panel/fresh/states/scope-swap/$id.json"
    done < "$panel/fresh/ids.txt"
    sha256sum "$0" "$binary" "$design/SHA256SUMS" "$history/SHA256SUMS" "$capture/SHA256SUMS" > "$panel/authority.sha256"
    seal "$panel"
    sha256sum "$panel/"{SHA256SUMS,fresh/reference.json}
    ;;
controls|baseline|candidate)
    require_panel "${3:?FIT-pinned bound-panel seal sha256}"
    models="$baseline"
    if [[ $mode == candidate ]]; then
        models=$(realpath "${4:?sealed external model directory}")
        check_hash "${5:?fitted models.sha256 digest}" "$models/models.sha256"
        [[ $models != "$baseline" ]]
    fi
    plan="$study/plan-$mode-v$version.tsv"
    capture="$study/capture-$mode-v$version"
    grade="$study/grade-$mode-v$version"
    if [[ $mode == controls ]]; then
        record_plans "$plan" "$(printf 'correct\tfresh\t%s' "$models")" \
            "$(printf 'scope-swap\tfresh\t%s' "$models")"
    else
        record_plans "$plan" "$(printf '%s\tfresh\t%s' "$mode" "$models")" \
            "$(printf '%s\tregress\t%s' "$mode" "$models")"
    fi
    bash "$here/capture-wick.sh" "$ordinary_client" "$panel" "$plan" "$capture"
    bash "$here/grade-wick.sh" "$panel" "$capture" "$grade"
    sha256sum "$capture/SHA256SUMS" "$grade/SHA256SUMS"
    if [[ $mode == controls ]]; then
        audit="$study/control-audit-v$version"
        check_hash 056f14176db5e41af8fd20c86aed72589ee6711e14cb7bddd76c810755481db3 "$methods/audit-controls.jq"
        mkdir "$audit"
        jq -ne --slurpfile correct "$grade/correct/fresh.json" \
            --slurpfile swapped "$grade/scope-swap/fresh.json" \
            -f "$methods/audit-controls.jq" > "$audit/summary.json"
        sha256sum "$methods/audit-controls.jq" "$grade/SHA256SUMS" > "$audit/inputs.sha256"
        seal "$audit"
        jq '{correct:(.correct|del(.direction_failures)),swap:(.swap|del(.direction_failures)),pairs}' "$audit/summary.json"
        sha256sum "$audit/SHA256SUMS"
        jq -e '.pairs=={rows:256,both_act:256,flipped:256,held_action_fields:256,history_equal:256}' "$audit/summary.json" >/dev/null
    fi
    ;;
compare)
    require_panel "${3:?FIT-pinned bound-panel seal sha256}"
    old=$(realpath "${4:?sealed baseline grade}")
    new=$(realpath "${5:?sealed candidate grade}")
    out="$study/comparison-v$version"
    check_hash 15e529824acf7f81ce3cb5561eccf6e1a5e17bf574f3a2a59d34851cc4bdd63f "$methods/compare.jq"
    for grade in "$old" "$new"; do
        verify_seal "$grade"
        grep -Fqx "$(digest "$panel/SHA256SUMS")  $panel/SHA256SUMS" "$grade/inputs.sha256"
    done
    mkdir "$out"
    for cohort in fresh regress; do
        if [[ $cohort == fresh ]]; then n=256; else n=16; fi
        jq -ne --arg cohort "$cohort" --argjson expected "$n" \
            --slurpfile baseline "$old/baseline/$cohort.json" \
            --slurpfile candidate "$new/candidate/$cohort.json" \
            -f "$methods/compare.jq" > "$out/$cohort.json"
    done
    sha256sum "$0" "$methods/compare.jq" "$old/SHA256SUMS" "$new/SHA256SUMS" "$panel/SHA256SUMS" > "$out/inputs.sha256"
    seal "$out"
    sha256sum "$out/SHA256SUMS"
    ;;
*) exit 64 ;;
esac
