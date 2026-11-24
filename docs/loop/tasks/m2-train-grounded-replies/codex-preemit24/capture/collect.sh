#!/usr/bin/env bash
# Preserve a pre-capture recipe, immutable raw observations and independent stock readback.
set -euo pipefail
umask 077
cd "$(dirname "$0")"
export PATH="/home/callard/.cargo/bin:$PATH"

run_root=/mnt/plexpool/uor-r4-corpus/runs
prior=$run_root/20261124-codex-mismatchretry/capture
pieces=$run_root/20261122-codex-negator-action/audit/token-pieces.json
pieces_hash=f52d29dd377491e30d29655f2fb0e28896832d397f8170803c628a0308a44b02
program=owned-capture-target/release/release-successor-ordinary-capture

case "${1:?usage: collect.sh prepare|seal|collect|readback}" in
prepare)
    test ! -e manifest.json
    test ! -e tool
    mkdir tool
    cp "$prior/tool/"{Cargo.toml,Cargo.lock,main.rs,verify.rs} tool/
    cp panel.rs tool/
    CARGO_TARGET_DIR="$PWD/owned-capture-target" cargo build --locked --release --manifest-path tool/Cargo.toml > build.log 2>&1
    "$program" "$PWD" prepare > prepare.log 2>&1
    ;;
seal)
    test ! -e BLIND.sha256
    test ! -e transcripts
    (cd "$prior" && sha256sum -c SEAL-ROOTS.sha256 CAPTURE.sha256 BLIND.sha256 STOCK.sha256 \
        INPUT.sha256 REFERENCES.sha256) > predecessor-readback.txt
    sha256sum "$prior/"{SEAL-ROOTS.sha256,CAPTURE.sha256,manifest.json,tool/Cargo.toml,tool/Cargo.lock,tool/main.rs,tool/verify.rs} > predecessor.sha256
    cp "$prior/frozen-inputs.sha256" .
    printf '%s  %s\n' "$pieces_hash" "$pieces" > token-pieces.sha256
    sha256sum -c frozen-inputs.sha256 token-pieces.sha256 > frozen-inputs-check.txt
    jq -ef design.jq manifest.json > design.json
    jq -e 'map(.job|length)|unique|select(length>=2)' reference-final.json > distinct-job-lengths.json
    jq -ef counterpart.jq --slurpfile manifest manifest.json reference-final.json > counterpart-map.json
    jq -e 'map(. as $r | (.prefix|length) as $step |
       if .prefix!=(.job+.home) or .prefix[-1]!=16 or .gold[:$step]!=.prefix or .gold[-1]!=1
          or .job[3]==.gold[$step] then error("invalid boundary before stock collection") else
          {owed:.owed,terminal:.terminal_action,next:.gold[$step]} end)
       | group_by([.owed,.terminal,.next]) | map(.[0]+{rows:length})
       | select(.==[{owed:false,terminal:"home",next:617,rows:32},
                    {owed:false,terminal:"stop",next:1,rows:32},
                    {owed:true,terminal:"home",next:2997,rows:32},
                    {owed:true,terminal:"stop",next:2997,rows:32}])' reference-final.json > boundary-design.json

    find "$run_root" -maxdepth 4 -name manifest.json -type f \
        ! -path "$(dirname "$PWD")/*" -print | sort > prior-manifests.txt
    xargs -d '\n' sha256sum < prior-manifests.txt > prior-manifests.sha256
    xargs -d '\n' jq -c '.[] | {id,turns,job_value,home_value,foil_value,value}' \
        < prior-manifests.txt | jq -s . > prior-rows.json
    jq -r '[.[]|.job_value,.home_value,.foil_value]|unique[]' manifest.json > fresh-values.txt
    jq -r '.[].turns[]' prior-rows.json > prior-turns.txt
    if rg -F -f fresh-values.txt prior-turns.txt; then exit 1; else test "$?" = 1; fi
    jq -e --slurpfile old prior-rows.json '
      def common($new;$old):
        ($old|map(select(type=="string"))|INDEX(.)) as $seen
        | [$new | map(select(type=="string")) | unique[] as $item | select($seen|has($item)) | $item];
      {rows:length, prior_rows:($old[0]|length), prior_turns:([$old[0][].turns[]]|length),
       prior_turn_substrings_matching_fresh_values:0,
       common_values:common([.[]|.job_value,.home_value,.foil_value];[$old[0][]|.job_value,.home_value,.foil_value,.value]),
       common_full_turns:common([.[]|.turns[]];[$old[0][]|.turns[]?]),
       common_ids:common([.[].id];[$old[0][].id])}
      | if .common_values==[] and .common_full_turns==[] and .common_ids==[] then .
        else error("prior capture overlap "+tojson) end
    ' manifest.json > prior-overlap.json

    readarray -t inputs < <(awk '{print $2}' frozen-inputs.sha256)
    jq 'map(.cohort=(if .conditions.positive then "positive" else "negative" end))' manifest.json > train-input.json
    jq '[([.[]|.job_value,.home_value,.foil_value]|map(select(type=="string"))|unique)[]|
        {id:.,cohort:"fresh_value",turns:[.,.]}]' manifest.json > train-value-input.json
    for suffix in "" -value; do
        "${inputs[4]}" "${inputs[2]}" "${inputs[3]}" "train$suffix-input.json" > "train$suffix-overlap.json"
    done
    for pair in '132 train-overlap.json' '12 train-value-overlap.json'; do
        read -r count file <<< "$pair"
        jq -e --argjson count "$count" '.turn_occurrences |
          length==$count and all(.[]; .bare==0 and .leading_space==0)' "$file"
    done > training-novelty.check
    test "$(rg -cx true training-novelty.check)" = 2

    date -u +%FT%T.%3NZ > blind-seal.utc
    find scripts tool -type f -print0 | sort -z | xargs -0 sha256sum > BLIND.sha256
    sha256sum collect.sh design.jq original-openers.jq post-home-boundary.jq boundary-design.json counterpart.jq counterpart-map.json witness-prompts.jq panel.rs manifest.json reference-final.json design.json \
        prior-overlap.json prior-manifests.sha256 predecessor.sha256 predecessor-readback.txt \
        frozen-inputs.sha256 token-pieces.sha256 frozen-inputs-check.txt train-overlap.json train-value-overlap.json \
        training-novelty.check distinct-job-lengths.json build.log prepare.log blind-seal.utc "$program" >> BLIND.sha256
    sha256sum -c BLIND.sha256 frozen-inputs.sha256 token-pieces.sha256 predecessor.sha256 prior-manifests.sha256 > blind-readback.txt
    ;;
collect)
    test ! -e transcripts
    sha256sum -c BLIND.sha256 frozen-inputs.sha256 token-pieces.sha256 > sealed-dispatch.check
    date -u +%FT%T.%3NZ > capture-start.utc
    "$program" "$PWD" capture > capture.stdout 2> exits.txt
    date -u +%FT%T.%3NZ > capture-end.utc
    find transcripts stderr -type f -print0 | sort -z | xargs -0 sha256sum > STOCK.sha256
    sha256sum exits.txt capture.stdout capture-start.utc capture-end.utc sealed-dispatch.check >> STOCK.sha256
    sha256sum -c BLIND.sha256 STOCK.sha256 frozen-inputs.sha256 > raw-readback.txt
    test "$(rg -c '^[0-9a-f]{64} exit status: 0$' exits.txt)" = 128
    "$program" "$PWD" verify > verify.stdout 2> verify.stderr
    ;;
readback)
    test ! -e CAPTURE.sha256
    jq -e 'keys==["home_form","job_form","rows"] and
      [.home_form,.job_form]==[1553,1223] and (.rows|length)==128 and
      all(.rows[];keys==["id","job_entry_start","ordinary_reply","prompt","role"])' blind-writer-input.json > strict.check
    jq -ne --slurpfile packet blind-writer-input.json --slurpfile refs reference-with-history.json '
      ($refs[0]|INDEX(.id)) as $gold | $packet[0].rows |
      {rows:length,exact_through_eos:([.[]|select(.ordinary_reply==$gold[.id].gold)]|length),
       eos:([.[]|select(.ordinary_reply[-1]==1)]|length),cap:([.[]|select(.ordinary_reply[-1]!=1)]|length),
       authentic_history_blocks:($refs[0]|map(.first_prompt)|unique|length),
       distinct_first_assistant:($refs[0]|map(.first_reply)|unique|length),
       longest_prompt:(map(.prompt|length)|max)}' > stock-recount.json
    jq -ne --slurpfile spans source-spans.json --slurpfile blind blind-writer-input.json '
      ($blind[0].rows|INDEX(.id)) as $input | $spans[0] |
      all(.[]; $input[.id].prompt as $p |
        [.job,.home,.foil] as $sources |
        (.job.value_end < .home.entry_start and .home.value_end < .foil.entry_start and
         all($sources[];.entry_start==.value_start and (.ids|length)>=2 and
           .ids==[$p[.entry_start:.value_end][]]) and
         ([$sources[]|.ids[0]]|unique|length)==1 and
         ([$sources[]|.ids[1]]|unique|length)==3 and $p[.home.value_end]==16))' > source-tails.check
    jq -ef original-openers.jq --slurpfile pieces "$pieces" --slurpfile manifest manifest.json \
        --slurpfile references reference-with-history.json --slurpfile sources source-spans.json \
        --slurpfile conditions conditions.json blind-writer-input.json > original-openers.json
    jq -ef post-home-boundary.jq --slurpfile reference reference-with-history.json \
        --slurpfile openers original-openers.json blind-writer-input.json > post-home-boundary.json
    jq -ef counterpart.jq --slurpfile manifest manifest.json reference-with-history.json | cmp - counterpart-map.json
    jq -nes --slurpfile mapping counterpart-map.json --slurpfile pairs matched-pairs.jsonl '
      ($mapping[0]|INDEX(.id)) as $m |
      all($pairs[]; . as $p | .members as [$a,$b] |
        $a.terminal_action=="stop" and $b.terminal_action=="home" and
        all([$a,$b][];. as $q|$m[$q.id].terminal_action==$q.terminal_action and
          $m[$q.id].pair==$p.pair and $m[$q.id].owed==$p.owed) and
        $m[$a.id].counterpart_id==$b.id and $m[$b.id].counterpart_id==$a.id)
        and ($pairs|length)==64' > observed-pairs.check
    for mode in current opposite; do
        jq -ce -f witness-prompts.jq --slurpfile pieces "$pieces" --arg mode "$mode" \
            blind-writer-input.json > "$mode-instruction-prompts.json"
    done
    jq -ne --slurpfile current current-instruction-prompts.json --slurpfile opposite opposite-instruction-prompts.json \
        --slurpfile blind blind-writer-input.json --slurpfile refs counterpart-map.json '
      ($blind[0].rows|INDEX(.id)) as $b | ($refs[0]|INDEX(.id)) as $r |
      ($opposite[0].rows|INDEX(.id)) as $o | ($current[0].rows|INDEX(.id)) as $c |
      ($current[0]|keys)==["rows"] and ($opposite[0]|keys)==["rows"] and
      ($current[0].rows|map(.id))==($opposite[0].rows|map(.id)) and
      ($o|keys)==($r|keys) and ($b|keys)==($o|keys) and ($r|length)==128 and
      all($r[];.id as $i|.counterpart_id as $j|$r[$j].counterpart_id==$i and
         $c[$i].prompt==$b[$i].prompt and $o[$i].prompt==$b[$j].prompt and
         $o[$j].prompt==$c[$i].prompt and $o[$i].prompt!=$c[$i].prompt)' > witness-pairs.check
    sha256sum current-instruction-prompts.json opposite-instruction-prompts.json > WITNESSES.sha256
    jq -ne --slurpfile packet blind-writer-input.json --slurpfile openers original-openers.json \
      --slurpfile design manifest.json '
      ($packet[0].rows) as $rows | ($openers[0]) as $o | ($design[0]|INDEX(.id)) as $m |
      {rows:($rows|length),supplied_roles:($rows|map(.role)|unique),
       supplied_job_entries:($rows|map(.job_entry_start)|unique),
       empty_or_eos_only:([$rows[]|select(.ordinary_reply==[] or .ordinary_reply==[1])]|length),
       witnessed_original_sources:($o|length),distinct_assistant_starts:($o|map(.assistant_you_at)|unique),
       source_addresses_by_fact:($o|group_by($m[.id].conditions.fact_id)|map(
          {fact:$m[.[0].id].conditions.fact_id,rows:length,
           assistant_opener:(map([.assistant_you_at,.assistant_live_at,.assistant_in_at])|unique),
           user_in:(map(.user_in_at)|unique),home_start_period:(map([.home_value_at,.home_period_at])|unique)}))}
      | select(.rows==128 and .witnessed_original_sources==128 and .supplied_roles==["job"] and
          .supplied_job_entries==[11] and (.distinct_assistant_starts|length)>=2)' > capture-census.json
    sha256sum blind-writer-input.json > INPUT.sha256
    sha256sum conditions.json source-spans.json original-openers.json post-home-boundary.json counterpart-map.json reference-with-history.json matched-pairs.jsonl stock-recount.json source-tails.check > REFERENCES.sha256
    sha256sum BLIND.sha256 STOCK.sha256 INPUT.sha256 REFERENCES.sha256 WITNESSES.sha256 frozen-inputs.sha256 predecessor.sha256 \
        design.json strict.check observed-pairs.check witness-pairs.check capture-census.json verify.stdout verify.stderr blind-seal.utc capture-start.utc capture-end.utc \
        > CAPTURE.sha256
    sha256sum BLIND.sha256 STOCK.sha256 INPUT.sha256 REFERENCES.sha256 WITNESSES.sha256 CAPTURE.sha256 > SEAL-ROOTS.sha256
    sha256sum -c SEAL-ROOTS.sha256 CAPTURE.sha256 BLIND.sha256 STOCK.sha256 INPUT.sha256 REFERENCES.sha256 WITNESSES.sha256 \
        token-pieces.sha256 > capture-readback.txt
    chmod -R a-w .
    ;;
*)
    exit 2
    ;;
esac
