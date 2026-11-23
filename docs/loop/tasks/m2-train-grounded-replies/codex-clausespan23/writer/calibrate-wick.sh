#!/usr/bin/env bash
set -euo pipefail

writer=$(realpath "${1:?built clause-span writer directory}")
prior=$(realpath "${2:?sealed scope and job writer}")
binary="$writer/target/release/direct-retry-writer"
old="$prior/target/release/direct-retry-writer"
(cd "$prior" && sha256sum -c --quiet CANDIDATE.sha256)
development="$prior/calibration"
(cd "$development" && sha256sum -c --quiet inputs.sha256 &&
    awk '$2 == "./pending-scope-job.json"' calibration.sha256 | sha256sum -c --quiet)
artifact=$(awk 'NR == 2 { print $2 }' "$development/inputs.sha256")
old_input=$(awk 'NR == 3 { print $2 }' "$development/inputs.sha256")

mkdir "$writer/calibration"
cd "$writer/calibration"
sha256sum "$binary" "$old" "$artifact" "$old_input" "$development/pending-scope-job.json" > inputs.sha256
jq '.rows |= .[:4]' "$old_input" > old-input.json
jq -c '
    limit(4; .[]) |
    . as $row |
    .baseline.passes[0].role_handoff.pending_action.reader_inference.clause as $clause |
    $clause.token_offsets[0] as $start |
    [$clause.current_user_start - 1,
     (range($clause.current_user_start; $start) | select($row.prompt[.] == 16))] as $periods |
    ($periods[-2] + 1) as $previous |
    {id, native: [$start, ($clause.token_offsets[-1] + 1)],
     earlier: [($previous + (if $row.prompt[$previous] == 223 then 1 else 0 end)), $periods[-1]]}
' "$development/pending-scope-job.json" > old-span-plan.jsonl
for index in native earlier; do
    jq -c --arg index "$index" '{id,start:.[$index][0],end:.[$index][1]}' old-span-plan.jsonl > "$index.jsonl"
done

run() {
    local executable=$1 output=$2
    shift 2
    "$executable" "$artifact" pending-scope-job both old-input.json "$@" > "$output.json" 2> "$output.stderr"
    test ! -s "$output.stderr"
}
run "$old" predecessor
run "$binary" native
run "$binary" addressed-native native.jsonl
run "$binary" addressed-earlier earlier.jsonl
cmp predecessor.json native.json
cmp native.json addressed-native.json
jq -e -s --slurpfile earlier earlier.jsonl '
    def reader: .role_handoff.pending_action.reader_inference;
    def pair: .role_handoff.pending_action.opportunity;
    .[0] as $native | .[1] as $earliest |
    ($native | length) == 4 and ($earliest | length) == 4 and
    ([$native[].baseline.passes[0] | reader | .bit] == [true,true,false,false]) and
    all(range(4); . as $i |
        $native[$i] as $n | $earliest[$i] as $e | $earlier[$i] as $address |
        $n.baseline.passes[0] as $np | $e.baseline.passes[0] as $ep |
        ($np | pair) as $pp | ($ep | pair) as $pe | ($ep | reader) as $reader |
        ($n.baseline.passes | length) == 1 and ($e.baseline.passes | length) == 1 and
        $n.id == $address.id and $n.id == $e.id and $n.prompt == $e.prompt and
        $n.prompt[$address.end] == 16 and $reader.clause.status == "selected" and
        $reader.clause.token_offsets[0] == $address.start and $reader.clause.token_offsets[-1] + 1 == $address.end and
        $reader.bit == null and $reader.consumption == {index:$pe.index,consumed_bit:null} and $pe.branch == "native_fallback" and
        ($pe | del(.branch)) == ($pp | del(.branch)) and
        $pe.index == $pe.second_period.index + 1 and
        $ep.steps[$pe.second_period.index].raw[21:23] == [$pe.second_period.source,16] and
        $np.steps[:$pp.index] == $ep.steps[:$pe.index])
' native.json addressed-earlier.json > selection.check

reject() {
    local name=$1
    if "$binary" "$artifact" pending-scope-job both old-input.json "$name.jsonl" > "$name.stdout" 2> "$name.stderr"; then
        echo "accepted invalid span packet $name" >&2
        return 1
    fi
    test ! -s "$name.stdout"
    rg -q 'pending clause span' "$name.stderr"
}
jq -c 'if input_line_number == 1 then .start = 0 else . end' native.jsonl > outside-user.jsonl
jq -c 'if input_line_number == 1 then .end += 1 else . end' native.jsonl > includes-period.jsonl
jq -c 'if input_line_number == 1 then .start += 1 else . end' native.jsonl > truncated-clause.jsonl
jq -c 'if input_line_number == 1 then .owed = true else . end' native.jsonl > extra-field.jsonl
tac native.jsonl > wrong-order.jsonl
tail -n +2 native.jsonl > missing-row.jsonl
cat native.jsonl native.jsonl > extra-row.jsonl
for test in outside-user includes-period truncated-clause extra-field wrong-order missing-row extra-row; do
    reject "$test"
done
sha256sum inputs.sha256 selection.check ./*.json ./*.jsonl ./*.stdout ./*.stderr > calibration.sha256
sha256sum -c --quiet calibration.sha256
