#!/usr/bin/env bash
set -euo pipefail

writer=$(realpath "${1:?writer root}")
prior=$(realpath "${2:?sealed #4240 writer root}")
capture=$(realpath "${3:?sealed archived decoy calibration directory}")
recipe=$(realpath "$(dirname "$0")")
old=$(dirname "$prior")
runs=$(dirname "$old")
d11="$runs/20261121-orderfree-trunk/codex-reader/order-free-seed1.d11"
export UOR_FACT_READER="$runs/20261124-codex-factbind/reader/bin/native-fact-reader"
executable="$writer/target/release/statement-release"
preceding="$prior/target/release/statement-release"

(cd "$prior" && sha256sum -c --quiet CANDIDATE.sha256 executable.sha256)
(cd "$capture" && sha256sum -c --quiet calibration.sha256 calibration-rival.sha256)
(cd "$old/capture/v2/primary" && sha256sum -c --quiet packets.sha256)
(cd "$old/results" && sha256sum -c --quiet raw.sha256)
mkdir "$writer/finite"
cd "$writer/finite"
sha256sum "$d11" "$UOR_FACT_READER" "$executable" "$preceding" "$prior/CANDIDATE.sha256" \
    "$capture/calibration.sha256" "$capture/calibration-rival.sha256" \
    "$old/capture/v2/primary/packets.sha256" "$old/results/raw.sha256" > inputs.sha256

run() {
    local name=$1 binary=$2
    shift 2
    "$binary" "$d11" "$@" > "$name.json" 2> "$name.stderr"
    test ! -s "$name.stderr"
}

bl="$capture/blind.json"
sp="$capture/spans.json"
first="$capture/first-home.json"
pending="$capture/pending.json"
rival="$capture/rival.json"
original="$old/capture/v2/primary"
strip_new='del(.rows[].passes[].job_opener_receipt)'

run predecessor "$preceding" controlled "$bl" "$sp" "$first" "$pending" &
prior_pid=$!
for arm in native authenticated wrong-address; do
    run "$arm" "$executable" "job-$arm" "$bl" "$sp" "$first" "$pending" "$rival" &
    case "$arm" in
        native) native_pid=$! ;;
        authenticated) auth_pid=$! ;;
        wrong-address) wrong_pid=$! ;;
    esac
done
failed=0
for pid in "$prior_pid" "$native_pid" "$auth_pid" "$wrong_pid"; do wait "$pid" || failed=1; done
test "$failed" = 0
cmp predecessor.json "$capture/prior-only.json"
jq -c "$strip_new" native.json | cmp - predecessor.json
reload_pids=()
for arm in native authenticated wrong-address; do
    run "$arm-reload" "$executable" "job-$arm" "$bl" "$sp" "$first" "$pending" "$rival" &
    reload_pids+=("$!")
done
run legacy-original "$executable" controlled \
    "$original/blind.json" "$original/spans.json" "$original/first-home.json" "$original/pending.json" &
reload_pids+=("$!")
for pid in "${reload_pids[@]}"; do wait "$pid" || failed=1; done
test "$failed" = 0
for arm in native authenticated wrong-address; do
    cmp "$arm.json" "$arm-reload.json"
done
cmp legacy-original.json "$old/results/correct.json"
for arm in native authenticated wrong-address; do
    jq --slurpfile baseline predecessor.json -e '
        ($baseline[0].rows | INDEX(.id)) as $old |
        [.rows[] | select($old[.id].passes[-1].post_home_receipt.pending == "stop") |
         . as $row | (.passes |= map(del(.job_opener_receipt))) == $old[$row.id]
         and all($row.passes[]; .job_opener_receipt == null)] |
        length == 32 and all(.[]; .)' "$arm.json" > "$arm-stop.check"
done

jq -n -e --slurpfile blind "$bl" --slurpfile spans "$sp" --slurpfile rival "$rival" \
    --slurpfile baseline predecessor.json --slurpfile native native.json \
    --slurpfile authenticated authenticated.json --slurpfile wrong wrong-address.json \
    -f "$recipe/check-finite.jq" > matrix.json

id=$(jq -r '.cases[0].id' matrix.json)
boundary=$(jq -r '.cases[0].index' matrix.json)
for packet in blind spans first-home pending rival; do
    jq -c --arg id "$id" '.rows |= map(select(.id == $id))' "$capture/$packet.json" > "one-$packet.json"
done
one=(one-blind.json one-spans.json one-first-home.json one-pending.json one-rival.json)
run cap-before "$executable" finite-job-authenticated "${one[@]}" "$boundary"
run cap-after "$executable" finite-job-authenticated "${one[@]}" "$((boundary+1))"
jq -e --argjson i "$boundary" '
    .rows[0] | .terminal == "cap" and
    (.passes[-1].steps | length) == $i and .passes[-1].steps[-1].release_armed and
    all(.passes[]; .job_opener_receipt == null)
' cap-before.json > cap-before.check
jq -e --argjson i "$boundary" '
    .rows[0] | .terminal == "cap" and
    .passes[-1].job_opener_receipt.status == "selected" and
    .passes[-1].steps[-1].index == $i and .passes[-1].steps[-1].action == "job_opener_next"
' cap-after.json > cap-after.check

jq -c '.rows[].decoy_opener_index += 1' one-rival.json > wrong-token.json
for arm in authenticated wrong-address; do
    run "$arm-ineligible" "$executable" "job-$arm" "${one[@]:0:4}" wrong-token.json
    jq -e '[.rows[].passes[].job_opener_receipt | select(.!=null) | .status] == ["ineligible"]' \
        "$arm-ineligible.json" > "$arm-ineligible.check"
    jq -c "$strip_new" "$arm-ineligible.json" |
        cmp - <(jq -c --arg id "$id" '.rows |= map(select(.id == $id))' predecessor.json)
done

jq -c '.rows += .rows' one-rival.json > duplicate.json
if "$executable" "$d11" job-authenticated "${one[@]:0:4}" duplicate.json > duplicate.out 2> duplicate.err; then
    exit 1
fi
test ! -s duplicate.out
rg 'empty or duplicate case id' duplicate.err
find . -type f ! -name finite.sha256 -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > finite.sha256
