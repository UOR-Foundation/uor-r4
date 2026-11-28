#!/usr/bin/env bash
set -euo pipefail
umask 077
if [[ ${1:-} == row ]]; then
    shift
    panel=$1; cases=$2; out=$3; num=$4; auth=$5; mode=$6; addr=$7; prefix=$8
    dest="$out/$panel/$mode/$num"; mkdir -p "$dest"
    args=(--butterfly-v3 "$MANIFEST" "$MANIFEST_PIN" "$MODEL" "$TOKENIZER" "$cases/$num/messages.json" 128
       --trace "$dest/trace.json" --source-action "$cases/$num/true.json" "$auth")
    if [[ "$mode" != native ]]; then
        if [[ "$mode" == exchanged ]]; then args+=(--release-head "$EXCHANGED" "$EXCHANGED_PIN")
        else args+=(--release-head "$ALIGNED" "$ALIGNED_PIN"); fi
        if [[ "$mode" != disabled ]]; then
            sp=$(printf 'uor-r4.v3-release-successor/1\n%s\n%s\n' "$prefix" "$addr" | sha256sum | cut -d' ' -f1)
            args+=(--release-successor "$addr" "$sp")
        fi
    fi
    printf '%s\0' "$CHAT" "${args[@]}" > "$dest/argv.nul"
    status=0
    "$CHAT" "${args[@]}" > "$dest/response.bytes" 2>"$dest/stderr" || status=$?
    echo "$status" > "$dest/status"
    test -s "$dest/trace.json"
    [[ $status -eq 0 ]] || { [[ $status -eq 1 ]] && jq -e '.stop=="invalid_bos"' "$dest/trace.json" >/dev/null; }
    exit
fi
here=$(realpath "$0")
r=/mnt/plexpool/uor-r4-corpus/runs
[[ "$(hostname -s)" == wick ]]
export CHAT=$(realpath "${1:?tested ordinary client}") ALIGNED=$(realpath "${3:?aligned head}") EXCHANGED=$(realpath "${5:?exchanged head}")
chatpin=${2:?client pin}; export ALIGNED_PIN=${4:?aligned pin} EXCHANGED_PIN=${6:?exchanged pin}
out=${7:?fresh output}; natural=${8:?natural cases}; naturalpin=${9:?cases manifest pin}
export MODEL="$r/20261128-codex-matched-human-weights/zero/progress/0089/train/steps/0089/model.uorbfy03"
export MANIFEST="$r/20261128-codex-matched-human-weights/zero/cold/manifest.json"
export MANIFEST_PIN=275321d073696f4714af442a00175790e10047b9273fa66e2bc674f8a584f84f
export TOKENIZER="$r/20261128-codex-release-oracle.hw5FNXmg/inputs/tokenizer.json"
[[ "$out" == "$r/"* ]]; mkdir "$out"
check(){ printf '%s  %s\n' "$1" "$2" | sha256sum --strict -c - >> "$out/inputs.log"; }
check "$chatpin" "$CHAT"; check "$ALIGNED_PIN" "$ALIGNED"; check "$EXCHANGED_PIN" "$EXCHANGED"
check "$MANIFEST_PIN" "$MANIFEST"
check 16efde01f2ba71e762d9d61da6548265a4e50638bb382b071305c76f4ad72add "$MODEL"
check a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377 "$TOKENIZER"
date -u +%FT%TZ > "$out/start"
for panel in natural explicit previous; do
    case "$panel" in
        natural) cases=$natural; manifestpin=$naturalpin;;
        explicit) cases="$r/20261128-codex-4374-panel.MYIRjSH0/cases"; manifestpin=b1ab9897266b001b1c0b4cb558069f10031ca681da000c90171e77ff345bf041;;
        previous) cases="$r/20261128-codex-4375-census.4cNcNWJR/cases"; manifestpin=f1a154477a36a093e185ef5a46353f400e1a4769a97feb07a548fbaa8a78396f;;
    esac
    check "$manifestpin" "$cases/members.sha256"
    (cd "$cases" && sha256sum --strict --status -c members.sha256)
    mkdir "$out/$panel"
    jq -r --arg p "$panel" '. as $row |
      (["native","aligned","disabled"]
      + (if $p=="natural" and .split!="train" then ["exchanged"] else [] end)
      + (if $p=="natural" and .wrong_occurrence.absolute_index!=null then ["wrong"] else [] end))[] as $m |
      [((10000+$row.id)|tostring|.[1:]),$row.claim_pin,$m,
      (if $m=="wrong" then $row.wrong_occurrence.absolute_index else $row.source_range[1] end),$row.claim.authority.prefix_sha256] | @tsv' \
      "$cases/cases.jsonl" > "$out/$panel/schedule.tsv"
    xargs -P 6 -n 5 "$here" row "$panel" "$cases" "$out" < "$out/$panel/schedule.tsv"
done
date -u +%FT%TZ > "$out/end"
(cd "$out" && find . -type f ! -name members.sha256 -print0 | sort -z | xargs -0 sha256sum > members.sha256 && sha256sum --strict --status -c members.sha256)
date -u +%FT%TZ > "$out/COMPLETE"
