#!/usr/bin/env bash
# [codex] Authenticates custody and prepares the two capture releases. Runs no inference.
set -euo pipefail
umask 077
if [[ $# != 9 ]]; then
    echo 'usage: prepare-release.sh DRIVER DRIVER_SHA TRAINING_FIT TRAINING_COMPLETE COMPLETE_SHA PAIRED_PANEL PROJECTION_SHA TRUTH_SHA NEW_OUTPUT' >&2
    exit 2
fi
driver=$(realpath "$1")
driver_sha=$2
fit=$(realpath "$3")
complete=$(realpath "$4")
complete_sha=$5
panel=$(realpath "$6")
projection_sha=$7
truth_sha=$8
output=$9
training=$(dirname "$complete")
prior=/mnt/plexpool/uor-r4-corpus/runs/codex-4395-full-reply.BU5MmM4b
chat=/mnt/plexpool/uor-r4-corpus/runs/codex-4400-occurrence.qyosoyrs/writer-byte-boundary/bin/uor-chat
tokenizer="$prior/dispatch/inputs/tokenizer.json"
cubin="$prior/dispatch/inputs/ordinary.sm89.cubin"
frozen="$prior/dispatch/inputs/checkpoint.uorbfy04"

sha() {
    sha256sum -- "$1" | cut -d' ' -f1
}
pin() {
    jq -cn --arg path "$1" --arg sha256 "$2" '$ARGS.named'
}
receipt() {
    jq -er "$1" "$complete"
}
printf '%s  %s\n' \
    "$driver_sha" "$driver" \
    "$complete_sha" "$complete" \
    "$projection_sha" "$panel/projection.json" \
    "$truth_sha" "$panel/truth.json" |
    sha256sum --strict --check -

mkdir "$output"
jq -n \
    --arg gpu_uuid "$(receipt .gpu_uuid)" \
    --argjson driver "$(pin "$driver" "$driver_sha")" \
    --argjson chat "$(pin "$chat" "$(sha "$chat")")" \
    --argjson tokenizer "$(pin "$tokenizer" "$(sha "$tokenizer")")" \
    --argjson cubin "$(pin "$cubin" "$(sha "$cubin")")" \
    --argjson projection "$(pin "$panel/projection.json" "$projection_sha")" \
    --argjson fit "$(pin "$fit" "$(receipt .fit_sha256)")" \
    --argjson run_go "$(pin "$training/GO.json" "$(receipt .go_sha256)")" \
    --argjson fit_complete "$(pin "$complete" "$complete_sha")" \
    --argjson frozen "$(pin "$frozen" "$(receipt .inputs.checkpoint_sha256)")" \
    --argjson aligned4x "$(pin "$training/four/model.uorbfy04" "$(receipt .arms.four.checkpoint_sha256)")" \
    --argjson aligned1x "$(pin "$training/one/model.uorbfy04" "$(receipt .arms.one.checkpoint_sha256)")" \
    '$ARGS.named | {schema:"uor-r4.4402-cold-release/1",gpu_uuid,driver,chat,tokenizer,cubin,projection,fit,run_go,fit_complete,checkpoints:{frozen,aligned4x,aligned1x}}' > "$output/cold-go.json"

cold_sha=$(sha "$output/cold-go.json")
jq -n --arg cold_release_sha256 "$cold_sha" --argjson truth "$(pin "$panel/truth.json" "$truth_sha")" \
    '$ARGS.named + {schema:"uor-r4.4402-teacher-release/1"}' > "$output/teacher-go.json"
teacher_sha=$(sha "$output/teacher-go.json")
"$driver" preflight "$output/cold-go.json" "$cold_sha" > "$output/cold-preflight.json"
"$driver" teacher-preflight "$output/cold-go.json" "$cold_sha" "$output/teacher-go.json" "$teacher_sha" > "$output/teacher-preflight.json"

cd "$output"
sha256sum cold-go.json teacher-go.json cold-preflight.json teacher-preflight.json > members.sha256
sha256sum --strict --quiet --check members.sha256
