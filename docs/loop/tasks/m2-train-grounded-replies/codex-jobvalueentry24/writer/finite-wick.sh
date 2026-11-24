#!/usr/bin/env bash
set -euo pipefail

writer=$(realpath "${1:?built writer root}")
prior=$(realpath "${2:?sealed #4244 run directory}")
recipe=$(realpath "$(dirname "$0")")
runs=$(dirname "$prior")
capture="$prior/capture/primary"
archived="$prior/results"
d11="$runs/20261121-orderfree-trunk/codex-reader/order-free-seed1.d11"
export UOR_FACT_READER="$runs/20261124-codex-factbind/reader/bin/native-fact-reader"
executable="$writer/target/release/statement-release"
preceding="$writer/predecessor-statement-release"
(
    cd "$capture"
    printf '%s\n' 'bde472b8c94a83c4bc94c285af1cffcbe8858c323a084b69d2fbb5abe0d70682  CAPTURE.sha256' |
        sha256sum -c --quiet
    sha256sum -c --quiet CAPTURE.sha256 packets.sha256 raw.sha256
)
(
    cd "$archived"
    printf '%s\n' '54e2afb5096a78c522eaace95f45527e693202e11d9d3e73be8e8b32740fbe01  raw.sha256' |
        sha256sum -c --quiet
    sha256sum -c --quiet raw.sha256
)
mkdir "$writer/finite"
cd "$writer/finite"
sha256sum "$d11" "$UOR_FACT_READER" "$executable" "$preceding" \
    "$capture/CAPTURE.sha256" "$capture/packets.sha256" \
    "$archived/raw.sha256" "$archived/authenticated.json" > inputs.sha256

run() {
    local name=$1 binary=$2
    shift 2
    "$binary" "$d11" "$@" > "$name.json" 2> "$name.stderr"
    test ! -s "$name.stderr"
}

packets=(blind spans first-home pending rival successor-rival)
args=()
for packet in "${packets[@]}"; do args+=("$capture/$packet.json"); done
strip='del(.rows[].passes[].job_value_entry_receipt)'

run predecessor "$preceding" next-authenticated "${args[@]}"
cmp predecessor.json "$archived/authenticated.json"
run legacy "$executable" next-authenticated "${args[@]}"
cmp legacy.json predecessor.json

for arm in native job home; do
    run "$arm" "$executable" "value-$arm" "${args[@]}"
    run "$arm-reload" "$executable" "value-$arm" "${args[@]}"
    cmp "$arm.json" "$arm-reload.json"
    jq --slurpfile baseline predecessor.json -e '
        ($baseline[0].rows | INDEX(.id)) as $prior |
        [.rows[] | select($prior[.id].passes[0].post_home_receipt.pending == "stop") |
         . as $row | (.passes |= map(del(.job_value_entry_receipt))) == $prior[$row.id]
         and all($row.passes[]; .job_value_entry_receipt == null)] |
        length == 32 and all(.[]; .)' "$arm.json" > "$arm-stop.check"
done
jq -c "$strip" native.json | cmp - predecessor.json
jq -n -e --slurpfile blind "${args[0]}" --slurpfile spans "${args[1]}" \
    --slurpfile baseline predecessor.json --slurpfile native native.json \
    --slurpfile correct job.json --slurpfile wrong home.json \
    -f "$recipe/check-finite.jq" > matrix.json

id=$(jq -er 'first(.[] | select(.job.physical_period and .home.physical_period and .job.after != null and .home.after != null and .job.second.emitted != .home.second.emitted) | .id)' matrix.json)
index=$(jq -er --arg id "$id" '.[] | select(.id == $id) | .index' matrix.json)
period=$(jq -er --arg id "$id" '.[] | select(.id == $id) | .job.release.index' matrix.json)
one=()
for packet in "${packets[@]}"; do
    jq -c --arg id "$id" '.rows |= map(select(.id == $id))' "$capture/$packet.json" > "one-$packet.json"
    one+=("one-$packet.json")
done
for arm in native job home; do
    jq -c --arg id "$id" '.rows |= map(select(.id == $id))' "$arm.json" > "case-$arm.json"
done
run cap-before "$executable" finite-value-job "${one[@]}" "$index"
run cap-after "$executable" finite-value-job "${one[@]}" "$((index + 1))"
run cap-period "$executable" finite-value-job "${one[@]}" "$((period + 1))"
jq -e --argjson i "$index" '
    .rows[0] | .terminal == "cap" and (.passes | length) == 1
    and (.passes[0].steps | length) == $i and .passes[0].steps[-1].emitted == 435
    and .passes[0].steps[-1].source == null and .passes[0].job_value_entry_receipt == null
' cap-before.json > cap-before.check
jq -e --argjson i "$index" '
    .rows[0] | .terminal == "cap" and (.passes | length) == 1
    and (.passes[0].steps | length) == ($i + 1) and .passes[0].steps[-1].action == "job_value_entry"
    and .passes[0].job_value_entry_receipt.status == "selected"
    and (.passes[0].job_value_entry_receipt.lookups | length) == 1
' cap-after.json > cap-after.check
jq -e --argjson p "$period" '
    .rows[0] | .terminal == "cap" and (.passes | length) == 1
    and (.passes[0].steps | length) == ($p + 1) and .passes[0].steps[-1].release_armed
    and .passes[0].job_value_entry_receipt.lookups[-1].index == $p
    and .passes[0].job_value_entry_receipt.lookups[-1].release_armed
    and .passes[0].steps[-1].active_after == null
' cap-period.json > cap-period.check

jq -c '.rows[].rival_your_index += 1' one-successor-rival.json > wrong-prefix.json
run invalid-trigger-prior "$preceding" next-authenticated "${one[@]:0:5}" wrong-prefix.json
for arm in job home; do
    run "$arm-invalid-trigger" "$executable" "value-$arm" "${one[@]:0:5}" wrong-prefix.json
    jq -e '
        [.rows[].passes[].job_successor_receipt | select(. != null) | .status] == ["ineligible"]
        and all(.rows[].passes[]; .job_value_entry_receipt == null)
    ' "$arm-invalid-trigger.json" > "$arm-invalid-trigger.check"
    jq -c "$strip" "$arm-invalid-trigger.json" | cmp - invalid-trigger-prior.json
done
find . -type f ! -name finite.sha256 -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > finite.sha256
