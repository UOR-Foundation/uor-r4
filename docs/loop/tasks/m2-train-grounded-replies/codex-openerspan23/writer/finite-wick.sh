#!/usr/bin/env bash
set -euo pipefail
writer=$(realpath "${1:?built writer root}")
prior=$(realpath "${2:?sealed preceding writer root}")
old=$(dirname "$prior")
recipe=$(realpath "$(dirname "$0")")
artifact=$(awk 'NR==2 {print $2}' "$old/capture/frozen-inputs.sha256")
abstain=$(awk '$2 ~ /\/abstain.json$/ {print $2}' "$prior/finite/inputs.sha256")
mkdir "$writer/finite"
cd "$writer/finite"
(cd "$writer" && sha256sum -c --quiet executables.sha256)
(cd "$old/capture" && sha256sum -c --quiet CAPTURE.sha256 frozen-inputs.sha256)
(cd "$old/results" && sha256sum -c --quiet raw.sha256)
(cd "$old/recount" && sha256sum -c --quiet recount.sha256)
sha256sum "$old"/capture/{blind-writer-input.json,original-openers.json,reference-with-history.json} \
    "$old/results/next.json" "$old/recount/next.jsonl" "$artifact" "$abstain" > inputs.sha256
jq -s --slurpfile refs "$old/capture/original-openers.json" '
  ($refs[0]|INDEX(.id)) as $r | group_by([.retry,.stop])
  | map(sort_by($r[.id].assistant_you_at,.id) | (first,last)) | map({id,stop,retry})' \
  "$old/recount/next.jsonl" > design.json
jq --slurpfile chosen design.json '.rows |= map(select(.id as $id | any($chosen[0][];.id==$id)))' \
    "$old/capture/blind-writer-input.json" > blind.json
run() {
    local exe=$1 mode=$2 packet=$3 label=$4
    "$exe" "$artifact" "$mode" both "$packet" > "$label.json" 2> "$label.stderr"
    test ! -s "$label.stderr"
}
run "$prior/target/release/direct-retry-writer" pending-assistant-next blind.json predecessor
exe="$writer/target/release/direct-retry-writer"
for arm in native span wrong stale; do
    case "$arm" in
        native) mode=pending-assistant-next ;;
        span) mode=pending-assistant-span ;;
        wrong) mode=pending-assistant-span-rival ;;
        stale) mode=pending-assistant-span-stale ;;
    esac
    run "$exe" "$mode" blind.json "$arm"
    run "$exe" "$mode" blind.json "$arm-replay"
    cmp "$arm.json" "$arm-replay.json"
    run "$exe" "$mode" "$abstain" "abstain-$arm"
    cmp abstain-native.json "abstain-$arm.json"
done
cmp native.json predecessor.json
jq -c --slurpfile cases design.json 'map(select(.id as $id|any($cases[0][];.id==$id)))' "$old/results/next.json" > old.compact.json
jq -c . native.json | cmp - old.compact.json
jq -e 'length==1 and .[0].baseline.passes==[] and .[0].home_locator.admitted_start==null' abstain-native.json > abstain.check
jq -es --slurpfile refs "$old/capture/original-openers.json" --slurpfile gold "$old/capture/reference-with-history.json" -f "$recipe/check-writer.jq" \
    native.json span.json wrong.json stale.json > cases.json
# Perturb only the last token in the historical opener at its truth-side address, keeping "You live".
jq --slurpfile r cases.json '.rows |= map(. as $row | $r[0][] | select(.id==$row.id and .reached)
    | .endpoint as $at | $row | .prompt[$at]=2097)' blind.json > mismatch-unbound.json
mkdir ordinary-tool
stock="$prior/source/docs/labs/question-causal-state/ordinary"
sed "s|../../../../crates/uor-r4-integer|$prior/source/crates/uor-r4-integer|" "$stock/Cargo.toml" > ordinary-tool/Cargo.toml
cp "$stock/Cargo.lock" ordinary-tool/Cargo.lock
cp "$recipe/finite-ordinary.rs" ordinary-tool/main.rs
export PATH="$HOME/.cargo/bin:$PATH"
CARGO_TARGET_DIR="$writer/ordinary-target" cargo build --release --offline --locked --manifest-path ordinary-tool/Cargo.toml > ordinary-build.log 2>&1
"$writer/ordinary-target/release/trace-ordinary-reader" "$artifact" mismatch-unbound.json > mismatch-blind.json

run "$exe" pending-assistant-next mismatch-blind.json mismatch-native
run "$exe" pending-assistant-span mismatch-blind.json mismatch-span
run "$exe" pending-assistant-span mismatch-blind.json mismatch-replay
cmp mismatch-span.json mismatch-replay.json
jq -es '.[0] as $native | .[1] as $span | ($span|length)==4 and
    all(range(0;4); . as $k | $span[$k] as $s | $s.baseline.passes[0].assistant_span as $e |
    $e.status=="source_unverified" and ($e.span_verified|not) and ($e.released|not)
    and ($s|del(.baseline.passes[].assistant_span))==$native[$k])' mismatch-native.json mismatch-span.json > mismatch.check
find . -type f ! -name finite.sha256 -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > finite.sha256
