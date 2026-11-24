#!/usr/bin/env bash
set -euo pipefail

writer=$(realpath "${1:?built writer root}")
capture=$(realpath "${2:?sealed archived calibration directory}")
recipe=$(realpath "$(dirname "$0")")
runs=$(dirname "$(dirname "$writer")")
d11="$runs/20261121-orderfree-trunk/codex-reader/order-free-seed1.d11"
export UOR_FACT_READER="$runs/20261124-codex-factbind/reader/bin/native-fact-reader"
executable="$writer/target/release/statement-release"
preceding="$writer/predecessor-statement-release"
(cd "$capture" && sha256sum -c --quiet calibration.sha256 packets.sha256)
mkdir "$writer/finite"
cd "$writer/finite"
sha256sum "$d11" "$UOR_FACT_READER" "$executable" "$preceding" \
    "$capture/calibration.sha256" "$capture/packets.sha256" > inputs.sha256

run() {
    local name=$1 binary=$2
    shift 2
    "$binary" "$d11" "$@" > "$name.json" 2> "$name.stderr"
    test ! -s "$name.stderr"
}

packets=(blind spans first-home pending rival successor-rival)
args=()
for packet in "${packets[@]}"; do args+=("$capture/$packet.json"); done
strip='del(.rows[].passes[].job_successor_receipt)'
run predecessor "$preceding" job-authenticated "${args[@]:0:5}"
cmp predecessor.json "$capture/prior-authenticated.json"
run legacy "$executable" job-authenticated "${args[@]:0:5}"
cmp predecessor.json legacy.json

for arm in native authenticated wrong-address; do
    run "$arm" "$executable" "next-$arm" "${args[@]}"
    run "$arm-reload" "$executable" "next-$arm" "${args[@]}"
    cmp "$arm.json" "$arm-reload.json"
    jq --slurpfile baseline predecessor.json -e '
        ($baseline[0].rows | INDEX(.id)) as $prior |
        [.rows[] | select($prior[.id].passes[0].post_home_receipt.pending == "stop") |
         . as $row | (.passes |= map(del(.job_successor_receipt))) == $prior[$row.id]
         and all($row.passes[]; .job_successor_receipt == null)] |
        length == 32 and all(.[]; .)' "$arm.json" > "$arm-stop.check"
done
jq -c "$strip" native.json | cmp - predecessor.json
jq -e '
    [.rows[].passes[] | select(.job_successor_receipt != null)] |
    length == 32 and all(.[]; .job_successor_receipt as $next |
        $next.status == "native" and $next.arm == "native"
        and $next.index == (.job_opener_receipt.index + 1)
        and $next.incoming_cursor == .job_opener_receipt.source
        and $next.authenticated_cursor == $next.incoming_cursor
        and $next.read_ceiling == .job_opener_receipt.read_ceiling
        and $next.lookup_cursor == null and $next.connector_lookup == null
        and .exhaustion.index == $next.index)' native.json > native.check
jq -n -e --slurpfile blind "${args[0]}" --slurpfile spans "${args[1]}" \
    --slurpfile rival "${args[5]}" --slurpfile baseline predecessor.json \
    --slurpfile authenticated authenticated.json --slurpfile wrong wrong-address.json \
    -f "$recipe/check-finite.jq" > matrix.json

id=$(jq -r '.cases[0].id' matrix.json)
index=$(jq -r '.cases[0].index' matrix.json)
one=()
for packet in "${packets[@]}"; do
    jq -c --arg id "$id" '.rows |= map(select(.id == $id))' "$capture/$packet.json" > "one-$packet.json"
    one+=("one-$packet.json")
done
run cap-before "$executable" finite-next-authenticated "${one[@]}" "$index"
run cap-after "$executable" finite-next-authenticated "${one[@]}" "$((index+1))"
jq -e --argjson i "$index" '
    .rows[0] | .terminal == "cap" and (.passes | length) == 1 and
    (.passes[0].steps | length) == $i and .passes[0].steps[-1].action == "job_opener_next"
    and .passes[0].job_successor_receipt == null
' cap-before.json > cap-before.check
jq -e --argjson i "$index" '
    .rows[0] | .terminal == "cap" and (.passes | length) == 1 and
    (.passes[0].steps | length) == ($i + 1) and .passes[0].steps[-1].action == "job_successor_next"
    and .passes[0].job_successor_receipt.status == "selected"
    and .passes[0].job_successor_receipt.connector_lookup == null
' cap-after.json > cap-after.check

jq -c '.rows[].rival_your_index += 1' one-successor-rival.json > wrong-prefix.json
for arm in authenticated wrong-address; do
    run "$arm-ineligible" "$executable" "next-$arm" "${one[@]:0:5}" wrong-prefix.json
    jq -e '[.rows[].passes[].job_successor_receipt | select(.!=null) | .status] == ["ineligible"]' \
        "$arm-ineligible.json" > "$arm-ineligible.check"
    jq -c "$strip" "$arm-ineligible.json" |
        cmp - <(jq -c --arg id "$id" '.rows |= map(select(.id == $id))' predecessor.json)
done
jq -c '.rows |= map({id,decoy_opener_index:.rival_your_index})' one-successor-rival.json > wrong-opener.json
run unverified-opener "$executable" next-authenticated "${one[@]:0:4}" wrong-opener.json "${one[5]}"
jq -e '
    ([.rows[].passes[].job_opener_receipt | select(.!=null)|.status] == ["ineligible"])
    and all(.rows[].passes[]; .job_successor_receipt == null)
' unverified-opener.json > unverified-opener.check

jq -c '.rows += .rows' one-successor-rival.json > duplicate.json
if "$executable" "$d11" next-authenticated "${one[@]:0:5}" duplicate.json > duplicate.out 2> duplicate.err; then
    exit 1
fi
test ! -s duplicate.out
rg 'empty or duplicate case id' duplicate.err
find . -type f ! -name finite.sha256 -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > finite.sha256
