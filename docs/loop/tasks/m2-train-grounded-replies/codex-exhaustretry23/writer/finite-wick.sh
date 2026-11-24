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
sha256sum "$old"/capture/{blind-writer-input.json,source-spans.json,reference-with-history.json} \
    "$old"/results/{gated,wrong-gated,wrong-native}.json "$artifact" "$abstain" > inputs.sha256
jq --slurpfile refs "$old/capture/reference-with-history.json" '
  ($refs[0]|INDEX(.id)) as $r |
  map(.id as $id | .baseline.passes[0] as $p | $p.period_evidence as $e |
    {id:$id,clean_steps:($p.reply|length),boundary:(if $e then $p.steps[$e.period_index+1].emitted else null end),stop:$r[$id].terminal_action}) |
  group_by(if .boundary then [.boundary] else [null,.stop] end) | map(sort_by(.clean_steps,.id) | (first,last))' "$old/results/gated.json" > design.json
jq --slurpfile chosen design.json '.rows |= map(select(.id as $id | any($chosen[0][];.id==$id)))' \
    "$old/capture/blind-writer-input.json" > blind.json
run() {
    local exe=$1 mode=$2 packet=$3 label=$4
    "$exe" "$artifact" "$mode" both "$packet" > "$label.json" 2> "$label.stderr"
    test ! -s "$label.stderr"
}
exe="$writer/target/release/direct-retry-writer"
prior_exe="$prior/target/release/direct-retry-writer"
run "$prior_exe" suffix-wrong-native blind.json oracle
for arm in clean-gated clean-extra wrong-gated wrong-extra cap-gated cap-extra; do
    case "$arm" in
        clean-gated) mode=period-gated; prior_raw=gated ;;
        clean-extra) mode=exhaust-clean ;;
        wrong-gated) mode=suffix-wrong-gated; prior_raw=wrong-gated ;;
        wrong-extra) mode=exhaust-wrong ;;
        cap-gated) mode=cap21-gated ;;
        cap-extra) mode=cap21-exhaust ;;
    esac
    run "$exe" "$mode" blind.json "$arm"
    run "$exe" "$mode" blind.json "$arm-replay"
    cmp "$arm.json" "$arm-replay.json"
    run "$exe" "$mode" "$abstain" "abstain-$arm"
    cmp abstain-clean-gated.json "abstain-$arm.json"
    if [[ "$arm" == clean-gated || "$arm" == wrong-gated ]]; then
        run "$prior_exe" "$mode" blind.json "predecessor-$arm"
        cmp "$arm.json" "predecessor-$arm.json"
        jq -c --slurpfile cases design.json 'map(select(.id as $id|any($cases[0][];.id==$id)))' "$old/results/$prior_raw.json" > "$arm.compact.json"
        jq -c . "$arm.json" | cmp - "$arm.compact.json"
    fi
done
jq -c --slurpfile cases design.json 'map(select(.id as $id|any($cases[0][];.id==$id)))' "$old/results/wrong-native.json" > oracle.compact.json
jq -c . oracle.json | cmp - oracle.compact.json
jq -e 'length==1 and .[0].baseline.passes==[] and .[0].home_locator.admitted_start==null' abstain-clean-gated.json > abstain.check
jq -es --slurpfile gold "$old/capture/reference-with-history.json" -f "$recipe/check-writer.jq" \
  clean-gated.json clean-extra.json wrong-gated.json wrong-extra.json cap-gated.json cap-extra.json oracle.json > cases.json
find . -type f ! -name finite.sha256 -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > finite.sha256
