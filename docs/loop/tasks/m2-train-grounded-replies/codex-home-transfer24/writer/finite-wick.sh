#!/usr/bin/env bash
set -euo pipefail

writer=$(realpath "${1:?built writer root}")
prior=$(realpath "${2:?sealed third-job-action run}")
recipe=$(realpath "$(dirname "$0")")
runs=$(dirname "$prior")
packets="$prior/capture/primary"
d11="$runs/20261121-orderfree-trunk/codex-reader/order-free-seed1.d11"
export UOR_FACT_READER="$runs/20261124-codex-factbind/reader/bin/native-fact-reader"
executable="$writer/target/release/statement-release"

(
    cd "$packets"
    echo 'aeff1a19b4c00da48a4258a9424d3e4f15b0151401afc92b1c30a8b510bab703  CAPTURE.sha256' | sha256sum -c --quiet
    sha256sum -c --quiet CAPTURE.sha256 packets.sha256
)
(
    cd "$prior/results"
    echo 'd8baa4615e33ca3b410e63c0bed13dc18f41a27b22366aa69816c7c7204a942f  raw.sha256' | sha256sum -c --quiet
    sha256sum -c --quiet raw.sha256
)
printf '%s  %s\n' 2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302 "$d11" \
    4f935d529d57c3c8e888d1326d19c987fc88e0f90fec30cad752d6f6d67a9e1c "$UOR_FACT_READER" |
    sha256sum -c --quiet
mkdir "$writer/finite"
cd "$writer/finite"
sha256sum "$d11" "$UOR_FACT_READER" "$executable" "$packets/CAPTURE.sha256" "$packets/packets.sha256" \
    "$prior/results/raw.sha256" > inputs.sha256
run() {
    local name=$1
    shift
    "$executable" "$d11" "$@" > "$name.json" 2> "$name.stderr"
    test ! -s "$name.stderr"
}
packet_names=(blind spans first-home pending rival successor-rival)
args=()
for packet in "${packet_names[@]}"; do args+=("$packets/$packet.json"); done
jq -c --slurpfile manifest "$packets/manifest.json" '
    ([$manifest[0][]|select(.release_action=="home")|.id]|INDEX(.)) as $ids
    | .rows |= map(select(.id|in($ids)))
' "$packets/reference.json" > home-reference.json
strip='del(.rows[].passes[].fourth_home_transfer_receipt)'
for arm in native entry eos both decoy; do
    run "$arm" "fourth-home-$arm" "${args[@]}"
    run "$arm-stop" "fourth-home-$arm-stop" "${args[@]}"
    jq -c "$strip" "$arm-stop.json" | cmp - "$prior/results/stop.json"
    jq -e 'all(.rows[].passes[]; .fourth_home_transfer_receipt == null)' "$arm-stop.json" > "$arm-stop.check"
done
jq -c "$strip" native.json | cmp - "$prior/results/home.json"
jq -n --slurpfile reference home-reference.json --slurpfile spans "$packets/spans.json" \
    --slurpfile native native.json --slurpfile entry entry.json --slurpfile eos eos.json \
    --slurpfile both both.json --slurpfile decoy decoy.json -f "$recipe/check-finite.jq" > matrix.json
jq -e '
    length == 32 and ([.[]|select(.black)]|length)==4
    and all(.[]; .prior_steps_unchanged and .native_black_partial and
       (.native_physical|not) and .entry_token_alignment and .entry_physical and .entry_no_controlled_eos and
       (.eos_physical|not) and .eos_gate and .both_exact and .both_physical and .both_terminal_gate and
       .both_physical_addresses and .decoy_starts_at_wrong_equal_color and .decoy_physical_addresses and
       .decoy_no_eos_control)
' matrix.json > matrix.check

id=$(jq -er 'first(.[]|select(.black|not)|.id)' matrix.json)
period=$(jq -er --arg id "$id" '.[]|select(.id==$id)|.fourth_period' matrix.json)
entry=$(jq -er --arg id "$id" '.[]|select(.id==$id)|.fourth_entry' matrix.json)
one=()
for packet in "${packet_names[@]}"; do
    jq -c --arg id "$id" '.rows |= map(select(.id == $id))' "$packets/$packet.json" > "one-$packet.json"
    one+=("one-$packet.json")
done

run cap-opener finite-fourth-home-both "${one[@]}" "$((entry-1))"
run cap-copy finite-fourth-home-both "${one[@]}" "$period"
run cap-period finite-fourth-home-both "${one[@]}" "$((period+1))"
run cap-eos finite-fourth-home-both "${one[@]}" "$((period+2))"
jq -e '.rows[0] | .terminal=="cap" and .passes[0].fourth_home_transfer_receipt.status=="opening"' cap-opener.json > cap-opener.check
jq -e '.rows[0] | .terminal=="cap" and .passes[0].fourth_home_transfer_receipt.status=="copying"' cap-copy.json > cap-copy.check
jq -e '.rows[0] | .terminal=="cap" and (.passes[0].fourth_home_transfer_receipt |
    .status=="verified_period" and .physical_through_period and .terminal_step==null)' cap-period.json > cap-period.check
jq -e '.rows[0] | .terminal=="eos" and .passes[0].steps[-1].action=="fourth_home_eos"' cap-eos.json > cap-eos.check

jq -c '.rows[].rival_your_index += 1' one-successor-rival.json > unverified-successor-rival.json
bad=("${one[@]:0:5}" unverified-successor-rival.json)
run unverified fourth-home-both "${bad[@]}"
jq -e '.rows[0].passes | length==2 and .[0].discarded and .[0].exhaustion_retry.retry
    and all(.[]; .fourth_home_transfer_receipt == null)' unverified.json > unverified.check
run both-reload fourth-home-both "${args[@]}"
cmp both.json both-reload.json

jq --arg id "$id" --argjson period "$period" '
  {home_requests:length, duplicate_load_byte_identical:true, stop_streams_byte_identical_to_predecessor:5,
   native_stream_byte_identical_to_predecessor:true, opening_and_first_three_copies_identical:all(.[];.prior_steps_unchanged),
   black_wrong_period:[.[]|select(.black)]|length,
   native_aligned_through_period:([.[]|select(.native_token_alignment)]|length),
   eos_only_aligned_through_period:([.[]|select(.eos_token_alignment)]|length),
   entry_physical:([.[]|select(.entry_physical)]|length),
   both_physical_and_exact:([.[]|select(.both_physical and .both_exact)]|length),
   decoy_job_period_rejected:([.[]|select(.decoy_physical_addresses and .decoy_no_eos_control)]|length),
   cap_and_unverified_fixture:{id:$id, fourth_period:$period}}
' matrix.json > summary.json
find . -type f ! -name finite.sha256 -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > finite.sha256
