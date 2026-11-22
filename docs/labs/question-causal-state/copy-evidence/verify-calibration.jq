def ok($predicate; $description):
  if $predicate then true else error($description) end;

def frozen_pass:
  del(.copy_evidence, .unresolved_missed, .discarded)
  | .miss_events |= map(if (.resolution | IN("entry_alternative","advance_alternative"))
    then .resolution = "unresolved" else . end);

def event_ordinals:
  [.miss_events | to_entries[] | select(.value.resolution == "unresolved") | .key];

def first_pass_summary($rows):
  [$rows[].baseline.passes[0]] as $first
  | {
    rows: ($rows|length),
    first_retry: ([$first[] | select(.discarded)]|length),
    first_entry: ([$first[].copy_evidence.entry | select(.)]|length),
    first_advance_spans: ([$first[] | select(.copy_evidence.advance|length>0)]|length),
    first_advance_reads: ([$first[].copy_evidence.advance[]]|length),
    first_entry_outcomes: ([$first[].copy_evidence.entry | select(.)|.outcome] | group_by(.) | map({(.[0]):length}) | add),
    first_advance_outcomes: ([$first[].copy_evidence.advance[] | .outcome] | group_by(.) | map({(.[0]):length}) | add)
  };

def evidence($record; $pass; $prompt; $component; $arm):
  $record.index as $i
  | $pass.steps[$i] as $step
  | $record.candidate_event as $ordinal
  | (if $ordinal == null then null else $pass.miss_events[$ordinal] end) as $miss
  | ($arm == "baseline" or ($arm == "entry" and $component == "advance") or
      ($arm == "advance" and $component == "entry")) as $disabled
  | ($component == "entry" and $arm == "wrong") as $wrong
  | ($component == "advance" and $arm == "stale") as $stale
  | ok([$record.source,$record.token,$record.incoming_cursor] == [$step.source,$step.emitted,$step.incoming_cursor]
      and $prompt[$step.source] == $step.emitted
      and $pass.reply[$i] == $step.emitted
      and ($ordinal == null or $miss.index == $i)
      and (if $disabled then
        [$record.outcome,$record.presented_source,$record.presented_token,$record.presented_cursor]
          == ["disabled",null,null,null]
      elif $wrong then
        $record.outcome == "wrong_source_address"
        and $record.presented_source == (($prompt|length)+3)
        and $record.presented_source != $record.source
        and $record.presented_token == $record.token
        and $record.presented_token == $pass.reply[3]
        and $record.presented_cursor == $record.incoming_cursor
      elif $stale then
        $record.outcome == "stale_cursor"
        and $record.presented_source == $record.source
        and $record.presented_token == $record.token
        and $record.presented_cursor == ($record.incoming_cursor - 1)
      else
        $record.outcome == (if $ordinal == null then "no_scoped_miss" else "accepted" end)
        and $record.presented_source == $record.source
        and $record.presented_token == $record.token
        and $record.presented_cursor == $record.incoming_cursor
      end)
      and ($ordinal == null or (if $record.outcome == "accepted" then
        $miss.resolution == ($component + "_alternative")
      else $miss.resolution == "unresolved" end)); "bad ($component) receipt at step ($i)");

def verify_pass($base; $pass; $row; $arm):
  ($row.prompt) as $prompt
  | ($row.job_entry_start) as $source
  | $pass.copy_evidence as $proof
  | [$proof.entry,$proof.advance[] | select(. and .outcome == "accepted") | .candidate_event] as $accepted
  | ok(($base|frozen_pass) == ($pass|frozen_pass)
      and $proof.policy == $arm
      and ($pass|event_ordinals) == $proof.retry_event_ordinals
      and ($pass.unresolved_missed == ($proof.retry_event_ordinals|length>0))
      and ($pass.discarded == ($pass.unresolved_missed and ($pass.empty_read|not)))
      and ([$pass.miss_events | to_entries[] | select(.value.resolution|IN("entry_alternative","advance_alternative")) | .key] == $accepted);
      "pass identity or selective retry mismatch")
  | ok(($proof.entry == null) == ([$pass.steps[]|select(.action=="job_value_user")]|length==0);
      "entry observation does not cover actual historical entry")
  | ok(if $proof.entry == null then $proof.period_source == null
      else ($proof.entry.source == $source and $prompt[$proof.period_source] == 16)
        and evidence($proof.entry; $pass; $prompt; "entry"; $arm)
      end; "entry binding mismatch")
  | ok((if $pass.job_copy.release == null then $proof.advance == []
      else ($pass.job_copy.release.source == $proof.period_source)
        and ($proof.advance|length) == ($pass.job_copy.reads|length)
        and all($proof.advance|to_entries[];
          .value.index == ($proof.entry.index + .key + 1)
          and .value.source == ($source + .key + 1)
          and .value.incoming_cursor == (.value.source-1)
          and evidence(.value; $pass; $prompt; "advance"; $arm))
        and $proof.advance[-1].source == $proof.period_source and $proof.advance[-1].token == 16
        and $proof.advance[-1].index == $pass.job_copy.release.index
      end); "advance coverage or physical period mismatch");

($reference[0]) as $refs
| ($candidate[0]) as $rows
| ($input[0].rows) as $packet
| ok(($rows|length) == 384 and ($refs|length) == 384 and ($packet|length) == 384; "historical census mismatch")
| ok(all(range(0; $rows|length);
    . as $k | $refs[$k] as $ref | $rows[$k] as $out | $packet[$k] as $row
    | ok($out.id == $ref.id and $out.id == $row.id and $out.prompt == $row.prompt
        and $out.baseline.form_route == $ref.baseline.form_route;
        "matched row identity mismatch")
    | $out.baseline.passes as $passes
    | ok(($passes|length) == (if $passes[0].discarded then 2 else 1 end)
        and $passes[0].empty_read == false
        and (if ($passes|length) == 2 then $passes[1].empty_read == true else true end)
        and $passes[-1].discarded == false
        and [$out.baseline.reply,$out.baseline.steps,$out.baseline.empty_read_retry] ==
            [$passes[-1].reply,$passes[-1].steps,$passes[-1].empty_read];
         "retained pass mismatch")
    | all($passes|to_entries[]; verify_pass($ref.baseline.passes[.key]; .value; $row; $arm))
  ); "historical matched row check failed")
| first_pass_summary($rows)
| . as $summary
| ok($summary.first_entry == 384 and $summary.first_advance_spans == 128 and
    $summary.first_advance_reads == 560; "historical control coverage drift")
| $summary
