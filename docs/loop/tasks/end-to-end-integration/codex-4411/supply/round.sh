#!/usr/bin/env bash
set -euo pipefail
set -o noclobber
umask 077
if [[ $# != 4 ]]; then
    echo 'Usage: round.sh MECHANICAL_ROSTER EDITORIAL_DIR PREVIOUS_DECISIONS_OR_NONE EQUIVALENCES' >&2
    exit 2
fi
unit=$(cd "$(dirname "$0")"; pwd)
roster=$1
editorial=$2
previous=$3
equivalences=$4
(cd "$editorial"; sha256sum --strict -c BLIND.sha256)
for split in train transfer; do
    jq -n --slurpfile a "$editorial/reviewer-a-$split.jsonl" \
        --slurpfile b "$editorial/reviewer-b-$split.jsonl" \
        --slurpfile blind "$editorial/$split-blind.jsonl" \
        --slurpfile g "$roster/$split.jsonl" \
        --argjson equivalences "$(jq -ce --arg split "$split" '.[$split]' "$equivalences")" \
        -f "$unit/reconcile.jq" > "$editorial/reconciled-$split.json"
done
if [[ $previous == NONE ]]; then
    old='{"vetoes":[],"train_confirmed":[],"transfer_confirmed":[]}'
else
    old=$(jq -ce 'select(type=="object")' "$previous")
fi
jq -n --argjson old "$old" --slurpfile t "$editorial/reconciled-train.json" \
    --slurpfile h "$editorial/reconciled-transfer.json" '
    ($old.vetoes + $old.train_confirmed + $old.transfer_confirmed) as $old_ids
    | [$t[0][].id,$h[0][].id] as $new_ids
    | if any($new_ids[]; . as $id | $old_ids | index($id)) then
        error("round repeated an editorial identity")
      else {vetoes:(($old.vetoes+[$t[0][], $h[0][]|select(.accept|not)|.id])|sort),
            train_confirmed:($old.train_confirmed+[$t[0][]|select(.accept)|.id]),
            transfer_confirmed:($old.transfer_confirmed+[$h[0][]|select(.accept)|.id])}
      end' > "$editorial/decisions.json"
jq '{vetoes:(.vetoes|length),train_confirmed:(.train_confirmed|length),transfer_confirmed:(.transfer_confirmed|length)}' "$editorial/decisions.json"
