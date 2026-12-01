#!/usr/bin/env bash
# Write the review manifest using only completed TRAIN data and opaque held custody metadata.
set -euo pipefail
umask 077
script=$(dirname "$(realpath "$0")")
source "$script/release-lib.sh"
[[ $# == 3 ]] || fail 'usage: prepare.sh TRAIN_SEAL_SHA NEW_RELEASE NEW_RUN'
[[ $(hostname -s) == wick ]] || fail 'Wick is required'
[[ $1 =~ ^[0-9a-f]{64}$ ]] || fail 'expected the TRAIN seal SHA-256'
release=$(fresh_child release "$2")
out=$(fresh_child run "$3")
verify_train_origin "$1"
held_sha=$(verify_transfer_custody)

mkdir "$release"
cp "$script/"{dispatch.sh,release-lib.sh,prepare.sh} "$release/"
add(){
    jq -nc --arg key "$1" --arg path "$2" --arg digest "$3" \
        '{key:$key,value:{path:$path,sha256:$digest}}' >> "$release/pins.jsonl"
}
pin_file(){ add "$1" "$2" "$(sha "$2")"; }
for key in "${tools[@]}"; do
    add "$key" "$(field "$train_go" "$key" path)" "$(field "$train_go" "$key" sha256)"
done
for arm in "${arms[@]}"; do
    if [[ $arm == frozen ]]; then
        checkpoint=$(field "$train_go" parent path)
    else
        checkpoint="$train/$arm/fit/checkpoint.bin"
    fi
    pin_file "$arm" "$checkpoint"
done
panel=$(field "$train_go" panel path)
tokenizer=$(field "$train_go" tokenizer path)
packet=$(dirname "$(field "$train_go" projection path)")
folders=()
for arm in "${arms[@]}"; do folders+=("$train/$arm/ordinary"); done
"$panel" grade "$tokenizer" train "$packet" "${folders[@]}" "$release/train-regrade.json"
cmp "$train/grade.json" "$release/train-regrade.json"
require_gate "$release/train-regrade.json"
pin_file train_grade "$train/grade.json"
pin_file train_regrade "$release/train-regrade.json"
pin_file train_go "$train_go"
pin_file train_fit "$train_fit"
pin_file train_seal "$train/SEALED"
pin_file train_members "$stage/train-run-v1-members.sha256"
pin_file train_exit "$train/exit-code"
pin_file train_end "$train/ENDED"
pin_file held_manifest "$held/members.sha256"
pin_file held_seal "$held/SEALED"
pin_file held_audit "$held/verified.json"
add held_source "$held/transfer.jsonl" "$held_sha"
pin_file dispatch "$release/dispatch.sh"
pin_file lib "$release/release-lib.sh"
pin_file prepare "$release/prepare.sh"
jq -s --arg gpu "$gpu" --arg out "$out" '
    {schema:"uor-r4.4411-transfer-go/1",cohort:"transfer",groups:50,replies:200,cap:32,gpu:$gpu,
     run_root:$out,pins:from_entries}' "$release/pins.jsonl" > "$release/GO.json"
go="$release/GO.json"
verify_go_pins
sha256sum "$go"
