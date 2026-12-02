#!/usr/bin/env bash
set -euo pipefail

writer=$(realpath "${1:?built writer root}")
prior=$(realpath "${2:?sealed #4245 run directory}")
recipe=$(realpath "$(dirname "$0")")
runs=$(dirname "$prior")
capture="$prior/capture/primary"
archived="$prior/results"
d11="$runs/20261121-orderfree-trunk/codex-reader/order-free-seed1.d11"
export UOR_FACT_READER="$runs/20261124-codex-factbind/reader/bin/native-fact-reader"
executable="$writer/target/release/statement-release"
predecessor="$writer/predecessor-statement-release"
(
    cd "$capture"
    echo '0aef67d598fb5c6a3957391ace42849e672ffed8f5d0b8e611e646fe751d0b69  CAPTURE.sha256' | sha256sum -c --quiet
    sha256sum -c --quiet CAPTURE.sha256 packets.sha256 raw.sha256
)
(
    cd "$archived"
    echo 'c7cc2b0bcb18a2514152c395aed152e317f16f7f995524cfea86c1b98c5499f6  raw.sha256' | sha256sum -c --quiet
    sha256sum -c --quiet raw.sha256
)
printf '%s  %s\n' 2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302 "$d11" \
    4f935d529d57c3c8e888d1326d19c987fc88e0f90fec30cad752d6f6d67a9e1c "$UOR_FACT_READER" |
    sha256sum -c --quiet
mkdir "$writer/finite"
cd "$writer/finite"
sha256sum "$d11" "$UOR_FACT_READER" "$executable" "$predecessor" \
    "$capture/CAPTURE.sha256" "$capture/packets.sha256" "$archived/raw.sha256" "$archived/job.json" > inputs.sha256
run() {
    local name=$1 binary=$2
    shift 2
    "$binary" "$d11" "$@" > "$name.json" 2> "$name.stderr"
    test ! -s "$name.stderr"
}
packets=(blind spans first-home pending rival successor-rival)
args=()
for packet in "${packets[@]}"; do args+=("$capture/$packet.json"); done
strip='del(.rows[].passes[].third_job_action_receipt)'
run predecessor "$predecessor" value-job "${args[@]}"
cmp predecessor.json "$archived/job.json"
run legacy "$executable" value-job "${args[@]}"
cmp legacy.json predecessor.json
for arm in native stop home; do
    run "$arm" "$executable" "third-action-$arm" "${args[@]}"
done
jq -c "$strip" native.json | cmp - predecessor.json

jq -n --slurpfile base predecessor.json --slurpfile native native.json --slurpfile stop stop.json \
    --slurpfile home home.json -f "$recipe/check-finite.jq" > matrix.json
jq -e '
    length == 64 and all(.[]; .pass)
    and ([.[] | select(.previous_stop)] | length) == 32
    and ([.[] | select(.native_after_home)] | length) == 28
    and ([.[] | select(.native_token == 1)] | length) == 4
    and ([.[] | select(.home_terminal == "cap")] | length) > 0
' matrix.json > matrix.check

id=$(jq -er 'first(.[] | select(.native_after_home and .home_terminal=="cap") | .id)' matrix.json)
boundary=$(jq -er --arg id "$id" '.[] | select(.id == $id) | .boundary' matrix.json)
entry=$(jq -er --arg id "$id" '.[] | select(.id == $id) | .entry' matrix.json)
one=()
for packet in "${packets[@]}"; do
    jq -c --arg id "$id" '.rows |= map(select(.id == $id))' "$capture/$packet.json" > "one-$packet.json"
    one+=("one-$packet.json")
done
for arm in native stop home; do
    jq -c --arg id "$id" '.rows |= map(select(.id == $id))' "$arm.json" > "case-$arm.json"
    run "$arm-cap-copy" "$executable" "finite-third-action-$arm" "${one[@]}" "$((boundary-1))"
    run "$arm-cap-period" "$executable" "finite-third-action-$arm" "${one[@]}" "$boundary"
    jq -e --argjson entry "$entry" --argjson cap "$((boundary-1))" '
        .rows[0] | .terminal == "cap" and (.passes | length) == 1
        and (.passes[0].steps | length) == $cap
        and .passes[0].steps[$entry].action == "job_value_entry"
        and .passes[0].steps[-1].active_after != null and (.passes[0].steps[-1].release_armed|not)
        and .passes[0].third_job_action_receipt == null
    ' "$arm-cap-copy.json" > "$arm-cap-copy.check"
    jq -e --argjson cap "$boundary" '
        .rows[0] | .terminal == "cap" and (.passes | length) == 1
        and (.passes[0].steps | length) == $cap
        and .passes[0].steps[-1].action == "continue" and .passes[0].steps[-1].emitted == 16
        and .passes[0].steps[-1].active_after == null and .passes[0].steps[-1].release_armed
        and .passes[0].third_job_action_receipt == null
    ' "$arm-cap-period.json" > "$arm-cap-period.check"
done

run home-cap-action "$executable" finite-third-action-home "${one[@]}" "$((boundary+1))"
jq -e --argjson b "$boundary" '
    .rows[0] | .terminal == "cap" and (.passes | length) == 1
    and (.passes[0].steps | length) == $b+1
    and .passes[0].third_job_action_receipt.index == $b
    and .passes[0].third_job_action_receipt.emitted == 617
    and .passes[0].third_job_action_receipt.pass_terminal == "cap"
    and .passes[0].third_job_action_receipt.next_lookup == null
    and .passes[0].third_job_action_receipt.next_step == null
' home-cap-action.json > home-cap-action.check

jq -c '.rows[].rival_your_index += 1' one-successor-rival.json > unverified-successor-rival.json
bad=("${one[@]:0:5}" unverified-successor-rival.json)
run unverified-prior "$predecessor" value-job "${bad[@]}"
for arm in native stop home; do
    run "$arm-unverified" "$executable" "third-action-$arm" "${bad[@]}"
    jq -c "$strip" "$arm-unverified.json" | cmp - unverified-prior.json
    jq -e '
       .rows[0].passes as $passes
       | ($passes|length) == 2
       and $passes[0].job_successor_receipt.status == "ineligible"
       and $passes[0].discarded and $passes[0].terminal == "exhausted"
       and $passes[0].exhaustion_retry.retry
       and $passes[1].job_successor_receipt == null
       and ($passes[1].discarded|not) and $passes[1].terminal == "cap"
       and all($passes[]; .job_value_entry_receipt == null
         and .third_job_action_receipt == null and .retry_policy == "selective")
    ' "$arm-unverified.json" > "$arm-unverified.check"
done

jq -n --slurpfile matrix matrix.json --arg id "$id" --argjson boundary "$boundary" '
    $matrix[0] as $m
    | {rows:($m|length), previous_two_sentence_stops:([$m[]|select(.previous_stop)]|length),
       verified_third_releases:([$m[]|select(.previous_stop|not)]|length),
       native_choices:([$m[]|select(.native_token!=null)]|group_by(.native_token)|map({token:.[0].native_token,n:length})),
       stop_own_literal_eos:([$m[]|select(.previous_stop|not)]|length),
       home_own_literal_opener:([$m[]|select(.previous_stop|not)]|length),
       native_suffix_matched_after_same_home_token:([$m[]|select(.native_after_home)]|length),
       home_terminals:([$m[]|select(.home_terminal!=null)]|group_by(.home_terminal)|map({terminal:.[0].home_terminal,n:length})),
       cap_and_unverified_fixture:{id:$id, boundary:$boundary},
       all_rows_checked:all($m[];.pass)}' > summary.json
find . -type f ! -name finite.sha256 -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > finite.sha256
