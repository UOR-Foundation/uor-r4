#!/usr/bin/env bash
# Independently rerun only the previously captured archived pair, before held candidate access.
set -euo pipefail
r=$(realpath "${1:?run root}")
out=$(realpath -m "${2:?new finite calibration directory}")
g="$r/grade"
prior="$(dirname "$r")/20261124-codex-posthomerelease"
c="$r/capture/calibration"
old="$prior/writer/target/release/statement-release"
candidate="$r/writer/target/release/statement-release"
d11=$(awk '$2 ~ /[.]d11$/ {print $2}' "$prior/results/runtime.sha256")
export UOR_FACT_READER="$(dirname "$r")/20261124-codex-factbind/reader/bin/native-fact-reader"
test "$(findmnt -n -o FSTYPE --target "$r")" = zfs
mkdir "$out"
mkdir "$out/input" "$out/raw" "$out/crossed"
sha256sum "$old" "$candidate" "$d11" "$UOR_FACT_READER" > "$out/runtime.sha256"
(cd "$c" && sha256sum --quiet --strict -c calibration.sha256 calibration-rival.sha256)
jq -e --slurpfile blind "$c/blind.json" --slurpfile rival "$c/rival.json"   -f "$g/fixture-reference.jq" "$prior/capture/v2/primary/reference.json" > "$out/input/reference.json"
for file in blind spans first-home pending rival; do
  jq -e --slurpfile ref "$out/input/reference.json" '
    ($ref[0].rows|map(.id)) as $ids | (.rows|INDEX(.id)) as $source |
    {rows:[$ids[]|$source[.]]} | select(all(.rows[];.!=null))
  ' "$c/$file.json" > "$out/input/$file.json"
done
jq '{rows:[.rows[].opener]}' "$out/input/reference.json" > "$out/input/opener-reference.json"
args=("$out/input/blind.json" "$out/input/spans.json" "$out/input/first-home.json" "$out/input/pending.json")
rival="$out/input/rival.json"
run() {
  local path=$1
  shift
  "$@" > "$path.json" 2> "$path.stderr"
}
run "$out/raw/predecessor" "$old" "$d11" controlled "${args[@]}"
jq -e --slurpfile ref "$out/input/reference.json"   '(.rows|INDEX(.id)) as $saved|{rows:[$ref[0].rows[].id|$saved[.]]}' "$c/prior-only.json" > "$out/capture-calibration.filtered.json"
jq -en --slurpfile a "$out/raw/predecessor.json" --slurpfile b "$out/capture-calibration.filtered.json"   '$a==$b' > "$out/prior-replay.check"
for arm in native authenticated wrong-address; do
  run "$out/raw/$arm" "$candidate" "$d11" "job-$arm" "${args[@]}" "$rival"
done
"$g/score.sh" "$out/input" "$out/raw" "$out/scores" "$r/shared"
jq -e '
  (map(select(.pending=="stop"))[0]) as $stop |
  (map(select(.pending=="job"))[0]) as $job |
  all($stop.arms[]; .returned.exact) and
  $job.arms.authenticated.first.third.opener.authentic_address and
  $job.arms["wrong-address"].first.third.opener.decoy_address and
  ($job.arms["wrong-address"].first.third.opener.authentic_address|not) and
  all([$job.arms.authenticated,$job.arms["wrong-address"]][];
      .first.discarded and .first.third.successor.exhausted_before_emit and
      .returned.discarded==false and (.returned.third.opener.receipt==null)) and
  ($job.opener_reference.decoy_successor_token_id!=$job.opener_reference.assistant_successor_token_id)
' "$out/scores/rows.json" > "$out/actual-controls.check"
jq '.rows|=map(.job as $job|.job=.home|.home=$job)' "$out/input/spans.json" > "$out/crossed/spans.json"
cross=("$out/input/blind.json" "$out/crossed/spans.json" "$out/input/first-home.json" "$out/input/pending.json")
run "$out/crossed/predecessor" "$old" "$d11" controlled "${cross[@]}"
run "$out/crossed/authenticated" "$candidate" "$d11" job-authenticated "${cross[@]}" "$rival"
jq -en --slurpfile a "$out/crossed/predecessor.json" --slurpfile b "$out/crossed/authenticated.json" '
  {predecessor_matches_declared_spans:any($a[0].rows[].passes[]; .post_home_receipt!=null),
   candidate_may_select_on_swapped_valid_declared_spans:
     any($b[0].rows[].passes[]; .job_opener_receipt.status=="selected")}
' > "$out/crossed/observed.json"
for file in blind reference first-home pending rival opener-reference; do
  cp "$out/input/$file.json" "$out/crossed/$file.json"
done
if "$g/score.sh" "$out/crossed" "$out/raw" "$out/crossed/grade" "$r/shared" > "$out/crossed/grader.out" 2> "$out/crossed/grader.err"; then
  echo "grader accepted crossed original job and home span declarations" >&2
  exit 1
fi
rg -Fq 'capture sidecars/gold/source identity' "$out/crossed/grader.err"
budget=$(jq -er '[.rows[]|.home_period+1]|unique|select(length==1)|.[0]' "$out/input/reference.json")
run "$out/cap-before-home-period" "$candidate" "$d11" finite-job-authenticated "${args[@]}" "$rival" "$((budget-1))"
jq -e --argjson limit "$((budget-1))" '
  all(.rows[].passes[]; .terminal=="cap" and (.steps|length)==$limit and
      .post_home_receipt==null and .job_opener_receipt==null and
      .steps[-1].release_armed==false and all(.steps[];.raw[0]!=11))
' "$out/cap-before-home-period.json" > "$out/no-trigger.check"
run "$out/cap-at-period" "$candidate" "$d11" finite-job-authenticated "${args[@]}" "$rival" "$budget"
run "$out/cap-one-past-period" "$candidate" "$d11" finite-job-authenticated "${args[@]}" "$rival" "$((budget+1))"
jq -e --slurpfile ref "$out/input/reference.json" '
  ($ref[0].rows|INDEX(.id)) as $refs |
  all(.rows[]; . as $r |
    if $refs[.id].pending=="stop" then
      .passes[-1].terminal=="eos" and .passes[-1].reply[-1]==1 and .passes[-1].job_opener_receipt==null
    else
      .passes[-1].terminal=="cap" and .passes[-1].steps[-1].raw[0]==11 and
      .passes[-1].job_opener_receipt.status=="selected" and .passes[-1].exhaustion==null end)
' "$out/cap-one-past-period.json" > "$out/cap-one-past-period.check"
cap_check() {
  local raw=$1
  jq -e --argjson budget "$budget" -L "$g"     --slurpfile vocab <(jq '.model.vocab|to_entries|map({key:(.value|tostring),value:.key})|from_entries' "$r/shared/tokenizer.json")     --slurpfile donor "$r/shared/donors.json" --slurpfile reference "$out/input/reference.json"     --slurpfile source "$out/input/opener-reference.json" -f "$g/cap-calibration.jq" "$raw"
}
cap_check "$out/cap-at-period.json" > "$out/cap.json"
jq --slurpfile actual "$out/raw/authenticated.json" '
  ($actual[0].rows|INDEX(.id)) as $b | .rows |= map(
    ($b[.id].passes[0]) as $real |
    .passes[-1].post_home_receipt=$real.post_home_receipt |
    .passes[-1].job_opener_receipt=$real.job_opener_receipt)
' "$out/cap-at-period.json" > "$out/cap-forged-receipts.json"
if cap_check "$out/cap-forged-receipts.json" > "$out/cap-forged-receipts.out" 2> "$out/cap-forged-receipts.err"; then
  echo "grader accepted ejected opener or EOS receipt at the token cap" >&2
  exit 1
fi
"$g/reject-mutations.sh" "$out" "$r/shared"
sha256sum --quiet --strict -c "$out/runtime.sha256"
(cd "$out" && find . -type f ! -name packet.tmp -print0 | sort -z | xargs -0 sha256sum > packet.tmp &&
  mv packet.tmp CALIBRATION.sha256 && sha256sum --quiet --strict -c CALIBRATION.sha256)
