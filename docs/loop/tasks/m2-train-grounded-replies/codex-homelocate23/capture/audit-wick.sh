#!/usr/bin/env bash
set -euo pipefail
umask 077

current=$(realpath "${1:?canonical capture}")
first=$(realpath "${2:?first stock capture}")
prior=$(realpath "${3:?predecessor capture}")
out=${4:?new output directory}
mkdir "$out"
out=$(realpath "$out")

(cd "$current" && sha256sum -c SEAL-ROOTS.sha256 BLIND.sha256 STOCK.sha256 INPUT.sha256 REFERENCES.sha256 WITNESSES.sha256) \
    > "$out/current-check.txt"
(cd "$first" && sha256sum -c BLIND.sha256 STOCK.sha256 INPUT.sha256 REFERENCES.sha256) \
    > "$out/first-check.txt"
(cd "$prior" && sha256sum -c SEAL-ROOTS.sha256 BLIND.sha256) > "$out/prior-check.txt"

jq -nce --slurpfile prior "$prior/manifest.json" --slurpfile current "$current/manifest.json" '
  def layout:
    [.conditions.fact_id,.role_order,.opener,.terminal_action,.terminal_text,.owed,
     (.conditions | del(.id,.home_placement,.home_placement_pair))];
  ($prior[0]|map(layout)|sort) as $expected
  | ($current[0]|map(select(.conditions.home_placement=="standard")|layout)|sort) as $actual
  | {prior_layouts:($expected|length),standard_layouts:($actual|length),equal:($expected==$actual)}
  | select(.equal)
' > "$out/historical-layout-census.json"

for name in manifest.json reference-final.json relative-conditions.json blind-writer-input.json \
    home-writer-input.json reference-with-history.json source-spans.json conditions.json; do
    cmp "$current/$name" "$first/$name"
    printf 'Equal %s\n' "$name"
done > "$out/equal-packets.txt"

while IFS= read -r id; do
    cmp "$current/transcripts/$id.json" "$first/transcripts/$id.json"
    cmp "$current/stderr/$id.txt" "$first/stderr/$id.txt"
    printf '%s\n' "$id"
done < <(jq -r '.[].id' "$current/manifest.json") > "$out/equal-transcripts.txt"
test "$(wc -l < "$out/equal-transcripts.txt")" -eq 720

jq -sce '
  map(select(.dimension=="home_location"))
  | group_by(.members[1].home_placement)
  | map({moved_to:.[0].members[1].home_placement, pairs:length,
         standard_home_entry:(map(.members[0].original_home[0])|unique),
         moved_home_entry:(map(.members[1].original_home[0])|unique),
         prior_job_entry:(map(.members[0].original_job[0])|unique)})
  | select(length==3 and all(.[]; .pairs==48 and .prior_job_entry==[11]))
' "$current/matched-pairs.jsonl" > "$out/matched-relocations.json"

sha256sum "$current/SEAL-ROOTS.sha256" "$first/BLIND.sha256" "$first/STOCK.sha256" \
    "$prior/SEAL-ROOTS.sha256" "$prior/manifest.json" "$0" > "$out/inputs.sha256"
(cd "$out" && sha256sum current-check.txt first-check.txt prior-check.txt historical-layout-census.json \
    equal-packets.txt equal-transcripts.txt matched-relocations.json inputs.sha256 > AUDIT.sha256)
