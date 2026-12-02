#!/usr/bin/env bash
set -euo pipefail
writer=$(realpath "${1:?built writer root}")
prior=$(realpath "${2:?sealed retry-home writer root}")
old=$(dirname "$prior")
recipe=$(realpath "$(dirname "$0")")
candidate=$writer/target/release/direct-retry-writer
original=$prior/target/release/direct-retry-writer
readarray -t inputs < <(awk '{print $2}' "$old/capture/frozen-inputs.sha256")
client=${inputs[0]}
artifact=${inputs[1]}
tokenizer=${inputs[2]}
abstain=$(awk '$2 ~ /\/abstain.json$/ {print $2}' "$prior/finite/inputs.sha256")
mkdir "$writer/finite"
cd "$writer/finite"
(cd "$writer" && sha256sum -c --quiet executables.sha256)
(cd "$old/capture" && sha256sum -c --quiet CAPTURE.sha256 frozen-inputs.sha256)
(cd "$old/results" && sha256sum -c --quiet raw.sha256)
(cd "$old/recount" && sha256sum -c --quiet recount.sha256)
sha256sum "$old"/capture/{conditions.json,blind-writer-input.json,reference-with-history.json} \
    "$old/results/verified.json" "$old/recount/verified.jsonl" "$artifact" \
    "$abstain" "$client" "$tokenizer" > inputs.sha256
jq -s --slurpfile conditions "$old/capture/conditions.json" '
    ($conditions[0]|INDEX(.id)) as $c | group_by([.retry,.stop]) | map(.[:2][]) |
    map(. as $r | $c[.id] + {prior_retry:$r.retry,prior_exact:$r.passes[-1].exact})
' "$old/recount/verified.jsonl" > design.json
jq --slurpfile chosen design.json '.rows |= map(select(.id as $id | any($chosen[0][];.id==$id)))' \
    "$old/capture/blind-writer-input.json" > old-blind.json
mkdir -p scripts transcripts
while IFS= read -r id; do
    jq '.turns[1].user="The ink is dry. "+.turns[1].user' \
        "$old/capture/scripts/$id.json" > "scripts/$id.json"
    "$client" --discrete "$artifact" --tokenizer "$tokenizer" --protocol 2 \
        --max-tokens 48 --script "scripts/$id.json" > "transcripts/$id.json" 2> "transcripts/$id.stderr"
    test ! -s "transcripts/$id.stderr"
    jq -nec --arg id "$id" --slurpfile transcript "transcripts/$id.json" --slurpfile old old-blind.json '
        ($old[0].rows[]|select(.id==$id)) as $r | $transcript[0].turns[1] as $t |
        $r+{ordinary_reply:$t.reply_ids,prompt:$t.prompt_ids}
    ' >> derived.jsonl
done < <(jq -r '.rows[].id' old-blind.json)
jq --slurpfile rows derived.jsonl '.rows=$rows' old-blind.json > blind.json
run() {
    local exe=$1 mode=$2 packet=$3 label=$4
    "$exe" "$artifact" "$mode" both "$packet" > "$label.json" 2> "$label.stderr"
    test ! -s "$label.stderr"
}
for set in old- ''; do
    run "$original" pending-home-retry-seed "${set}blind.json" "${set}predecessor"
    for arm in native verified rival; do
        case $arm in
            native) mode=pending-home-retry-seed ;;
            verified) mode=pending-job-open-seed ;;
            rival) mode=pending-job-open-rival ;;
        esac
        run "$candidate" "$mode" "${set}blind.json" "$set$arm"
        run "$candidate" "$mode" "${set}blind.json" "$set$arm-replay"
        cmp "$set$arm.json" "$set$arm-replay.json"
        if test "$set" = old-; then
            run "$candidate" "$mode" "$abstain" "abstain-$arm"
        fi
    done
    cmp "${set}native.json" "${set}predecessor.json"
    jq -es --arg packet "$set" --slurpfile design design.json \
        --slurpfile refs "$old/capture/reference-with-history.json" -f "$recipe/check-writer.jq" \
        "${set}native.json" "${set}verified.json" "${set}rival.json" > "${set}cases.json"
done
jq -c --slurpfile cases design.json 'map(select(.id as $id|any($cases[0][];.id==$id)))' "$old/results/verified.json" > old-raw.compact.json
jq -c . old-native.json | cmp - old-raw.compact.json
cmp abstain-native.json abstain-verified.json
cmp abstain-native.json abstain-rival.json
jq -e 'length==1 and .[0].baseline.passes==[] and .[0].home_locator.admitted_start==null' abstain-native.json > abstain.check
(cd "$writer" && sha256sum -c --quiet executables.sha256)
find . -type f ! -name finite.sha256 -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > finite.sha256
