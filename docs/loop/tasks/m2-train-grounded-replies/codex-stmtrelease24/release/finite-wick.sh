#!/usr/bin/env bash
set -euo pipefail
w=$(realpath "${1:?release work root}")
p=$(realpath "${2:?sealed factbind run}")
preemit=$(realpath "${3:?sealed preemit run}")
mkdir "$w/finite"
cd "$w/finite"
export UOR_FACT_READER="$p/reader/bin/native-fact-reader"
artifact=$(awk 'NR==2 {print $2}' "$p/writer/stock-inputs.sha256")
bin="$w/target/release/statement-release"
oldbin="$p/writer/target/release/factbind-batch"
cmp "$w/donors.json" "$w/recipe/donors.json"

jq -cs '{rows:[.[].rows[]]}' "$p/writer/finite/"{job,home}-blind.json > old-blind.json
jq -cs '{rows:[.[].rows[]]}' "$p/writer/finite/"{job,home}-spans.json > old-spans.json
jq -n '{rows:[{id:"job",pending:"home"},{id:"home",pending:"job"}]}' > old-continue.json
jq -n '{rows:[{id:"job",pending:"stop"},{id:"home",pending:"stop"}]}' > old-stop.json
"$oldbin" "$artifact" is old-blind.json old-spans.json > old-native-predecessor.json
"$bin" "$artifact" native old-blind.json old-spans.json > old-native.json
cmp old-native-predecessor.json old-native.json
"$bin" "$artifact" selected old-blind.json old-spans.json old-continue.json > old-selected-continue.json
"$bin" "$artifact" donor old-blind.json old-spans.json old-continue.json "$w/donors.json" > old-donor-continue.json
"$bin" "$artifact" donor old-blind.json old-spans.json old-stop.json "$w/donors.json" > old-donor-stop.json
jq '(.rows[]|select(.id=="job")|.home)=null' old-spans.json > old-incomplete-next.json
"$bin" "$artifact" selected old-blind.json old-incomplete-next.json old-continue.json > old-incomplete-selected.json

old_job=07ed8aebf37b4c26032497be55985f081417bd42ee6a351f1e1076739e1819d5
old_home=0251fffd6a61d3f98472a2992f9a70dbde2f300872b949e96c4c9bb35fb8e234
for packet in blind spans; do
    jq -c --arg j "$old_job" --arg h "$old_home" \
        '{rows:[.rows[]|select(.id==$j or .id==$h)]}' "$p/capture/bridge/$packet.json" > "eos-$packet.json"
done
jq -cn --arg j "$old_job" --arg h "$old_home" \
    '{rows:[{id:$j,pending:"stop"},{id:$h,pending:"stop"}]}' > eos-stop.json
"$bin" "$artifact" selected eos-blind.json eos-spans.json eos-stop.json > eos-selected.json
jq -e --arg old "$old_job" --slurpfile keys "$w/donors.json" '
    (.rows|length)==2 and all(.rows[]; .terminal=="eos" and
      (.passes[-1].release_receipts[0] as $r |
        $r.status=="selected" and $r.selected_layer=="ladder" and
        $r.ladder_read.output_order==2 and $r.ladder_read.winner=="row" and
        .passes[-1].steps[$r.index].source==null and .passes[-1].steps[$r.index].emitted==1)) and
    (.rows[] | select(.id==$old) | .passes[-1].release_receipts[0].ladder_read as $r |
      $r.window[-20:]==$keys[0].stop.suffix and
      any($r.rows[]; .order==2 and .key==393486451 and .slots==[[0,1,9]] and .trust==[0,8]))' \
    eos-selected.json > ladder-origin.check

jq -en --slurpfile base old-native.json --slurpfile live old-selected-continue.json \
    --slurpfile donor old-donor-continue.json --slurpfile stop old-donor-stop.json \
    --slurpfile missing old-incomplete-selected.json '
    def by($k): .rows[]|select(.id==$k);
    def copy: [.steps[]|select(.action=="entry_latch" or .action=="continue")|.source];
    def pass: .passes[-1];
    def site: .release_receipts[0];
    def same_first($a;$b):
      all($b.passes|to_entries[]; . as $p |
        if ($p.value | site)==null then true else
          ($p.value|site|.index) as $i |
          ($a.passes[$p.key] == null) or
          $a.passes[$p.key].steps[:$i]==$p.value.steps[:$i]
        end);
    ($base[0]|by("job")) as $basej | ($live[0]|by("job")) as $job |
    ($live[0]|by("home")) as $home |
    ($job.role=="job" and $home.role=="home") and
    same_first($basej;$job) and same_first(($base[0]|by("home"));$home) and
    ($job|pass|site|.status=="selected" and .selected_layer=="held" and
      .selected_entry==[2,0,1,1,28] and .selected_source==32 and .period_source==25) and
    ($job|pass|copy)==([range(21;26)]+[range(7;14)]) and $job.terminal=="cap" and
    ($home|pass|site|.status=="row_unavailable") and
    all($donor[0].rows[];
      (. as $r|same_first(($base[0]|by($r.id));$r)) and
      (pass|site|.status=="selected" and .selected_layer=="held" and
        .selected_entry[0]==1 and .selected_source==null) and
      (pass|site|.index+1)==(.reply|length) and .terminal=="exhausted") and
    all($stop[0].rows[];
      (. as $r|same_first(($base[0]|by($r.id));$r)) and
      (pass|site|.status=="selected" and .selected_layer=="ladder") and
      (pass|site|.index+1)==(.reply|length) and .reply[-1]==1 and .terminal=="eos") and
    (($missing[0]|by("job")|pass|site|.status)=="next_span_unverified") and
    (($missing[0]|by("job")|.passes|map(del(.release_receipts)))==$basej.passes)
' > continuation.check

for arm in clean persistent; do
    if [[ $arm == clean ]]; then mode=preemit-clean; else mode=mismatch-persistent; fi
    "$w/target/release/direct-retry-writer" "$artifact" "$mode" both \
        "$preemit/writer/finite/blind.json" > "compound-$arm.json"
    cmp "compound-$arm.json" "$p/writer/finite/compound-$arm.json"
done
"$bin" "$artifact" selected old-blind.json old-spans.json old-continue.json > selected-replay.json
cmp selected-replay.json old-selected-continue.json
"$bin" "$artifact" inventory > held-literals.json
find . -type f ! -name finite.sha256 -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > finite.sha256
