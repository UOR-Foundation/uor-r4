#!/usr/bin/env bash
set -euo pipefail
w=$(realpath "${1:?writer}")
p=$(realpath "${2:?predecessor writer}")
capture="$(dirname "$p")/capture"
(cd "$capture" && sha256sum -c --quiet CAPTURE.sha256 frozen-inputs.sha256)
stock=$(awk 'NR==1 {print $2}' "$capture/frozen-inputs.sha256")
artifact=$(awk 'NR==2 {print $2}' "$capture/frozen-inputs.sha256")
tok=$(awk 'NR==3 {print $2}' "$capture/frozen-inputs.sha256")
batch="$w/target/release/factbind-batch"
candidate="$w/target/release/uor-chat"
mkdir "$w/finite"
cd "$w/finite"
export UOR_FACT_READER="$(dirname "$w")/reader/bin/native-fact-reader"
jq -c '.rows[0]|{rows:[{id:"job",prompt},{id:"home",prompt},{id:"absent",prompt},{id:"wrong-period",prompt},{id:"assistant-span",prompt},{id:"same-start-rival",prompt}]}' "$capture/blind-writer-input.json" > control-input.json
jq -c '{rows:[.rows[]|{id,role:(if .id=="home" then "home" else "job" end)}]}' control-input.json > control-role.json
jq -c --slurpfile rows control-input.json --slurpfile refs "$capture/original-openers.json" '
  .[0] as $o | [$o.job.entry_start,$o.job.period_at] as $j | [$o.home.entry_start,$o.home.period_at] as $h |
  ($rows[0].rows[0].prompt | index(896)) as $assistant |
  {rows:[$rows[0].rows[].id as $id|{id:$id,home:$h,job:(
  if $id=="absent" then null elif $id=="wrong-period" then [$j[0],$j[1]+1] elif $id=="same-start-rival" then $h
  elif $id=="assistant-span" then [$assistant,($rows[0].rows[0].prompt[$assistant:]|index(16))+$assistant] else $j end)}]}' "$capture/source-spans.json" > control-span.json
"$batch" "$artifact" ss control-input.json control-role.json control-span.json > control.json
"$batch" "$artifact" ss control-input.json control-role.json control-span.json > control-replay.json
cmp control.json control-replay.json
jq -e '
  (.rows|INDEX(.id)) as $r |
  all(["job","home","same-start-rival"][]; $r[.].status=="admitted" and ($r[.].passes|length)>0) and
  all(["job","home","same-start-rival"][]; $r[.] as $v |
    ($v.span as [$lo,$hi] | [$v.passes[-1].steps[]|select(.action=="entry_latch" or .action=="continue")|.source]==[range($lo;$hi+1)]) and
    any($v.passes[-1].steps[]; .release_armed and .source==$v.span[1])) and
  ($r.job.reply[3]==$r["same-start-rival"].reply[3] and $r.job.reply[4]!=$r["same-start-rival"].reply[4]) and
  ($r.absent.status=="missing_span") and ($r["wrong-period"].status=="invalid_user_span") and ($r["assistant-span"].status=="invalid_user_span") and
  all(["absent","wrong-period","assistant-span"][]; $r[.].terminal=="abstained" and $r[.].reply==[] and $r[.].passes==[]) and
  ($r.job.forms[0]==1223 and $r.home.forms[0]==1553 and $r["same-start-rival"].span==$r.home.span)' control.json > controls.check
for arm in clean persistent; do
    if [[ $arm == clean ]]; then mode=preemit-clean; else mode=mismatch-persistent; fi
    "$w/target/release/direct-retry-writer" "$artifact" "$mode" both "$p/finite/blind.json" > "compound-$arm.json"
    cmp "compound-$arm.json" "$p/finite/$arm.json"
done
for kind in job home; do
  jq -cn --arg role "$kind" '{schema:"uor-r4.chat-script/1",turns:[
    {user:"My home is red cedar depot. My current job is red pine ferry."},
    {user:(if $role=="job" then "What is my job?" else "Where do I live?" end)}]}' > "$kind-script.json"
  for engine in stock candidate reload; do
      exe="$candidate"
      if [[ $engine == stock ]]; then exe="$stock"; fi
      "$exe" --discrete "$artifact" --tokenizer "$tok" --protocol 2 --max-tokens 48 --script "$kind-script.json" > "$kind-$engine.json"
  done
  cmp "$kind-candidate.json" "$kind-reload.json"
  jq -en --slurpfile stock "$kind-stock.json" --slurpfile run "$kind-candidate.json" '
    $stock[0].turns[0]==$run[0].turns[0] and ($run[0].turns|length)==2 and
    $stock[0].turns[1].prompt_ids==$run[0].turns[1].prompt_ids' > "$kind-history.check"
  jq -c --arg id "$kind" '{rows:[{id:$id,prompt:.turns[1].prompt_ids}]}' "$kind-candidate.json" > "$kind-blind.json"
  # This finite source sidecar uses the selected prior fixture values' exact original token sequences.
  jq -cn --arg id "$kind" --slurpfile b "$kind-blind.json" --slurpfile coords control-span.json --slurpfile ctrl control-input.json '
    $ctrl[0].rows[0].prompt as $old| $coords[0].rows[0] as $s | $b[0].rows[0].prompt as $t |
    def locate($s): $old[$s[0]:$s[1]+1] as $value | ($t|index($value)) as $at | if $at==null then error("missing finite value") else [$at,$at+($value|length)-1] end;
    {rows:[{id:$id,job:locate($s.job),home:locate($s.home)}]}' > "$kind-spans.json"
  jq -nc --arg r "$kind" '{rows:[{id:$r,role:$r}]}' > "$kind-role.json"
  for mode in ss si is ii; do
    args=()
    if [[ $mode == s? ]]; then args+=("$kind-role.json"); fi
    if [[ $mode == ?s ]]; then args+=("$kind-spans.json"); fi
    "$batch" "$artifact" "$mode" "$kind-blind.json" "${args[@]}" > "$kind-$mode.json"
    "$batch" "$artifact" "$mode" "$kind-blind.json" "${args[@]}" > "$kind-$mode-replay.json"
    cmp "$kind-$mode.json" "$kind-$mode-replay.json"
  done
  jq -en --slurpfile batch "$kind-ii.json" --slurpfile client "$kind-candidate.json" '
      ($batch[0].rows[0]|del(.id))==$client[0].turns[1].fact_binding and $batch[0].rows[0].reply==$client[0].turns[1].reply_ids' > "$kind-parity.check"
done
jq -nc '{schema:"uor-r4.chat-script/1",turns:[{user:"My current job is red pine ferry. I currently live in red cedar depot."},{user:"Where do I live?"}]}' > unreached-script.json
for engine in stock candidate; do
    exe="$candidate"
    if [[ $engine == stock ]]; then exe="$stock"; fi
    "$exe" --discrete "$artifact" --tokenizer "$tok" --protocol 2 --max-tokens 48 --script unreached-script.json > "unreached-$engine.json"
done
cmp unreached-stock.json unreached-candidate.json
jq -e '.completed_turns==0 and (.turns|length)==1 and .turns[0].stop=="max_tokens"' unreached-candidate.json > unreached.check
# Natural one-fact input reaches the source writer through both interfaces.
jq -nc '{schema:"uor-r4.chat-script/1",turns:[{user:"My current job is red pine ferry."},{user:"What is my job?"}]}' > job-only-script.json
for engine in stock candidate reload; do
    exe="$candidate"
    if [[ $engine == stock ]]; then exe="$stock"; fi
    "$exe" --discrete "$artifact" --tokenizer "$tok" --protocol 2 --max-tokens 48 --script job-only-script.json > "job-only-$engine.json"
done
cmp job-only-candidate.json job-only-reload.json
jq '{rows:[{id:"job-only",prompt:.turns[1].prompt_ids}]}' job-only-candidate.json > job-only-blind.json
"$batch" "$artifact" ii job-only-blind.json > job-only-ii.json
jq -en --slurpfile stock job-only-stock.json --slurpfile candidate job-only-candidate.json --slurpfile bulk job-only-ii.json '
    $stock[0].turns[0]==$candidate[0].turns[0] and $stock[0].turns[1].prompt_ids==$candidate[0].turns[1].prompt_ids and
    ($candidate[0].turns[1].fact_binding as $b | $b==($bulk[0].rows[0]|del(.id)) and $b.role=="job" and
       $b.span==[11,15] and $b.status=="admitted" and $b.terminal=="exhausted" and
       [$b.passes[-1].steps[]|select(.action=="entry_latch" or .action=="continue")|.source]==[range(11;16)])' > job-only.check
find . -type f ! -name finite.sha256 -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > finite.sha256
