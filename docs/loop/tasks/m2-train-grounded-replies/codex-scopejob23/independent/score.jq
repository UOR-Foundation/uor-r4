def need($ok; $message):
  if $ok then . else error($message + ": " + (.id // "raw")) end;
def diff($actual; $gold):
  [range(0; ([($actual | length), ($gold | length)] | max)) as $i |
    select($actual[$i] != $gold[$i]) | [$i, $gold[$i], $actual[$i]]] | first // null;
def source_span($row; $pass; $role; $start; $period):
  $row.bounds[$role] as [$lo, $hi] |
  (if $start == null or $period == null then [] else $pass.steps[$start:$period+1] end) as $run |
  (($run | map(.emitted)) == $row[$role]) as $same |
  {role:$role, start:$start, end:$period, text:$same,
   physical:($same and ($run[3:] | map(.source)) == [range($lo; $hi+1)])};
def slot($row; $pass; $periods; $i; $role):
  (if $i == 0 then 0 elif $periods[$i-1] != null then $periods[$i-1]+1 else null end) as $start |
  source_span($row; $pass; $role; $start; $periods[$i]);
def bytes($row; $from; $to):
  [$row.prompt[$from:$to][] | $pieces[0][.]] | add // [];
def inspect_span($row; $clause; $span):
  $row.current_user as [$lo, $hi] |
  $span.token_start as $a | $span.token_end as $b |
  $span.byte_first_in_token as $x | $span.byte_end_in_last_token as $y |
  ((bytes($row; $lo; $a) | length) + $x) as $start |
  ((bytes($row; $lo; $b-1) | length) + $y) as $end |
  need($a >= $lo and $b <= $hi and $a < $b
    and $x >= 0 and $x < ($pieces[0][$row.prompt[$a]] | length)
    and $y > 0 and $y <= ($pieces[0][$row.prompt[$b-1]] | length)
    and $start < $end and [$span.byte_start, $span.byte_end] == [$start, $end]
    and $start >= $clause.byte_start and $end <= $clause.byte_end
    and $span.token_ids == $row.prompt[$a:$b]; "invalid reader operand span") |
  {start:$start, end:$end, text:(bytes($row; $lo; $hi)[$start:$end] | implode)};
def spans:
  .. | objects | select(has("token_ids") and has("byte_first_in_token"));
def evidence($row; $r):
  $row.current_user as [$lo, $hi] |
  $r.clause as $clause |
  (bytes($row; $lo; $hi)[$clause.byte_start:$clause.byte_end] | implode) as $selected_clause |
  need(($r.bit == null or ($r.bit | type) == "boolean")
    and [$clause.current_user_start, $clause.current_user_end] == [$lo,$hi]
    and all($clause.token_offsets[]; . >= $lo and . < $hi)
    and ($clause.status != "selected" or
      any([$row.repeat_clause,$row.legacy_clause][] | select(.!=null);
        (. | rtrimstr(".")) == $selected_clause));
    "pending clause does not match the addressed current user") |
  [$r | spans | inspect_span($row; $clause; .)] as $operands |
  need(($r | has("scope_evidence")) == ($mode=="pending-scope" or $mode=="pending-scope-job")
    and ($r | has("job_reference_evidence")) == ($mode=="pending-job-ref" or $mode=="pending-scope-job");
    "candidate emitted evidence for the wrong capability") |
  need($r.bit == null or ($r.verb != null and $r.object != null
    and $selected_clause == ($row.repeat_clause | rtrimstr("."))
    and ($r.scope_evidence.status!="qualified_command" or
      ($r.scope_evidence.command!=null and ($r.scope_evidence.prefix!=null or $r.scope_evidence.suffix!=null)))
    and ($r.job_reference_evidence==null or $r.job_reference_evidence.role!=null));
    "resolved reader has no addressed operator, scope, or job referent") |
  {status:$r.status, bit:$r.bit, clause:$selected_clause, operands:$operands};
def earlier($index):
  if $index != null and (.index // .decision.index) >= $index then null else . end;
def phase($row; $pass; $phase; $n):
  $pass.reply as $reply |
  $pass.steps as $steps |
  need(($steps | map(.index)) == [range(0; ($steps | length))]
    and ($steps | map(.emitted)) == $reply
    and ($pass.terminal == "eos") == ($reply[-1] == 1)
    and all($reply[:-1][]; . != 1)
    and $pass.empty_read == ($phase == 1) and $pass.discarded == ($phase+1 < $n)
    and $pass.unresolved_missed == any($pass.miss_events[]; .resolution == "unresolved")
    and all($steps[]; .source == null or
      (. as $step | ($row.prompt + $reply[:$step.index]) as $tape |
       $step.source >= 0 and $step.source < ($tape|length) and $tape[$step.source] == $step.emitted));
    "raw steps, physical source addresses, EOS or retry") |
  [$steps[] | select(.emitted == 16) | .index] as $periods |
  [range(0; ($row.roles | length)) as $i | slot($row; $pass; $periods; $i; $row.roles[$i])] as $slots |
  ($slots[0].physical and $slots[1].physical) as $first_two |
  $pass.role_handoff.pending_action as $pending |
  $pending.opportunity as $gate |
  ($pending.reader_inference // null) as $reader |
  ($pending.intervention // null) as $forced |
  (if $forced != null then $forced.forced_bit elif $reader != null then $reader.bit else $pending.bit end) as $bit |
  (if $gate == null then null else $gate.index end) as $at |
  (if $reader != null then evidence($row; $reader) else null end) as $spans |
  need($pending.bit == $pending.inference.bit and
    (if $mode == "pending-force-true" or $mode == "pending-force-false" then
      $forced != null and $reader == null and $bit == ($mode == "pending-force-true")
      and $forced.consumption == (if $at == null then null
        else {index:$at, consumed_bit:$bit, native_bit:$pending.bit} end)
    elif $mode == "slot-bind" then $forced == null and $reader == null
    else $forced == null and $reader != null
      and $reader.consumption == (if $at == null then null else {index:$at, consumed_bit:$bit} end)
    end); "wrong switch value or consumption receipt") |
  need(if $at == null then
      ($first_two | not) and $pending.repeated_period == null
    else
      $first_two and $at == $periods[1]+1 and $at < 48 and $gate.order == $row.order and
      [$gate.first_period,$gate.second_period] ==
        [($steps[$periods[0]] | {index,source}),($steps[$periods[1]] | {index,source})]
      and $gate.branch == (if $bit == null then "native_fallback" elif $bit == false then "terminal"
        elif $row.roles[0] == "job" then "native_job" else "saved_job" end)
    end; "reported gate disagrees with the actual addressed second period or branch") |
  need($pending.repeated_period == null or
    ($bit == true and source_span($row; $pass; "job"; $at; $periods[2]).physical
     and $pending.repeated_period == ($steps[$periods[2]] | {index,source}));
    "reported repeated-job period must use the original source") |
  need($pending.terminal == null or
    [$pending.terminal.token,$pending.terminal.source] ==
      [$steps[$pending.terminal.index].emitted,$steps[$pending.terminal.index].source];
    "terminal receipt disagrees with actual token and source") |
  ($reply == $row.gold and $pass.terminal == "eos") as $exact |
  {exact:$exact, exact_physical:($exact and all($slots[]; .physical)), wrong:diff($reply; $row.gold),
   reply:$reply, terminal:$pass.terminal, first_two:$first_two, opener_ok:($reply[0] == $row.gold[0]),
   branch_ok:($at != null and $reply[$at] == $row.gold[$at]), slots:$slots, pending:$pending,
   retry:$pass.empty_read, discarded:$pass.discarded, evidence:$spans, selected:$bit,
   first_after_gate:(if $at == null then null else $steps[$at].emitted end),
   exhausted:$pass.exhaustion,
   prefix:{steps:$steps[:($at // ($steps|length))], first_role:$pass.first_role,
     form_lookup:$pass.form_lookup,
     form_order:($pass.form_order | .event |= earlier($at)),
     instruction_carry:($pass.instruction_carry | {feature,written_state,consume:(.consume|earlier($at))}),
     retry_policy:$pass.retry_policy, gate:($gate|del(.branch))},
   trajectory:($pass | del(.role_handoff.pending_action))};
($packet[0].cases | INDEX(.id)) as $rows |
if length != ($rows | length) or (map(.id) | unique | length) != length
then error("raw case census: " + $mode) else . end |
map(.id as $id | $rows[$id] as $row | .baseline.passes as $passes | ($passes|length) as $n |
    need($row != null and .prompt == $row.prompt and ($n == 1 or $n == 2)
      and .baseline.reply == $passes[-1].reply and .baseline.steps == $passes[-1].steps
      and .baseline.empty_read_retry == ($n == 2) and $passes[0].unresolved_missed == ($n == 2);
      "strict prompt or returned attempt identity") |
    {id, route:.baseline.form_route, arms:[range(0;$n) as $i | phase($row; $passes[$i]; $i; $n)]})
