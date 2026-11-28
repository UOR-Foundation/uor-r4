#!/usr/bin/env bash
# Structural intake on the two historically pinned TRAIN partitions.
set -euo pipefail
umask 077
here=$(dirname "$(realpath "$0")")
out=${1:?fresh output directory}
mkdir "$out"
cd "$out"
runs=/mnt/plexpool/uor-r4-corpus/runs
schedule="$runs/20261128-codex-matched-count-exposure/ledger/schedule.u64le"
adapt="$runs/20261128-codex-matched-human-weights/paired/intake"
printf '%s  %s\n' \
  7959be41997caa92493f7b8da85a435a8fad72770eb8a3211f6f8db2c2bda392 "$schedule" \
  b256b8e577f38e90793292b96a5d240e9eaa0980c08c28831a9ad0228506e584 "$adapt/row-receipts.jsonl" \
  ae4d79e63ceabecc9a1c3f0c3161bfa4c76effe3925281dc54fff3f9bf80877d "$adapt/mask.u8" \
  | sha256sum --strict -c - > verified.txt
jq -r '[.token_offset_u16,.sequence_ids]|@tsv' "$adapt/row-receipts.jsonl" > extents.tsv
rustc --edition=2021 -O "$here/exposure-shape.rs" -o size-intake
./size-intake "$schedule" extents.tsv "$adapt/mask.u8" > eligible.tsv
sha256sum eligible.tsv extents.tsv > members.sha256
