#!/usr/bin/env bash
# Reopen each trained head and compare every CPU score against the sealed CUDA output.
set -euo pipefail
umask 077
[[ $# == 7 ]] || {
    echo 'usage: replay.sh DEVICE INPUTS INPUTS_SHA RESULTS RESULTS_SHA BLIND_PACKET NEW_STAGE' >&2
    exit 2
}
device=$(realpath "$1")
inputs=$(realpath "$2")
results=$(realpath "$4")
packet=$(realpath "$6")
out=$(realpath -m "$7")
root=/mnt/plexpool/uor-r4-corpus/runs
client=$root/private-question-span-client-restored.CYIozAZH/build/release/uor-chat
geometry=$root/codex-learned-end-client.GAKeBqqx/geometry.end
scope=$root/codex-4418-writer-cold.7CMYrfXa/scope.json
sha() { sha256sum "$1" | cut -d' ' -f1; }
verify() {
    (cd "$1" && printf '%s  members.sha256\n' "$2" | sha256sum --strict --status -c -
     cd "$1" && sha256sum --strict --status -c members.sha256)
}
verify "$inputs" "$3"
verify "$results" "$5"
verify "$packet" bc76bc495704b4acb954d0aa13aec64b5ddaeb6247e6df7f8f594c2fa51e5a76
printf '%s  %s\n' \
    47326401b5226ecff27d84101313d2df9098261684ac902fcf96be3a0f7c618a "$scope" \
    0b9a76d9b1fd0fd1856f10f72bd38d1b2bce807c580f60af55dbfa1e368336b5 "$client" \
    476ce32a3d6bce7fee720402e857c179d64167949da460dc69c322cdf6d1acd7 "$geometry" |
    sha256sum --strict --status -c -
jq -r '.tokenizer| "\(.sha256)  \(.path)"' "$scope" | sha256sum --strict --status -c -
tokenizer=$(jq -er .tokenizer.path "$scope")
mkdir "$out"
for split in train fixture; do
    jq -nce --slurpfile features "$inputs/$split.native.jsonl" \
        --slurpfile train "$packet/train-input.jsonl" --slurpfile fresh "$packet/fresh-input.jsonl" \
        --slurpfile retention "$packet/retention-input.jsonl" '
        ($train+$fresh+$retention|INDEX(.case_id)) as $blind
        | $features[] | .case_id as $id | $blind[$id] // error("no authenticated blind input for " + $id)
    ' > "$out/$split.input.jsonl"
done
for arm in aligned permuted zero; do
    words="$results/$arm.words"
    if [[ $arm == zero ]]; then words="$inputs/zero.words"; fi
    attachment="$out/$arm.qspan"
    bash "$device/package.sh" "$words" "$(sha "$words")" "$geometry" "$attachment" > "$out/$arm.package.json"
    for split in train fixture; do
        reopened="$out/$arm.$split.jsonl"
        "$client" --p4-question-span-features "$out/$split.input.jsonl" --tokenizer "$tokenizer" \
            --p4-extract-interval "$geometry" --p4-question-span "$attachment" > "$reopened"
        bash "$device/parity.sh" "$inputs" "$3" "$results" "$5" "$arm" "$split" \
            "$reopened" "$(sha "$reopened")" "$out/$arm.$split.parity.json"
    done
done
(cd "$out" && find . -type f ! -name members.sha256 -print0 | LC_ALL=C sort -z |
    xargs -0 sha256sum > members.sha256 && sha256sum --strict --status -c members.sha256 && sha256sum members.sha256)
