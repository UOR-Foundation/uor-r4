#!/usr/bin/env bash
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
study=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-bound-instruction-state
source "$study/panel-input/predecessor-paths.sh"
binary=$(realpath "${1:?reader CLI}")
frozen_panel=$(realpath "${2:?sealed source panel}")
plan=$(realpath "${3:?TSV plan: arm cohort artifact-or-fold-descriptor [ids-file]}")
out=$(realpath -m "${4:?new capture directory}")
workers=${UOR_BOUND_WORKERS:-4}
on_wick
case "$workers" in 1|2|3|4) ;; *) exit 2 ;; esac
[[ $frozen_panel == "$study"/panel-v* && $out == "$study"/capture-* && ! -e $out ]]
test -x "$binary"
check_hash "$codec_sha" "$codec"
(cd "$frozen_panel" && sha256sum --strict --quiet -c SHA256SUMS)
mkdir "$out"
printf '%s\n' "$workers" > "$out/workers.txt"
date -u +%FT%T.%NZ > "$out/start.utc"
{
    lscpu | awk -F ': *' '$1=="Architecture" || $1=="CPU(s)" || $1=="Model name"'
    uname -sr
} > "$out/host.txt"
cp "$plan" "$out/plan.tsv"
# jobs: arm, cohort, fold, case ID, artifact, sidecar or "-", plain parity mode
jobs="$out/jobs.tsv"
: > "$jobs"
while IFS=$'\t' read -r arm cohort bind selected extra; do
    [[ -z ${extra:-} && -n $bind && $arm =~ ^[a-z][a-z-]+$ ]]
    case "$arm" in
        stock|native|correct|scope-swap|role-swap|pending-swap|invalid|learned|learned-scope|learned-first-role|learned-pending) ;;
        *) exit 2 ;;
    esac
    case "$cohort" in dev|regress|natural) ;; *) exit 2 ;; esac
    cohort_dir="$frozen_panel/$cohort"
    bind=$(realpath "$bind")
    mkdir -p "$out/$arm"
    mkdir "$out/$arm/$cohort"
    mkdir "$out/$arm/$cohort/"{plain,trace}
    n=0
    while IFS=$'\t' read -r fold id; do
        if [[ -n ${selected:-} ]] && ! rg -q -x -F -- "$id" "$selected"; then
            continue
        fi
        [[ $id =~ ^((prior|current)-)?[0-9a-f]{64}$ && $fold =~ ^[0-8]$ ]]
        case "$bind" in
            *.d11) model=$bind ;;
            *) model=$(realpath "$bind/fold-$fold/ordered-all.d11") ;;
        esac
        test -s "$model"
        sidecar=-
        field=-
        case "$arm:$cohort" in
            *:regress|stock:*|native:*|learned:*) ;;
            learned-*:*)
                sidecar="$frozen_panel/$cohort/states/correct/$id.json"
                field=${arm#learned-}
                field=${field//-/_}
                ;;
            *) sidecar="$frozen_panel/$cohort/states/$arm/$id.json" ;;
        esac
        if [[ $sidecar != - ]]; then test -s "$sidecar"; fi
        plain=0
        if [[ $arm == learned || $n -lt 4 ]]; then plain=1; fi
        printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$arm" "$cohort" "$fold" "$id" "$model" "$sidecar" "$field" "$plain" >> "$jobs"
        n=$((n+1))
    done < "$cohort_dir/jobs.tsv"
    test "$n" -gt 0
    if [[ -n ${selected:-} ]]; then
        test "$n" = "$(sort -u "$selected" | wc -l)"
    fi
done < "$plan"
test -s "$jobs"
cut -f5 "$jobs" | LC_ALL=C sort -u | xargs -rd '\n' sha256sum > "$out/artifacts.sha256"
: > "$out/model-manifests.txt"
while read -r digest artifact; do
    manifest_dir=$(dirname "$(dirname "$artifact")")
    if [[ -f $manifest_dir/models.sha256 ]]; then
        grep -Fqx "$digest  ${artifact#"$manifest_dir"/}" "$manifest_dir/models.sha256"
        printf '%s\n' "$manifest_dir/models.sha256" >> "$out/model-manifests.txt"
    elif [[ -f $(dirname "$manifest_dir")/models.sha256 ]]; then
        manifest_dir=$(dirname "$manifest_dir")
        grep -Fqx "$digest  ${artifact#"$manifest_dir"/}" "$manifest_dir/models.sha256"
        printf '%s\n' "$manifest_dir/models.sha256" >> "$out/model-manifests.txt"
    else
        [[ $artifact == "$stock_model" && $digest == "$parent_sha" ]]
    fi
done < "$out/artifacts.sha256"
sort -u "$out/model-manifests.txt" | xargs -rd '\n' sha256sum > "$out/model-manifests.sha256"
while read -r _ artifact; do
    printf '%s\t%s\n' "$(stat -c %s "$artifact")" "$artifact"
done < "$out/artifacts.sha256" > "$out/artifact-bytes.tsv"
sha256sum "$binary" "$codec" "$plan" "$frozen_panel/SHA256SUMS" "$0" "$here/observe-case-wick.sh" \
    "$jobs" "$out/artifacts.sha256" "$out/model-manifests.sha256" "$out/artifact-bytes.tsv" > "$out/dispatch.sha256"
export binary codec frozen_panel out
# Round-robin by case order so equal panels and all controls progress together.
awk -F '\t' '{lane=$1 FS $2; print ++seen[lane] FS $0}' "$jobs" |
    sort -s -n -k1,1 | cut -f2- | tr '\t\n' '\0\0' |
    xargs -0 -n8 -P"$workers" bash "$here/observe-case-wick.sh"
while IFS=$'\t' read -r arm cohort fold id model sidecar field plain; do
    lane="$out/$arm/$cohort"
    raw="$lane/trace/$id"
    code=$(cat "$raw.exit")
    if [[ $code == 0 ]]; then
        candidate_sha=$(awk -v path="$model" '$2==path {print $1}' "$out/artifacts.sha256")
        jq -ce --arg id "$id" --arg artifact "$candidate_sha" --arg codec "$codec_sha" '
            if .artifact_sha256==$artifact and .tokenizer_sha256==$codec and
               .schema=="uor-r4.uor-chat-discrete-script/1" and .protocol=="uor-r4.literal-role-dialogue/2"
            then {id:$id,exit:0,record:.}
            else error("reported artifact, tokenizer or protocol changed for "+$id) end' "$raw.json"
    else
        jq -nc --arg id "$id" --argjson code "$code" '{id:$id,exit:$code,record:null}'
    fi >> "$lane/rows.jsonl"
done < "$jobs"
awk -F '\t' '!seen[$1 FS $2]++ {print $1 FS $2}' "$jobs" |
while IFS=$'\t' read -r arm cohort; do
    lane="$out/$arm/$cohort"
    jq -es 'length>0 and (map(.id)|length== (unique|length)) and all(.[];.exit==0)' "$lane/rows.jsonl" > "$lane/processes.ok"
    for mode in plain trace; do
        awk -v mode="$mode" -F '\t' '{ n++; elapsed+=$1; user+=$2; sys+=$3; max=($4>max?$4:max) }
            END {printf "%s\t%d\t%.2f\t%.2f\t%.2f\t%d\n",mode,n,elapsed,user,sys,max}' "$lane/$mode"/*.time
    done > "$lane/process-costs.tsv"
done
date -u +%FT%T.%NZ > "$out/complete.utc"
(
    cd "$out"
    find . -type f ! -name .seal.pending -print0 |
        LC_ALL=C sort -z | xargs -0 sha256sum > .seal.pending
    mv .seal.pending SHA256SUMS
)
