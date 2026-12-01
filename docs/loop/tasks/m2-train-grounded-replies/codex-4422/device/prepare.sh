#!/usr/bin/env bash
set -euo pipefail
umask 077
source_dir=$(cd "$(dirname "$0")" && pwd)
source "$source_dir/common.sh"
[[ $# == 8 ]] || {
    echo 'usage: prepare.sh TRAIN_FEATURES FEATURES_SHA TRAIN_GOLD GOLD_SHA FIXTURE_FEATURES FIXTURE_SHA DEVICE_STAGE_SHA NEW_INPUTS' >&2
    exit 2
}
feature=$(realpath "$1")
gold=$(realpath "$3")
fixture=$(realpath "$5")
out=$(realpath -m "$8")
[[ $(dirname "$out") == "$runs" && $(basename "$out") == private-question-span-inputs.* ]]
check_sha "$7" "$source_dir/members.sha256"
verify "$source_dir"
check_sha "$2" "$feature"
check_sha "$4" "$gold"
check_sha "$6" "$fixture"
mkdir "$out"
cd "$out"
cp "$feature" train.native.jsonl
cp "$gold" train.gold.jsonl
cp "$fixture" fixture.native.jsonl
check_sha "$2" train.native.jsonl
check_sha "$4" train.gold.jsonl
check_sha "$6" fixture.native.jsonl
dual_feature_wire train.native.jsonl > train.features.jsonl
dual_feature_wire fixture.native.jsonl > fixture.features.jsonl
: > no-exclusions.jsonl
fit="$source_dir/interval-fit"
"$fit" prepare-train train.features.jsonl train.gold.jsonl no-exclusions.jsonl geometry train.tape > roster.json
"$fit" prepare-eval train.features.jsonl geometry train.eval.tape
"$fit" prepare-eval fixture.features.jsonl geometry fixture.eval.tape
"$fit" zero-device zero.words
# A fixed-control comparison requires actual swaps. All rows, including
# unmatched originals, are offered to both runs in the same stored order.
jq -e '.epochs == 32 and .trained_rows == .full_denominator and
       .trained_rows >= .permuted_rows and .permuted_rows >= 2 and .permuted_rows % 2 == 0' roster.json >/dev/null
jq -n --arg stage_sha "$7" --arg feature "$2" --arg gold "$4" --arg fixture "$6" '
    {stage_sha256:$stage_sha,train_features_sha256:$feature,train_gold_sha256:$gold,fixture_features_sha256:$fixture}
' > provenance.json
seal
sha members.sha256
