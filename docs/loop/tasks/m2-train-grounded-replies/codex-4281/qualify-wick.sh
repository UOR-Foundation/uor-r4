#!/usr/bin/env bash
# Compare native rank records, the physical SM89 rank and the actual ordinary call.
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
prior=$(realpath "$here/../codex-4278/replay")
donor=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-bound-instruction-state
test "$(hostname -s)" = wick
sha() { sha256sum "$1" | cut -d' ' -f1; }
require_sha() { test "$(sha "$1")" = "$2"; }
mode=${1:?rank, link or writer}
shift
case "$mode" in
rank)
    # Run this mode under device-wick.sh.
    fit=$(realpath "${1:?physical fitted banks}")
    exported=$(realpath "${2:?native query export}")
    ref=$(realpath "${3:?original stock-bound reference}")
    out=$(realpath -m "${4:?new receipt directory}")
    test "$(findmnt -no FSTYPE --target "$(dirname "$out")")" = zfs
    device="$donor/build/fit-v1/bound-device-aot"
    require_sha "$device" 14f67c5d6e06389b70de0ca2ee267b7cd3e02589a7fd112cc7da8e5108570f05
    mkdir "$out"
    export CUDA_DISABLE_PTX_JIT=1 CUDA_FORCE_PTX_JIT=0
    count=$(jq -er 'length|select(.==128 or .==256 or .==512)' "$ref")
    jq -e --arg h "$(sha "$ref")" '.reference_sha256==$h' "$exported/rust.json" > /dev/null
    "$device" rank "$fit" "$exported/queries.bin" "$out/device.words"
    cmp "$out/device.words" "$exported/rust.words"
    jq -rs -L "$prior" 'include "link-selections"; fit_words' "$exported/rust.jsonl" > "$out/json.words.txt"
    od --endian=little -An -v -tu4 "$out/device.words" | awk '{for(i=1;i<=NF;i++) print $i}' | cmp "$out/json.words.txt" -
    test "$(stat -c %s "$out/device.words")" = "$((count*4*29*4))"
    sha256sum "$fit" "$device" "$0" "$prior/link-selections.jq" "$ref" "$exported/"{queries.bin,rust.words,rust.jsonl,rust.json} > "$out/inputs.sha256"
    jq -n --argjson n "$count" --arg words "$(sha "$out/device.words")" '{cases:$n,modes:4,compared_words:($n*4*29),different_words:0,words_sha256:$words}' > "$out/receipt.json"
    (cd "$out" && sha256sum inputs.sha256 device.words json.words.txt receipt.json > SHA256SUMS)
    ;;
link)
    capture=$(realpath "${1:?sealed ordinary capture}")
    cohort=${2:?cohort directory name}
    panel=$(realpath "${3:?sealed panel}")
    models=$(realpath "${4:?fitted models}")
    exported=$(realpath "${5:?native exports}")
    physical=$(realpath "${6:?physical rank receipt}")
    out=$(realpath -m "${7:?new receipt}")
    arm=${8:-learned-scope}
    [[ $cohort =~ ^[a-z][a-z0-9-]*$ && $arm =~ ^[a-z][a-z-]*$ ]]
    mkdir "$out"
    verify() { (cd "$1" && sha256sum --strict --quiet -c "$2"); }
    verify "$physical" SHA256SUMS
    sha256sum --strict --quiet -c "$physical/inputs.sha256"
    verify "$capture" SHA256SUMS
    verify "$panel" SHA256SUMS
    verify "$models" models.sha256
    sha256sum --strict --quiet -c "$capture/artifacts.sha256"
    require_sha "$donor/clients/v4/uor-chat" a4f89685e5bb252dba8892a1649c679c8b9d0c05898ea4d29b495cc546be81bc
    grep -Fqx "$(sha "$donor/clients/v4/uor-chat")  $donor/clients/v4/uor-chat" "$capture/dispatch.sha256" ||
        test "$(awk 'NR==1 {print $1}' "$capture/dispatch.sha256")" = "$(sha "$donor/clients/v4/uor-chat")"
    grep -Fqx "$(sha "$panel/$cohort/reference.json")  $panel/$cohort/reference.json" "$physical/inputs.sha256"
    cmp "$physical/device.words" "$exported/rust.words"
    grep -Fqx "$(sha "$exported/rust.jsonl")  $exported/rust.jsonl" "$physical/inputs.sha256"
    jq -ne -L "$prior" -f "$prior/link-selections-fixtures.jq" > "$out/finite.json"
    awk -F '\t' -v a="$arm" -v c="$cohort" -v m="$models" -v p="$panel" '
        $1==a && $2==c {
            if($5!=m "/fold-" $3 "/ordered-all.d11" || $6!=p "/" c "/states/correct/" $4 ".json" || $7!="scope") exit 2
            print $3 "\t" $4
        }' "$capture/jobs.tsv" > "$out/enrolled.tsv"
    cmp "$out/enrolled.tsv" "$panel/$cohort/jobs.tsv"
    n=$(wc -l < "$out/enrolled.tsv")
    jq -ne -L "$prior" --arg a "$arm" --arg c "$cohort" --argjson n "$n" \
      --slurpfile raw "$capture/$arm/$cohort/rows.jsonl" --slurpfile f "$exported/rust.jsonl" \
      --slurpfile ref "$panel/$cohort/reference.json" --slurpfile m "$models/manifest.jsonl" --rawfile jobs "$out/enrolled.tsv" '
        include "link-selections";
        insist([$raw[].id]==[$jobs|split("\n")[]|select(length>0)|split("\t")|.[1]];"ID order") |
        link($raw;$f;$ref[0];$m;$a;"scope";$c;$n)' > "$out/linked.json"
    jq '{linked_conversations:length,linked_selection_words:(length*29),original_verified_copies:
        (map(select(.verified_first_copy!=null))|length),carrier: (group_by(.carrier_status)|map({key:.[0].carrier_status,value:length})|from_entries)}' \
        "$out/linked.json" > "$out/receipt.json"
    sha256sum "$capture/SHA256SUMS" "$panel/SHA256SUMS" "$physical/SHA256SUMS" "$models/models.sha256" "$models/manifest.jsonl" "$prior/link-selections.jq" "$0" > "$out/inputs.sha256"
    (cd "$out" && sha256sum *.json *.tsv inputs.sha256 > SHA256SUMS)
    ;;
writer)
    # Run under device-wick.sh. The original tool rebuilds each supported transition from the raw client trace.
    require_sha "$donor/writer-v4/bound-writer-readback" a49caff0b408fd37fc006ff7a509eeb33d2892aad0c59a0eba173d1f583c1612
    require_sha "$donor/writer-v4/writer-device" c2159274270df7f3168d7af3abc1a27b3dbf38c35401b5d95b830203568cc5b6
    require_sha "$donor/custody-v1/signed/tokenizer.json" a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377
    exec bash "$prior/capture-wick.sh" "${1:?capture}" "$donor/writer-v4/bound-writer-readback" \
        "$donor/writer-v4/writer-device" "$donor/custody-v1/signed/tokenizer.json" "${2:?new receipt directory}"
    ;;
*) exit 64 ;;
esac
