#!/usr/bin/env bash
set -euo pipefail
umask 077
[[ $# == 3 ]] || { echo 'usage: prepare.sh EVAL_V2 PANEL_V1 NEW_TRANSFER_PANEL' >&2; exit 2; }
eval_dir=$1
train=$2
out=$3
here=$(dirname "$0")
sha(){ sha256sum -- "$1" | cut -d' ' -f1; }

[[ $(sha "$eval_dir/projection.json") == 2ec14326d958501331b8dad49534fdb96307043ccc1c8097cb2cd01a25a92e57 ]]
[[ $(sha "$eval_dir/truth.json") == 39f6fd93db3e803d7f69955d6443cf369c44f2790bf59cf9c46c0e8ad13199cd ]]
[[ $(sha "$train/blind.jsonl") == 5c660047bcc2b5acba533e258f66f501761b27ba3a2db325fc1af07f931d18cb ]]
[[ $(sha "$train/aligned.jsonl") == 0d8a0ad144966891fb33f872da62ad1414bf007150c686b57b4bb3d64c508bea ]]
[[ $(sha "$train/swapped.jsonl") == 25b850d22f676659cd53d9b283836c103d593beb256ab1c7608b21c6bb4f4b9a ]]
packet=$(jq -n -f "$here/prepare.jq" \
  --arg projection_sha "$(sha "$eval_dir/projection.json")" \
  --slurpfile projection "$eval_dir/projection.json" --slurpfile truth "$eval_dir/truth.json" \
  --slurpfile train_blind "$train/blind.jsonl" --slurpfile train_aligned "$train/aligned.jsonl" \
  --slurpfile train_swapped "$train/swapped.jsonl")
mkdir "$out"
for key in blind aligned swapped; do
  jq -c --arg key "$key" '.[$key][]' <<<"$packet" > "$out/$key.jsonl"
done
jq '.joins' <<<"$packet" > "$out/joins.json"
(cd "$out"; sha256sum aligned.jsonl blind.jsonl joins.json swapped.jsonl > members.sha256; sha256sum members.sha256 > SEALED)
