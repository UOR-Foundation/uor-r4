#!/usr/bin/env bash
# Replay each excluded wording family with that family's frozen artifact.
set -euo pipefail
test "$#" -eq 3
capture=$(realpath "$1")
arm=$2
out=$(realpath -m "$3")
test "$(hostname -s)" = wick
root=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-joint-paired-margins
panel="$root/panel/dev-v1"
case "$out" in "$root"/eval/*) ;; *) exit 2 ;; esac
(cd "$panel" && sha256sum --strict --quiet -c SHA256SUMS TRAIN-RECEIPT.sha256)
case "$arm" in
    stock|signed) ;;
    joint|independent) (cd "$root/models-v1" && sha256sum --strict --quiet -c models.sha256) ;;
    *) exit 2 ;;
esac
for fold in {0..7}; do
    d="$panel/fold-$fold/held"
    jq -e --argjson fold "$fold" '
        length==64 and (map(.id)|unique|length)==64 and all(.[];.family_id==$fold) and
        (group_by(.placement)|map(length))==[32,32] and
        (group_by(.admission)|map(length))==[32,32] and
        (group_by(.admission_pair)|map(length)|unique)==[2] and
        ([.[]|select(.role_pair!=null)]|group_by(.role_pair)|map(length)|unique)==[2] and
        ([.[]|select(.pair!=null)]|group_by(.pair)|map(length)|unique)==[2]
    ' "$d/reference.json" >/dev/null
    cmp -s <(jq -r '.[].id' "$d/reference.json"|LC_ALL=C sort) <(LC_ALL=C sort "$d/runtime-ids.txt")
done
mkdir "$out"
sha256sum "$0" "$capture" "$panel/SHA256SUMS" "$panel/TRAIN-RECEIPT.sha256" > "$out/inputs.sha256"
for fold in {0..7}; do
    bash "$capture" "$panel/fold-$fold" held "$arm" "$fold" "$out/fold-$fold"
    printf 'completed %s fold-%s %s\n' "$arm" "$fold" "$(date -u +%FT%TZ)"
done
jq -se 'add | select(length==512)' "$out"/fold-*/grade/rows.json > "$out/rows.json"
(cd "$out" && sha256sum rows.json inputs.sha256 fold-*/readback.sha256 > lane.sha256)
