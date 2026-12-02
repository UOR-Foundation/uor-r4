#!/usr/bin/env bash
set -euo pipefail

observer=$(realpath "${1:?observer build directory}")
capture=$(realpath "${2:?capture packet directory}")
baseline=$(realpath "${3:?primary raw output directory}")
output=$(realpath "${4:?empty observer output directory}")
runs=$(realpath "$observer/../../..")
d11="$runs/20261121-orderfree-trunk/codex-reader/order-free-seed1.d11"
export UOR_FACT_READER="$runs/20261124-codex-factbind/reader/bin/native-fact-reader"
executable="$observer/target/release/statement-release"
(cd "$observer" && sha256sum -c --quiet OBSERVER.sha256)
cd "$output"
test "$(findmnt -n -o FSTYPE --target "$output")" = zfs
test ! -e observations.sha256
for arm in authenticated wrong-address; do
    test ! -e "$arm.json"
    "$executable" "$d11" "job-$arm" "$capture"/{blind,spans,first-home,pending,rival}.json \
        > "$arm.json" 2> "$arm.stderr"
    test ! -s "$arm.stderr"
    jq -c 'del(.rows[].passes[].job_opener_receipt.successor_lookup)' "$arm.json" |
        cmp - "$baseline/$arm.json"
    jq -c '
        [.rows[].passes[].job_opener_receipt | select(.status == "selected") |
         {arm, observed:.successor_lookup} | {
            arm, native_ahead: .observed.native_ahead,
            source_before_native_ceiling: (if .observed == null then null
                else .observed.candidate_address < .observed.native_ceiling end),
            effective_forms: .observed.effective_forms,
            native_next_reachable: (if .observed == null then null
                else .observed.native_next != null end),
            native_held_winner: .observed.held_winner,
            native_ladder_winner: .observed.ladder_winner
         }] | group_by(.) | map({observation: .[0], count: length})
    ' "$arm.json" > "$arm-summary.json"
done
sha256sum "$observer/OBSERVER.sha256" "$d11" "$UOR_FACT_READER" \
    "$capture"/{blind,spans,first-home,pending,rival}.json \
    "$baseline"/{authenticated,wrong-address}.json > inputs.sha256
sha256sum inputs.sha256 {authenticated,wrong-address}{,-summary}.json \
    {authenticated,wrong-address}.stderr > observations.sha256
