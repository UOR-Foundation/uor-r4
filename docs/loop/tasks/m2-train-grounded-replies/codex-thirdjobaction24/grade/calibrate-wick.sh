#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?Wick run root}")
out=$(realpath -m "${2:?new calibration directory}")
g="$r/grade"
p="$(dirname "$r")/20261124-codex-jobvalueentry"
c="$p/capture/primary"
old="$p/writer/target/release/statement-release"
new="$r/writer/target/release/statement-release"
d11=$(awk '$2 ~ /[.]d11$/ {print $2}' "$p/results/runtime.sha256")
export UOR_FACT_READER=$(awk '$2 ~ /native-fact-reader$/ {print $2}' "$p/results/runtime.sha256")
mkdir "$out"
sha256sum "$old" "$new" "$d11" "$UOR_FACT_READER" > "$out/runtime.sha256"
keys=(blind spans first-home pending rival successor-rival)
common=()
for key in "${keys[@]}"; do common+=("$c/$key.json"); done
cp "$p/results/job.json" "$out/predecessor.json"
for arm in native stop home; do
  "$new" "$d11" "third-action-$arm" "${common[@]}" > "$out/$arm.json" 2> "$out/$arm.stderr"
done
run_checks() {
  local root=$1 budget=$2
  jq -e -L "$g" -L "$g/inherited" --argjson budget "$budget" --argjson vocab '[]' \
    --slurpfile refs "$c/reference.json" --slurpfile old "$c/opener-reference.json" \
    --slurpfile rival "$c/successor-rival.json" --slurpfile donor "$r/shared/donors.json" \
    --slurpfile prior "$root/predecessor.json" --slurpfile native "$root/native.json" \
    --slurpfile stop "$root/stop.json" --slurpfile home "$root/home.json" -f "$g/calibration.jq" \
    "$root/predecessor.json"
}
run_checks "$out" 48 > "$out/archived-arms.json"
jq -e 'length==64 and ([.[]|select(.role=="stop")]|length)==32 and
  ([.[]|select(.role=="job")]|length)==32 and
  all(.[]|select(.role=="job");.stop.emitted==1 and .home.emitted==617 and .home.next_lookup!=null)' \
  "$out/archived-arms.json" > "$out/archived-arms.check"
cmp "$out/predecessor.json" "$p/results/job.json"
jq -e --slurpfile p "$out/predecessor.json" 'del(.rows[].passes[].third_job_action_receipt)==$p[0]' "$out/native.json" > "$out/native.check"
mkdir "$out/input"
read -r row boundary < <(
  jq -r 'first(.rows[]|select(.pending=="job"))|[.id,.third_period+1]|@tsv' "$c/reference.json")
common=()
for key in "${keys[@]}"; do
  jq -e --arg id "$row" '{rows:[.rows[]|select(.id==$id)]}|select((.rows|length)==1)' \
    "$c/$key.json" > "$out/input/$key.json"
  common+=("$out/input/$key.json")
done
for delta in -1 0 1 2; do
  cap=$((boundary+delta))
  run="$out/cap-$cap"
  mkdir "$run"
  "$old" "$d11" finite-value-job "${common[@]}" "$cap" > "$run/predecessor.json" 2> "$run/predecessor.stderr"
  for arm in native stop home; do
    "$new" "$d11" "finite-third-action-$arm" "${common[@]}" "$cap" > "$run/$arm.json" 2> "$run/$arm.stderr"
  done
  run_checks "$run" "$cap" > "$run/grades.json"
  jq -e --argjson delta "$delta" '
    length==1 and (.[0] |
       if $delta<0 then all(.cap_states[];.terminal=="cap" and .steps<=$cap and (.released!=true) and (.receipt|not))
       elif $delta==0 then all(.cap_states[];.terminal=="cap" and .released and (.receipt|not))
       else .stop.emitted==1 and .home.emitted==617 and
            (if $delta==1 then .home.next_lookup==null else .home.next_lookup!=null end) end)
  ' --argjson cap "$cap" "$run/grades.json" > "$run/grades.check"
done
mkdir "$out/tampered"
for name in predecessor native stop home; do cp "$out/$name.json" "$out/tampered/$name.json"; done
jq -e 'first(.rows|to_entries[]|select(.value.passes[0].third_job_action_receipt!=null)|.key) as $i |
    .rows[$i].passes[0].third_job_action_receipt.next_step=null' "$out/home.json" > "$out/tampered/home.json"
if run_checks "$out/tampered" 48 > "$out/tampered/grades.json" 2> "$out/tampered/grades.stderr"; then
  exit 1
fi
rg -q 'third-action receipt does not match' "$out/tampered/grades.stderr"
(cd "$out" && find . -type f ! -name CALIBRATION.sha256 -print0 | LC_ALL=C sort -z |
  xargs -0 sha256sum > CALIBRATION.sha256)
