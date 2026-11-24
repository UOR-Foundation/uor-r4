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
sha256sum "$old"/capture/{blind-writer-input.json,conditions.json,reference-with-history.json,source-spans.json} \
  "$old"/results/{clean-on,persistent-on,transient-on}.json "$artifact" "$abstain" > inputs.sha256
jq --slurpfile refs "$old/capture/conditions.json" --slurpfile gold "$old/capture/reference-with-history.json" '
  ($refs[0]|INDEX(.id)) as $r | ($gold[0]|INDEX(.id)) as $g |
  map(.id as $id | {id:$id, pair:$r[$id].terminal_pair, stop:$r[$id].terminal_action,
      owed:$g[$id].owed,gated:(.baseline.passes[0].period_evidence!=null)}) |
  group_by(.pair) | group_by([.[0].owed,.[0].gated]) | map(sort_by(.[0].pair) | first[])' \
  "$old/results/clean-on.json" > design.json
jq --slurpfile chosen design.json '.rows |= map(select(.id as $id | any($chosen[0][];.id==$id)))' \
    "$old/capture/blind-writer-input.json" > blind.json
jq '{rows: [.rows[]|{id,prompt}]}' blind.json > matching.json.input
jq --slurpfile design design.json '
  (.rows|INDEX(.id)) as $rows |
  {rows:[$design[0][] as $s | $design[0][]|select(.pair==$s.pair and .id!=$s.id)|
      {id:$s.id,prompt:$rows[.id].prompt}]} ' blind.json > wrong.json.input
# A distinct valid token in the first user job value leaves the last user clause intact.
jq '{rows:[.rows[] | .job_entry_start as $j | {id,prompt} | .prompt[$j] |= (if .==300 then 301 else 300 end)]}' \
   blind.json > different-context.json.input
# Same clause, tokens and action, but shifted one physical address on the donor tape.
jq '{rows:[.rows[] | .job_entry_start as $j | {id,prompt:(.prompt[:$j]+[300]+.prompt[$j:])}]}' \
   blind.json > shifted.json.input
jq '{rows:[.rows[]|{id,prompt:[0,1]}]}' blind.json > invalid.json.input
run() {
    local exe=$1 mode=$2 packet=$3 label=$4
    shift 4
    "$exe" "$artifact" "$mode" both "$packet" "$@" > "$label.json" 2> "$label.stderr"
    test ! -s "$label.stderr"
}
exe="$writer/target/release/direct-retry-writer"
prior_exe="$prior/target/release/direct-retry-writer"
run "$prior_exe" mismatch-transient blind.json prior-transient
run "$prior_exe" mismatch-persistent blind.json prior-persistent
run "$prior_exe" mismatch-clean blind.json prior-clean
for arm in clean persistent verified wrong matching-sidecar different-context shifted missing invalid; do
    args=()
    case "$arm" in
        clean) mode=preemit-clean ;;
        persistent) mode=mismatch-persistent ;;
        verified) mode=preemit-verified ;;
        wrong) mode=preemit-wrong; args=(wrong.json.input) ;;
        matching-sidecar) mode=preemit-wrong; args=(matching.json.input) ;;
        different-context|shifted|invalid) mode=preemit-wrong; args=("$arm.json.input") ;;
        missing) mode=preemit-wrong ;;
    esac
    run "$exe" "$mode" blind.json "$arm" "${args[@]}"
    run "$exe" "$mode" blind.json "$arm-replay" "${args[@]}"
    cmp "$arm.json" "$arm-replay.json"
    run "$exe" "$mode" "$abstain" "abstain-$arm"
    cmp abstain-clean.json "abstain-$arm.json"
done
cmp clean.json prior-clean.json
cmp persistent.json prior-persistent.json
cmp verified.json matching-sidecar.json
cmp verified.json different-context.json
for name in clean persistent transient; do
    jq -c --slurpfile cases design.json 'map(select(.id as $id|any($cases[0][];.id==$id)))' "$old/results/$name-on.json" > "historical-$name.json"
    jq -c . "prior-$name.json" | cmp - "historical-$name.json"
done
jq -e 'length==1 and .[0].baseline.passes==[] and .[0].home_locator.admitted_start==null' abstain-clean.json > abstain.check
jq -es --slurpfile design design.json --slurpfile gold "$old/capture/reference-with-history.json" --slurpfile refs "$old/capture/conditions.json" -f "$recipe/check-writer.jq" \
    clean.json persistent.json verified.json wrong.json shifted.json missing.json invalid.json prior-transient.json > cases.json
find . -type f ! -name finite.sha256 -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > finite.sha256
