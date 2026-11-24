#!/usr/bin/env bash
set -euo pipefail
umask 077
root=$(cd "$(dirname "$0")" && pwd)
runs=/mnt/plexpool/uor-r4-corpus/runs
old="$runs/20261124-codex-posthomerelease"
archived="$old/capture/v2/primary"
export UOR_FACT_READER="$runs/20261124-codex-factbind/reader/bin/native-fact-reader"
mkdir "$root/calibration"
cd "$root/calibration"
sha256sum --strict -c "$old/grade/dispatch-inputs.sha256" > predecessor.check
(cd "$archived" && sha256sum --strict -c CAPTURE.sha256 packets.sha256 raw.sha256) > archived.check
readarray -t fixed < <(awk '{print $2}' "$old/capture/v2/frozen-inputs.sha256")
jq -n --slurpfile old "$archived/manifest.json" --slurpfile decoy "$root/decoy.json" '
    [$old[0][] |
      {id,conditions,pending,phase:"archived facts with decoy",
       script:{schema:"uor-r4.chat-script/1",turns:[{user:.turns[0]},
          {user:(.context+" "+$decoy[0]+" "+.instruction+" "+.question)}]}}]
' > cases.json
mkdir scripts transcripts
jq -r '.[] | .id' cases.json | while IFS= read -r id; do
    jq --arg id "$id" '.[] | select(.id==$id) | .script' cases.json > "scripts/$id.json"
done
export STOCK="${fixed[0]}" ARTIFACT="${fixed[1]}" TOKENIZER="${fixed[2]}"
jq -r '.[].id' cases.json | xargs -P8 -I '{}' bash -c '
  "$STOCK" --discrete "$ARTIFACT" --tokenizer "$TOKENIZER" --protocol 2 --max-tokens 48       --script "scripts/$1.json" > "transcripts/$1.json" 2> "transcripts/$1.stderr"
' stock '{}'
for file in transcripts/*.json; do
    id=${file#transcripts/}
    jq -ec --arg id "${id%.json}" '{id:$id,prompt:.turns[1].prompt_ids}|select(.prompt!=null)' "$file"
done | jq -s '{rows:.}' > blind.json
cp "$archived"/{spans.json,first-home.json,pending.json} .
"$old/writer/target/release/statement-release" "$ARTIFACT" controlled     blind.json spans.json first-home.json pending.json > prior-only.json 2> prior-only.stderr
jq -n --slurpfile raw prior-only.json --slurpfile cases cases.json --slurpfile span spans.json     --slurpfile input blind.json --slurpfile ref "$archived/reference.json" '
    ($raw[0].rows|INDEX(.id)) as $raw |
    ($span[0].rows|INDEX(.id)) as $spans |
    ($input[0].rows|INDEX(.id)) as $blind |
    ($ref[0].rows|INDEX(.id)) as $ref |
    [$cases[0][] | $ref[.id] as $reference | $spans[.id] as $s | $raw[.id] as $r |
       $blind[.id].prompt as $tape |
       ($reference.first_prompt+$reference.first_reply) as $history |
       ([$tape|to_entries[]|select(.value==2997)|.key]) as $decoy |
       {id,conditions,pending,role:$r.role,decoy_indices:$decoy,
        decoy_successors:[$decoy[]|$tape[.+1]],
        decoy_valid:($decoy|length==1) and
          ($decoy[0]>$s.home[1] and $decoy[0]<($tape|length)-6 and $tape[$decoy[0]+1]!=1541),
        unchanged_history:($tape[:($history|length)]==$history),
        unchanged_source_prefix:($tape[:($s.home[1]+1)]==$reference.prompt[:($s.home[1]+1)]),
        both_periods:any($r.passes[]; ([.steps[]|select(.release_armed)|.source]|.[0:2])==[$s.job[1],$s.home[1]]),
        home_selected:any($r.passes[]; any(.release_receipts[]; .pending=="home" and .status=="selected")),
        first_job_opener:any($r.passes[]; .post_home_receipt!=null and
          .post_home_receipt.live_window[($tape|length):(($tape|length)+2)]==[2997,1541] and
          [.steps[0].emitted,.steps[1].emitted]==[2997,1541]),
        stop_eos:any($r.passes[]; .post_home_receipt.status=="selected" and
           .post_home_receipt.pending=="stop" and .post_home_receipt.donor_pair_key==393486451 and
           .post_home_receipt.ladder_read.token==1 and .steps[-1].emitted==1)}
    ]' > rows.json
jq 'group_by(.pending)|map({
    pending:.[0].pending,attempted:length,
    valid_decoy:map(select(.decoy_valid))|length,
    decoy_successors:(map(.decoy_successors)|unique),
    unchanged_history:map(select(.unchanged_history))|length,
    unchanged_source_prefix:map(select(.unchanged_source_prefix))|length,
    original_periods:map(select(.both_periods))|length,
    live_home_selected:map(select(.home_selected))|length,
    authenticated_first_job_prefix:map(select(.first_job_opener))|length,
    verified_stop_eos:map(select(.stop_eos))|length})' rows.json > summary.json
find scripts transcripts -type f -print0 | LC_ALL=C sort -z | xargs -0 sha256sum > raw.sha256
sha256sum "$root/decoy.json" cases.json spans.json first-home.json blind.json pending.json     prior-only.json prior-only.stderr predecessor.check archived.check rows.json summary.json raw.sha256 > calibration.sha256
cat summary.json
jq -e 'length==64 and all(.[];
    .decoy_valid and .unchanged_history and .unchanged_source_prefix and .both_periods and
    .home_selected and .first_job_opener and (.stop_eos==(.pending=="stop")))' rows.json > calibrated.check
jq '{rows:[.[]|{id,decoy_opener_index:.decoy_indices[0]}]}' rows.json > rival.json
sha256sum rival.json calibrated.check calibration.sha256 > calibration-rival.sha256
