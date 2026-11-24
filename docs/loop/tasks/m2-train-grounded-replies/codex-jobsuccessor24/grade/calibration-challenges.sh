#!/usr/bin/env bash
set -euo pipefail
r=$1
out=$2
g="$r/grade"
d="$out/mutations"
mkdir "$d"
rejected="$d/rejected.txt"
try_raw() {
  local name=$1 pattern=$2 filter=$3
  local m="$d/$name"
  mkdir "$m"
  ln "$out/raw/predecessor.json" "$out/raw/native.json" "$out/raw/wrong-address.json" "$m/"
  jq "$filter" "$out/raw/authenticated.json" > "$m/authenticated.json"
  if "$g/score.sh" "$out/input" "$m" "$m/not-a-score" "$r/shared" > "$m/stdout" 2> "$m/stderr"; then
    printf 'accepted invalid %s\n' "$name" >&2
    exit 1
  fi
  rg -Fq "$pattern" "$m/stderr"
  printf '%s\n' "$name" >> "$rejected"
}
try_raw forged-token 'selected successor lacks a single bounded physical Next' '
  .rows[].passes[0].job_successor_receipt |= (if .status=="selected" then .token=435 else . end)'
try_raw substituted-user-address 'selected successor lacks a single bounded physical Next' '
  .rows[].passes[0] |= if .job_successor_receipt.status=="selected" then
    .job_successor_receipt.wrong_cursor as $cursor |
    .job_successor_receipt.index as $at |
    .steps[$at] |= (.source=$cursor+1 | .attempt_source=.source | .raw[21]=.source) |
    .job_successor_receipt |= (.lookup_cursor=$cursor | .source=$cursor+1)
  else . end'
try_raw fake-read-kind 'selected successor lacks a single bounded physical Next' '
  .rows[].passes[0] |= if .job_successor_receipt.status=="selected" then
    .job_successor_receipt.index as $at | .steps[$at].raw[0]=10
  else . end'
try_raw extended-window 'selected successor lacks a single bounded physical Next' '
  .rows[].passes[0].job_successor_receipt |= (if .status=="selected" then .read_ceiling+=100 else . end)'
try_raw changed-incoming-cursor 'successor did not follow the authenticated emitted opener' '
  .rows[].passes[0].job_successor_receipt |= (if .status=="selected" then .incoming_cursor+=1 else . end)'
try_raw widened-native-connector 'native connector lookup leaked the transient ceiling' '
  .rows[].passes[0].job_successor_receipt.connector_lookup |=
    (if .!=null then .native_ceiling+=1 else . end)'
try_raw forged-stop 'unoffered or cap-ejected successor decision' '
  (.rows[]|select(.passes[0].job_successor_receipt.status=="selected")|.passes[0].job_successor_receipt) as $real |
  .rows[].passes[0] |= if .job_opener_receipt==null then .job_successor_receipt=$real else . end'
try_raw opener-raw-drift 'wrong opener physical references or isolated read ceiling' '
  .rows[].passes[0].job_opener_receipt |=
    (if .status=="selected" then .read_ceiling+=1 else . end)'
mkdir "$d/crossed"
for name in reference blind first-home pending rival opener-reference successor-rival successor-reference; do
  ln "$out/input/$name.json" "$d/crossed/"
done
jq '.rows[]|=. + {job:.home,home:.job}' "$out/input/spans.json" > "$d/crossed/spans.json"
if "$g/score.sh" "$d/crossed" "$out/raw" "$d/crossed/not-a-score" "$r/shared" > "$d/crossed/stdout" 2> "$d/crossed/stderr"; then
  printf 'accepted crossed user interval packet\n' >&2
  exit 1
fi
rg -Fq 'capture sidecars/gold/source identity' "$d/crossed/stderr"
printf 'crossed-original-intervals\n' >> "$rejected"
jq -en -L "$g" --argjson budget 48 --argjson vocab '[]' \
  --slurpfile cap "$out/caps/at-opener.json" --slurpfile raw "$out/raw/authenticated.json" \
  --slurpfile ref "$out/input/reference.json" --slurpfile old "$out/input/opener-reference.json" \
  --slurpfile rival "$out/input/successor-rival.json" '
  include "physical";
  include "successor";
  ($ref[0].rows[]|select(.pending=="job")) as $w |
  ($old[0].rows|INDEX(.id)) as $o |
  ($rival[0].rows|INDEX(.id)) as $r |
  successor_reference($w;$o[$w.id];$r[$w.id]) as $next |
  ($cap[0].rows[]|select(.id==$w.id)|.passes[0]) as $at_cap |
  ($raw[0].rows[]|select(.id==$w.id)|.passes[0].job_successor_receipt) as $real |
  verify_successor($w;$next;$at_cap;"authenticated") |
  (try (verify_successor($w;$next;($at_cap|.job_successor_receipt=$real);"authenticated") | false)
   catch startswith("unoffered or cap-ejected successor decision"))
' > "$d/cap-forged-rejected.check"
printf 'forged-at-opener-cap\n' >> "$rejected"
jq -e --argjson budget 48 -L "$g" \
  --slurpfile vocab <(jq '.model.vocab|to_entries|map({key:(.value|tostring),value:.key})|from_entries' "$r/shared/tokenizer.json") \
  --slurpfile donor "$r/shared/donors.json" --slurpfile refs "$out/input/reference.json" \
  --slurpfile old "$out/input/opener-reference.json" --slurpfile new "$out/input/successor-rival.json" \
  --slurpfile raw "$out/raw/authenticated.json" -n -f "$g/anti-vacuity.jq" > "$out/anti-vacuity.json"
