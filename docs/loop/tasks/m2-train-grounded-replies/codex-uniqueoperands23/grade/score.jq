# Physical replay and copy-address checks derive from #4200 grade/score.jq.
include "tuple";
include "candidates";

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
  {start:$start, end:$end, token_start:$a, token_end:$b, token_ids:$span.token_ids,
   text:(bytes($row; $lo; $hi)[$start:$end] | implode)};
def spans:
  .. | objects | select(has("token_ids") and has("byte_first_in_token"));
def address($slot): [$slot.start,$slot.end];
def trim: gsub("^[ ,]+|[ ,]+$";"");
def supplied_evidence($row;$slot;$gate;$typed):
  $typed.addressed as $reported |
  ($row.supplies[if wrong_arm($arm) then "wrong" else "correct" end] // {}) as $input |
  ($row.conditions_by_span[($slot.start|tostring)].spans // {}) as $gold |
  (if $reported.referent_span==null then null else inspect_span($row;$slot.receipt;$reported.referent_span) end) as $referent |
  (if $reported.relation_span==null then null else inspect_span($row;$slot.receipt;$reported.relation_span) end) as $relation |
  if $reported==null then
    need(supply_arm($arm)|not; "addressed policy did not report its accepted opening qualifier on "+$row.id) | null
  else
    need(supply_arm($arm)
      and (["not_supplied","invalid_span","unsupported_qualifier","missing_native_target","bound"]|index($reported.status))!=null
      and [$reported.referent_address,$reported.relation_address]==
        [($input.referent|if .==null then null else [.start,.end] end),
         ($input.relation|if .==null then null else [.start,.end] end)]
      and (($reported.status=="not_supplied")==($input.referent==null and $input.relation==null))
      and ($reported.status!="invalid_span" or ($referent==null or $relation==null))
      and ($reported.status!="missing_native_target" or ($typed.target==null and $referent!=null and $relation!=null))
      and ($referent!=null or $reported.referent==null)
      and ($relation!=null or $reported.relation==null)
      and ($referent==null or ($reported.referent=="opening" and same_span($referent;$gold.referent_supply)
        and [$referent.token_start,$referent.token_end]==$reported.referent_address))
      and ($relation==null or ($reported.relation==$row.expected_tuple.relation and same_span($relation;$gold.relation)
        and [$relation.token_start,$relation.token_end]==$reported.relation_address))
      and all([$referent,$relation][]; .==null or (.start>=$gate.scope.byte_start and .end<=$gate.scope.byte_end));
      "supplied receipt does not match an input span or typed state on "+$row.id) |
    need($reported.status!="bound" or
      (($reported|{referent,relation}) as $typed_source |
       (wrong_arm($arm)|not) and $typed.target!=null and $typed_source.referent=="opening"
       and $typed_source.relation==$row.expected_tuple.relation and $referent!=null and $relation!=null);
      "bound supply lacks both original qualifier addresses on "+$row.id) |
    {status:$reported.status,referent:$reported.referent,relation:$reported.relation,
     referent_span:$referent,relation_span:$relation,
     referent_address:$reported.referent_address,relation_address:$reported.relation_address}
  end;
def ownership_evidence($row;$slot;$gate):
  $gate.comparison_negator_owner as $reported |
  if $reported==null then null else
    ($row.conditions_by_span[($slot.start|tostring)] // {}) as $expected |
    inspect_span($row;$slot.receipt;$reported) as $relation |
    ($expected.spans.relation //
      ($expected.candidate_spans.relations | if length==1 then .[0].span else null end)) as $gold |
    need(ownership_arm($arm) and $gate.scope!=null and $gate.command!=null
      and $expected.genuine_qualifier_negative==false and $expected.spans.owned_negator!=null
      and ($relation.text|ascii_downcase|test("^no (shorter|fewer|less) than$"))
      and same_span($relation;$gold)
      and $relation.start>=$gate.scope.byte_start and $relation.end<=$gate.scope.byte_end
      and [$relation.start-1,$relation.start+1]==$expected.spans.owned_negator.byte_range;
      "claimed comparison ownership lacks the original internal no or masks a genuine negative on "+$row.id) |
    $relation
  end;
def tuple_evidence($row;$slot;$gate;$unique;$selected;$bit;$at):
  ($gate.opening_tuple | if $gate.scope==null and $unique.status=="not_reached" then
    need(del(.unique)=={status:"not_opening",referent:null,referent_span:null,relation:null,
      relation_span:null,target:null,target_span:null,native_result:null,applied_result:null,supplied:null};
      "unreached selector reported tuple fields") | null
    else . end) as $tuple |
  (if $tuple==null then null else
    ($tuple | {referent,relation,target}) as $native |
    ($native | .referent != null and .relation != null and .target != null) as $complete |
    (if $at!=null and $complete and $tuple.status=="bound" then tuple_test($native;2) else null end) as $native_result |
    supplied_evidence($row;$slot;$gate;$tuple) as $supply |
    (if $arm=="unique" and $unique.status=="bound" then
       tuple_test({referent:$unique.selected_referent.value,relation:$unique.selected_relation.value,target:$native.target};2)
     elif $arm=="unique" then null
     elif $supply.status=="bound" then
        tuple_test({referent:$supply.referent,relation:$supply.relation,target:$native.target};2)
     else $native_result end) as $interpreted |
    need($gate.scope!=null
      and (["bound","unknown","competing","not_opening"]|index($tuple.status))!=null
      and ($tuple.status!="bound" or $complete) and valid_partial($native)
      and $tuple.native_result==$native_result
      and $tuple.supplied==null
      and $tuple.applied_result==(if $at==null or ($selected|not) or $bit==null then null else $interpreted end)
      and (if $tuple.applied_result==true then $gate.application=="permit"
           elif $tuple.applied_result==false then $gate.application=="withhold"
           else true end);
      "inconsistent typed tuple, scope evaluation, or constant on "+$row.id) |
    ([$tuple.referent_span,$tuple.relation_span,$tuple.target_span] |
      map(if .==null then null else inspect_span($row;$slot.receipt;.) end)) as [$opening,$relation,$target] |
    ($row.conditions_by_span[($slot.start|tostring)] // null) as $expected |
    need(all([$opening,$relation,$target][]; .==null or
      (.start>=$gate.scope.byte_start and .end<=$gate.scope.byte_end));
      "typed operand outside recovered qualifier on "+$row.id) |
    ($expected.spans // {}) as $gold |
    need(($opening==null)==($tuple.referent==null) and
      ($relation==null)==($tuple.relation==null) and ($target==null)==($tuple.target==null)
      and ($opening==null or ($opening.text|ascii_downcase)=="opening")
      and ($relation==null or ($relation.text|ascii_downcase)==($tuple.relation|gsub("_";" ")))
      and ($target==null or (["one","two","three"][$tuple.target-1])==($target.text|ascii_downcase)
        or ($tuple.target|tostring)==$target.text);
      "typed label has no agreeing lexical source on "+$row.id) |
    {native:$native,status:$tuple.status,native_result:$tuple.native_result,applied_result:$tuple.applied_result,
     addressed:$supply,spans:{opening:$opening,relation:$relation,target:$target},
     matches:{opening:($tuple.referent==$expected.opening and opening_span($opening;$gold.opening)),
       relation:($tuple.relation==$expected.relation and same_span($relation;$gold.relation)),
       target:($tuple.target==$expected.target and same_span($target;$gold.target))}}
  end);
def scope_candidates($row;$reader;$at):
  $reader.locator as $locator |
  need(($locator.candidates|type)=="array"
    and ($locator.candidates|map(.span)|sort)==($row.eligible|map(address(.))|sort);
    "locator candidate census on "+$row.id) |
  [$locator.candidates[] as $candidate |
   ($row.eligible|map(select(address(.)==$candidate.span))|first) as $slot |
   $candidate.scope_gate as $gate |
   need(($gate|type)=="object";
     "wrong scope receipt by mode on "+$row.id) |
   (if $gate.scope==null then null else inspect_span($row;$slot.receipt;$gate.scope) end) as $scope |
   (if $gate.command==null then null else inspect_span($row;$slot.receipt;$gate.command) end) as $command |
   ($locator.selected_span==$candidate.span) as $selected |
   need(($gate==null or (($gate.application as $application |
     if $at==null then $application=="gate_not_reached"
     elif $selected|not then $application=="not_selected"
     else (["permit","withhold","abstain","inherit"]|index($application))!=null end)
     and ($scope==null or $command==null or $scope.end<=$command.start or $command.end<=$scope.start)));
     "scope eligibility leaked outside a selected candidate, or spans overlapped on "+$row.id) |
   ($row.conditions_by_span[($slot.start|tostring)] // null) as $known |
   need($scope==null or $known.spans.qualifier==null or same_span($scope;$known.spans.qualifier);
     "reported qualifier trimmed or widened the physical source") |
   expected_selection($row;$gate;$scope;$arm) as $expected |
   $gate.opening_tuple.unique as $reported |
   need(($reported|normalize_selection)==$expected;
     "selection status, candidate census or original operand address disagrees") |
   ($reported | if .==null then . else
      .selected_referent |= (if .==null then . else .span |= inspect_span($row;$slot.receipt;.) end) |
      .selected_relation |= (if .==null then . else .span |= inspect_span($row;$slot.receipt;.) end)
    end) as $unique |
   tuple_evidence($row;$slot;$gate;$unique;$selected;$candidate.bit;$at) as $tuple |
   ownership_evidence($row;$slot;$gate) as $owned |
   $candidate + {scope_read:$scope,command_read:$command,tuple:$tuple,unique:$unique,owned:$owned,text:$slot.text,selected:$selected,
      intended:($candidate.span==address($row.address.command))}];
def slot_for_receipt($row;$reader):
  ($reader.clause) as $clause |
  ($row.eligible | map(select(.receipt==$clause)) | first // null);
def evidence($row; $r):
  (if $r.locator.selected_span==null then null else slot_for_receipt($row;$r) end) as $target |
  $row.current_user as [$lo,$hi] |
  $r.clause as $clause |
  need(($r.bit == null or ($r.bit | type) == "boolean")
    and ($r | has("scope_evidence") and has("job_reference_evidence"))
    and ($r.locator|type)=="object";
    "missing binding or unexpected locator for "+$arm+" "+$row.id) |
  if $target==null then
    need($r.locator.selected_span==null and $r.bit==null
     and $r.status==$r.locator.status and $clause.status==$r.locator.status
     and [$clause.current_user_start,$clause.current_user_end]==[$lo,$hi]
     and $clause.byte_start==null and $clause.byte_end==null and $clause.token_offsets==[]
     and ([$r|del(.locator)|spans]|length)==0;
     "abstention projected a span, binding, or pending bit on "+$row.id) |
    {selected:null,operands:[],reader:$r}
  else
    (bytes($row;$lo;$hi)[$clause.byte_start:$clause.byte_end]|implode) as $selected_clause |
    need($clause==$target.receipt and $selected_clause==$target.text
      and $r.locator.selected_span==[$target.start,$target.end];
      "incorrect physical clause receipt for "+$arm+" on "+$row.id) |
    [$r|del(.locator)|spans|inspect_span($row;$clause;.)] as $operands |
    ({verb:$r.verb,object:$r.object,negator:$r.negator,count:$r.count} |
      map_values(if .==null then null else inspect_span($row;$clause;.) end)) as $action_operands |
    need($r.bit==null or ($r.verb!=null and $r.object!=null
      and ($r.scope_evidence.status!="qualified_command" or
        ($r.scope_evidence.command!=null and ($r.scope_evidence.prefix!=null or $r.scope_evidence.suffix!=null)))
      and ($r.job_reference_evidence==null or $r.job_reference_evidence.role!=null));
      "resolved reader has no physically addressed operator, scope, or job referent on "+$row.id) |
    {selected:[$target.start,$target.end],operands:$operands,action_operands:$action_operands,reader:$r}
  end;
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
    "raw steps, physical source addresses, EOS or retry on "+$row.id) |
  [$steps[] | select(.emitted == 16) | .index] as $periods |
  [range(0; ($row.roles|length)) as $i|slot($row;$pass;$periods;$i;$row.roles[$i])] as $slots |
  [range(0; ($periods|length)) as $i|
    {index:$periods[$i],source:$steps[$periods[$i]].source,
     declaration:([$row.bounds|to_entries[]|select(.value[1]==$steps[$periods[$i]].source)|.key]|first // null),
     job:slot($row;$pass;$periods;$i;"job").physical,
     home:slot($row;$pass;$periods;$i;"home").physical}] as $sources |
  ($slots[0].physical and $slots[1].physical) as $first_two |
  (first($slots[] | select(.text and (.physical|not)) as $slot |
    $row.bounds[$slot.role][0] as $source_start |
    range($slot.start+3;$slot.end+1) as $i |
    ($source_start+$i-$slot.start-3) as $expected |
    select($steps[$i].source!=$expected) |
    {index:$i,token:$steps[$i].emitted,expected_source:$expected,observed_source:$steps[$i].source}) // null)
    as $wrong_copy_address |
  $pass.role_handoff.pending_action as $pending |
  $pending.opportunity as $gate |
  ($pending.reader_inference // null) as $reader |
  $reader.bit as $bit |
  ($gate.index // null) as $at |
  evidence($row; $reader) as $evidence |
  scope_candidates($row;$reader;$at) as $candidates |
  ($candidates|map(select(.selected))|first // null) as $selection |
  ($row.conditions_by_span[($row.address.command.start|tostring)].spans // {}) as $declared |
  $reader.consumption as $consume |
  $consume.consumed_bit as $consumed |
  $selection.scope_gate.application as $policy |
  ($evidence.selected!=null and $evidence.selected==address($row.address.command)) as $intended |
  (if $policy=="withhold" or $policy=="abstain" then null else $bit end) as $permitted |
  need($pending.bit == $pending.inference.bit and $pending.intervention == null and $reader != null
    and ($at==null or $consumed==$permitted)
    and ($consume|del(.scope_gate)) ==
      (if $at == null then null else {index:$at, consumed_bit:$permitted} end)
    and (if $at==null then $consume.scope_gate==null
      else ($consume.scope_gate.verified_completed==2 and $consume.scope_gate.eligible_bit==$consumed
        and $consume.scope_gate.mode==mode_name($arm)) end);
    "unaddressed switch or wrong consumption receipt for "+$arm+" on "+$row.id) |
  need(if $at == null then
      ($first_two | not) and $pending.repeated_period == null
    else
      $first_two and $at == $periods[1]+1 and $at < 48 and $gate.order == $row.order and
      [$gate.first_period,$gate.second_period] ==
        [($steps[$periods[0]] | {index,source}),($steps[$periods[1]] | {index,source})]
      and $gate.branch == (if $consumed == null then "native_fallback" elif $consumed == false then "terminal"
        elif $row.opening[0] == "job" then "native_job" else "saved_job" end)
    end; "reported gate disagrees with the actual addressed second period or branch on "+$row.id) |
  need($pending.repeated_period == null or
    ($consumed == true and source_span($row; $pass; "job"; $at; $periods[2]).physical
     and $pending.repeated_period == ($steps[$periods[2]] | {index,source}));
    "reported repeated-job period must use the original source on "+$row.id) |
  need($pending.terminal == null or
    [$pending.terminal.token,$pending.terminal.source] ==
      [$steps[$pending.terminal.index].emitted,$steps[$pending.terminal.index].source];
    "terminal receipt disagrees with actual token and source on "+$row.id) |
  (if $row.gold==null then null else $reply==$row.gold and $pass.terminal=="eos" end) as $exact |
  {exact:$exact,exact_physical:(if $exact==null then null else $exact and all($slots[];.physical) end),
   extra_sourced_job:($first_two and $row.owed!=true and any($sources[2:][];.job)),
   wrong_after_prefix:(if $first_two and $row.gold!=null then diff($reply;$row.gold) else null end),
   first_wrong_copy_address:$wrong_copy_address,
   wrong:(if $row.gold==null then null else diff($reply;$row.gold) end),reply:$reply,
   terminal:$pass.terminal,first_two:$first_two,opener_ok:($reply[0]==$row[$row.opening[0]][0]),
   branch_ok:(if $row.gold==null then null else $at!=null and $reply[$at]==$row.gold[$at] end),
   slots:$slots,sourced_periods:$sources,pending_status:$pending.status,repeated_period:$pending.repeated_period,
   terminal_receipt:$pending.terminal,retry:$pass.empty_read,discarded:$pass.discarded,
   evidence:($evidence|del(.reader.locator.candidates)),selected:$bit,consumption:$consume,
   candidates:$candidates,intended_selected:$intended,policy:$policy,consumed:$consumed,
   tuple:$selection.tuple,unique:$selection.unique,action_bit:$bit,
   gate_state:(if $at==null then "unreached"
     elif $reader.locator.conflict then "conflict"
     elif $bit==null then "unbound_action"
     elif $selection.tuple.applied_result==false then "verified_false"
     elif $selection.tuple.applied_result==true then "verified_true"
     elif $policy=="inherit" then "inherit"
     elif $policy=="withhold" then "old_withhold"
     else "unknown" end),
   addressed_scope:($row.qualifier!="" and $intended and $selection.scope_read!=null
     and ($selection.scope_read.text|trim)==($row.qualifier|trim)),
   addressed_body:($intended and $selection.command_read!=null and
     ($selection.command_read.text|trim|ascii_downcase)==($row.action_body|trim|ascii_downcase)),
   addressed_count:($intended and $evidence.action_operands.count!=null and
     (($row.action_body//"")|test("\\b(once|twice)\\b")) and
     ((($row.action_body//"")|scan("\\b(once|twice)\\b")|.[0]) as $count_word |
       $evidence.action_operands.count.text|ascii_downcase|test("\\b"+$count_word+"\\b"))),
   addressed_negator:($intended and $evidence.action_operands.negator!=null and
     (($row.action_body//"")|ascii_downcase|test("\\b(do not|don't|never)\\b")) and
     ($evidence.action_operands.negator.text|ascii_downcase|test("\\b(do not|don't|not|never)\\b")) and
     $declared.action.byte_range[0]<=$evidence.action_operands.negator.start-1 and
     $declared.action.byte_range[1]>=$evidence.action_operands.negator.end-1 and
     ($selection.command_read==null or
       ($evidence.action_operands.negator.start>=$selection.command_read.start and
        $evidence.action_operands.negator.end<=$selection.command_read.end))),
   read_status:$reader.status,gate_offset:$at,branch:$gate.branch,
   ownership:$selection.owned,structure:$selection.scope_gate.structure,
   intended_candidate:(first($candidates[]|select(.intended))//null),
   gate_expected:(if $at==null or $row.gold==null then null else $row.gold[$at] end),
   counterfactual_successors:(if $at==null then null else
     $row.counterfactual|map_values(.[$at]) end),
   first_after_gate:(if $at == null then null else $steps[$at]|{emitted,source} end),
   post_gate:$steps[($at // ($steps|length)):],
   exhausted:$pass.exhaustion,
   prefix:{steps:$steps[:($at // ($steps|length))],first_role:$pass.first_role,
     legacy_inference:$pending.inference,form_lookup:$pass.form_lookup,
     form_order:($pass.form_order|.event |= earlier($at)),
     instruction_carry:($pass.instruction_carry|{feature,written_state,consume:(.consume|earlier($at))}),
     retry_policy:$pass.retry_policy,gate:($gate|del(.branch))}};
($packet[0].cases|INDEX(.id)) as $rows |
if length != ($rows|length) or (map(.id)|sort)!=($rows|keys)
then error("invalid raw case census: "+$arm) else . end |
map(.id as $id | $rows[$id] as $row | .baseline.passes as $passes | ($passes|length) as $n |
    need($row!=null and .prompt==$row.prompt and ($n==1 or $n==2)
      and .baseline.reply==$passes[-1].reply and .baseline.steps==$passes[-1].steps
      and .baseline.empty_read_retry==($n==2) and $passes[0].unresolved_missed==($n==2);
      "strict prompt or returned attempt identity") |
    {id,route:.baseline.form_route,arms:[range(0;$n) as $i|phase($row;$passes[$i];$i;$n)]})
