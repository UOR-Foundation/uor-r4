#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?Wick run root}")
a=$(realpath "${2:?archived grade fixture}")
out=$(realpath -m "${3:?new calibration directory}")
g="$r/grade"
prior="$(dirname "$r")/20261124-codex-jobsuccessor"
old="$prior/writer/target/release/statement-release"
new="$r/writer/target/release/statement-release"
d11=$(awk '$2 ~ /[.]d11$/ {print $2}' "$prior/results/runtime.sha256")
export UOR_FACT_READER
UOR_FACT_READER=$(awk '$2 ~ /native-fact-reader$/ {print $2}' "$prior/results/runtime.sha256")
test "$(findmnt -n -o FSTYPE --target "$r")" = zfs
test ! -e "$r/results"
(cd "$a" && sha256sum --quiet --strict -c ARCHIVED.sha256)
(cd "$prior/results" && sha256sum --quiet --strict -c runtime.sha256)
mkdir "$out"
mkdir "$out/raw" "$out/caps"
sha256sum "$old" "$new" "$d11" "$UOR_FACT_READER" > "$out/runtime.sha256"
c="$a/input"
common=("$c/blind.json" "$c/spans.json" "$c/first-home.json" "$c/pending.json" "$c/rival.json" "$c/successor-rival.json")
run() {
  local path=$1
  shift
  "$@" > "$path.json" 2> "$path.stderr"
}
run "$out/raw/predecessor" "$old" "$d11" next-authenticated "${common[@]}"
jq -en --slurpfile old "$a/predecessor.json" --slurpfile now "$out/raw/predecessor.json" '$old==$now' > "$out/predecessor.check"
for arm in native job home; do
  run "$out/raw/$arm" "$new" "$d11" "value-$arm" "${common[@]}"
done
"$g/score.sh" "$c" "$out/raw" "$out/scores" "$r/shared"
jq -e '
  (first(.[]|select(.pending=="stop"))) as $stop |
  (first(.[]|select(.pending=="job"))) as $job |
  all($stop.arms[]; .first.original_address_exact and .returned.original_address_exact) and
  $job.arms.native.returned.value.entry.source_less_collision and
  $job.arms.job.returned.value.entry.original_job and
  $job.arms.home.returned.value.entry.original_home and
  $job.arms.job.returned.value.entry.actual==$job.arms.home.returned.value.entry.actual and
  $job.arms.job.returned.value.second.original_job and $job.arms.home.returned.value.second.original_home and
  $job.arms.job.returned.value.second.actual!=$job.arms.home.returned.value.second.actual and
  $job.arms.job.returned.value.job.physical and $job.arms.home.returned.value.home.physical and
  $job.arms.job.returned.value.period.released and $job.arms.home.returned.value.period.released and
  $job.arms.job.returned.value.period.offset!=$job.arms.home.returned.value.period.offset and
  $job.arms.job.returned.value.post_period.native and $job.arms.home.returned.value.post_period.native and
  ($job.arms.home.returned.original_address_exact|not)
' "$out/scores/rows.json" > "$out/actual-controls.check"
slot=$(jq -er '.rows[]|select(.pending=="job")|.home_period+4' "$c/reference.json")
for arm in job home; do
  end=$(jq -er --arg arm "$arm" '.rows[]|select(.pending=="job")|.home_period+4+.sources[$arm].period-.sources[$arm].start' "$c/reference.json")
  for boundary in connector entry second before_period period post_period; do
    case "$boundary" in
      connector) budget=$slot ;;
      entry) budget=$((slot+1)) ;;
      second) budget=$((slot+2)) ;;
      before_period) budget=$end ;;
      period) budget=$((end+1)) ;;
      post_period) budget=$((end+2)) ;;
    esac
    pair="$out/caps/$arm-$boundary"
    run "$pair" "$new" "$d11" "finite-value-$arm" "${common[@]}" "$budget"
    jq -e -L "$g" -L "$g/inherited" --argjson budget "$budget" --arg arm "$arm" --arg boundary "$boundary" \
      --slurpfile vocab <(jq '.model.vocab|to_entries|map({key:(.value|tostring),value:.key})|from_entries' "$r/shared/tokenizer.json") \
      --slurpfile refs "$c/reference.json" --slurpfile old "$c/opener-reference.json" \
      --slurpfile next "$c/successor-rival.json" --slurpfile donor "$r/shared/donors.json" \
      -f "$g/caps.jq" "$pair.json" >> "$out/caps.json"
  done
done
"$g/scorer-witness.sh" "$r" "$a" > "$out/synthetic.json"
sha256sum --quiet --strict -c "$out/runtime.sha256"
(cd "$out" && find . -type f ! -name CALIBRATION.sha256 -print0 | sort -z | xargs -0 sha256sum > CALIBRATION.sha256 &&
  sha256sum --quiet --strict -c CALIBRATION.sha256)
