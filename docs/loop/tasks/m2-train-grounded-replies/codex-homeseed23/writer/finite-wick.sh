#!/usr/bin/env bash
set -euo pipefail
writer=$(realpath "${1:?built writer root}")
prior=$(realpath "${2:?sealed home-relation writer root}")
recipe=$(realpath "$(dirname "$0")")
old=$(dirname "$prior")
candidate=$writer/target/release/direct-retry-writer
original=$prior/target/release/direct-retry-writer
artifact=$(awk 'NR==6 {print $2}' "$prior/finite/inputs.sha256")
mkdir "$writer/finite"
cd "$writer/finite"
(cd "$writer" && sha256sum --check --quiet executables.sha256)
(cd "$old/capture" && sha256sum --check --quiet CAPTURE.sha256)
sha256sum "$old"/capture/{conditions.json,blind-writer-input.json,blind-negative-input.json} "$artifact" "$candidate" "$original" > inputs.sha256
# Known predecessor cases, including the two genuine foil handoffs and the
# possessive source-guard failure, selected only for pre-dispatch calibration.
jq '[.[]|select(.fact_id==0 and
  ((.assertion=="now" and .mention_order=="home_first") or
   (.terminal_action=="home" and .mention_order=="home_only" and
    (.assertion=="bare" or .assertion=="my_home"))))]' "$old/capture/conditions.json" > design.json
jq --slurpfile cases design.json '.rows |= map(select(.id as $id|any($cases[0][];.id==$id)))' \
    "$old/capture/blind-writer-input.json" > blind.json
jq '.rows |= .[:1]' "$old/capture/blind-negative-input.json" > abstain.json
run() {
    local exe=$1 suffix=$2 packet=$3 label=$4
    "$exe" "$artifact" "pending-home-relation-$suffix" both "$packet" > "$label.json" 2> "$label.stderr"
    test ! -s "$label.stderr"
}
run "$original" auth blind.json predecessor
for mode in auth seed rival; do
    run "$candidate" "$mode" blind.json "$mode"
    run "$candidate" "$mode" blind.json "$mode-replay"
    cmp "$mode.json" "$mode-replay.json"
    run "$candidate" "$mode" abstain.json "abstain-$mode"
done
cmp predecessor.json auth.json
cmp abstain-auth.json abstain-seed.json
cmp abstain-auth.json abstain-rival.json
jq -e 'length==1 and .[0].home_locator.admitted_start==null and .[0].baseline.passes==[]' abstain-auth.json > abstain.check
jq -es --slurpfile design design.json -f "$recipe/check-writer.jq" auth.json seed.json rival.json > cases.json
historical="$old/../20261123-codex-homelocate/writer/finite/historical-blind-input.json"
sha256sum "$historical" >> inputs.sha256
jq '.rows |= map(select(.id=="00fccc44729d7f5818d29a859637ef74bb85a6fa978bebd462ed545aa36f1e9f"))' "$historical" > retry-input.json
run "$original" auth retry-input.json retry-predecessor
for mode in auth seed rival; do
    run "$candidate" "$mode" retry-input.json "retry-$mode"
    run "$candidate" "$mode" retry-input.json "retry-$mode-replay"
    cmp "retry-$mode.json" "retry-$mode-replay.json"
done
cmp retry-auth.json retry-predecessor.json
jq -es '
  .[0][0] as $n | .[1][0] as $s | .[2][0] as $r |
  if ($n.baseline.passes|length)==2 and ($s.baseline.passes|length)==2 and
    ($r|del(.baseline.passes[].home_handoff.event.seed))==$n and
    ([$s.baseline.passes[].home_handoff.event.seed.status]==["latched","latched"])
  then {id:$n.id,attempts:2,seed:["latched","latched"],rival:[$r.baseline.passes[].home_handoff.event.seed.status]}
  else error("two-attempt witness") end' retry-auth.json retry-seed.json retry-rival.json > retry.check.json
(cd "$writer" && sha256sum -c --quiet executables.sha256)
find . -type f ! -name finite.sha256 -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > finite.sha256
