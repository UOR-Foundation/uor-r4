#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?Wick run root}")
out=$(realpath -m "${2:?new finite calibration directory}")
g="$r/grade"
prior="$(dirname "$r")/20261124-codex-jobopener"
c="$r/capture/calibration"
old="$prior/writer/target/release/statement-release"
candidate="$r/writer/target/release/statement-release"
d11=$(awk '$2 ~ /[.]d11$/ {print $2}' "$prior/results/runtime.sha256")
export UOR_FACT_READER
UOR_FACT_READER=$(awk '$2 ~ /native-fact-reader$/ {print $2}' "$prior/results/runtime.sha256")
test "$(findmnt -n -o FSTYPE --target "$r")" = zfs
test ! -e "$r/results"
mkdir "$out"
mkdir "$out/input" "$out/raw" "$out/caps"
sha256sum "$old" "$candidate" "$d11" "$UOR_FACT_READER" > "$out/runtime.sha256"
(cd "$c" && sha256sum --quiet --strict -c calibration.sha256)
# One complete pair drawn from the archived, label-augmented ordinary panel. No held input.
for file in reference blind spans first-home pending rival opener-reference successor-rival successor-reference; do
  jq -e --slurpfile original "$c/reference.json" '
    $original[0].rows[0].pair as $pair |
    [$original[0].rows[] | select(.pair==$pair)|.id] as $ids |
    (.rows|INDEX(.id)) as $source |
    {rows:[$ids[]|$source[.]]} | select((.rows|length)==2 and all(.rows[];.!=null))
  ' "$c/$file.json" > "$out/input/$file.json"
done
fixed=("$out/input/blind.json" "$out/input/spans.json" "$out/input/first-home.json" "$out/input/pending.json" "$out/input/rival.json")
successor="$out/input/successor-rival.json"
run() {
  local path=$1
  shift
  "$@" > "$path.json" 2> "$path.stderr"
}
run "$out/raw/predecessor" "$old" "$d11" job-authenticated "${fixed[@]}"
jq -e --slurpfile ref "$out/input/reference.json" '
  (.rows|INDEX(.id)) as $saved | {rows:[$ref[0].rows[].id|$saved[.]]}
' "$c/prior-authenticated.json" > "$out/archived-baseline.json"
jq -en --slurpfile a "$out/raw/predecessor.json" --slurpfile b "$out/archived-baseline.json" '$a==$b' > "$out/archived-baseline.check"
for arm in native authenticated wrong-address; do
  run "$out/raw/$arm" "$candidate" "$d11" "next-$arm" "${fixed[@]}" "$successor"
done
"$g/score.sh" "$out/input" "$out/raw" "$out/scores" "$r/shared"
jq -e '
  (map(select(.pending=="stop"))[0]) as $stop |
  (map(select(.pending=="job"))[0]) as $job |
  all($stop.arms[]; .first.exact and .returned.exact and .first.posts_home.status=="selected") and
  all($job.arms[]; .first.third.opener.authentic_address and .first.home_through_period) and
  ($job.arms.native.first.third.successor.exhausted_before_emit) and
  ($job.arms.authenticated.first.third.successor |
    .literal_job and .authentic_address and .selected_address and .receipt.source_successor_token==435) and
  ($job.arms["wrong-address"].first.third.successor |
    .literal_job and .rival_address and .selected_address and (.authentic_address|not) and
    .receipt.source_successor_token!=435)
' "$out/scores/rows.json" > "$out/actual-controls.check"
home=$(jq -er '[.rows[].home_period]|unique|select(length==1)|.[0]' "$out/input/reference.json")
for slot in before-home at-home at-opener at-job; do
  case "$slot" in
    before-home) budget=$home ;;
    at-home) budget=$((home+1)) ;;
    at-opener) budget=$((home+2)) ;;
    at-job) budget=$((home+3)) ;;
  esac
  run "$out/caps/$slot" "$candidate" "$d11" finite-next-authenticated "${fixed[@]}" "$successor" "$budget"
done
jq -en -L "$g" --argjson budget 48 --argjson vocab '[]' \
  --slurpfile before "$out/caps/before-home.json" --slurpfile home "$out/caps/at-home.json" \
  --slurpfile opener "$out/caps/at-opener.json" --slurpfile job "$out/caps/at-job.json" \
  --slurpfile ref "$out/input/reference.json" -f "$g/cap-calibration.jq" > "$out/caps/check.json"
"$g/calibration-challenges.sh" "$r" "$out"
sha256sum --quiet --strict -c "$out/runtime.sha256"
(cd "$out" && find . -type f ! -name CALIBRATION.sha256 -print0 | sort -z | xargs -0 sha256sum > CALIBRATION.sha256 &&
  sha256sum --quiet --strict -c CALIBRATION.sha256)
