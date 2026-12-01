#!/usr/bin/env bash
set -euo pipefail
umask 077
[[ $(hostname -s) == wick && $# == 2 ]] || { echo 'usage: run-wick.sh BUILT_INTAKE FRESH_WICK_RUN' >&2; exit 64; }
unit=$(cd "$(dirname "$0")" && pwd)
binary=$(realpath -e "$1")
dest=$(realpath -m "$2")
runs=/mnt/plexpool/uor-r4-corpus/runs
[[ "$dest" == "$runs/20261128-codex-4382."* ]]
source=$runs/20261128-codex-4381.S8wPvQz0/eval
weights=$runs/20261128-codex-matched-human-weights/zero/intake
tokenizer=$runs/20261128-codex-grounded-opposed-replication/intake/inputs/tokenizer.json
mkdir "$dest"
cd "$dest"
mkdir input-only
sha256sum "$binary" > tool.sha256
test -s "$source/COMPLETE"
printf '%s  %s\n' 6ed3984661d9b8ddf56e2b75b44c10b8e048dff6fef06a0650cc7b43839f7088 "$source/members.sha256" |
  sha256sum --strict --status -c -
# Open only the ordinary role members. The sealed outer inventory lines supply
# their identities; neither the original reference tape nor any score is read.
awk '$2 ~ /^\.\/zero\/cold\/[0-9][0-9][0-9][0-9]\.messages\.json$/ {print; n++}
  END { if(n!=178) exit 1 }' "$source/members.sha256" > original-role-files.sha256
(cd "$source" && sha256sum --strict --status -c "$dest/original-role-files.sha256")
while read -r _ member; do cp -- "$source/$member" input-only/; done < original-role-files.sha256
awk '{sub(/^\.\/zero\/cold\//,"",$2); print $1 "  " $2}' original-role-files.sha256 |
  (cd input-only && sha256sum --strict --status -c -)
"$binary" inventory "$tokenizer" input-only candidates.jsonl
sha256sum candidates.jsonl original-role-files.sha256 tool.sha256 > INPUT-ONLY.sha256
sha256sum --strict --status -c INPUT-ONLY.sha256
printf '%s\n' "$(sha256sum INPUT-ONLY.sha256 | cut -d' ' -f1)" > INPUT-ONLY.SEALED
date -u +%FT%TZ > inventory-finished
# Deliberately separate input paths and phase. Only the grader opens the labels.
mkdir grading
candidate_pin=$(awk '$2=="candidates.jsonl"{print $1}' INPUT-ONLY.sha256)
"$binary" grade "$tokenizer" input-only candidates.jsonl "$candidate_pin" \
  "$weights/train.jsonl" "$weights/role-and-source.jsonl" grading/rows.jsonl
jq -se -f "$unit/summary.jq" grading/rows.jsonl > grading/summary.json
(cd grading && sha256sum rows.jsonl summary.json > members.sha256)
sha256sum --strict --status -c INPUT-ONLY.sha256
date -u +%FT%TZ > COMPLETE
