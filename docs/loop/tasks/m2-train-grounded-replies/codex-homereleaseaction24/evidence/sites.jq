# Join the frozen transcript grade to the ordinary reader's actual steps.
def named_address: .words[21] | if type=="number" and .<4294967295 then . else null end;
def named_step:
  if .==null then null else
    {id:.words[22],address:named_address,kind:.words[0],effective:.effective_read,
     lower_proposal:.ladder.copy,cursor:.ordinary_cursor}
  end;
def first_wrong:
  if .==null then null else {offset,expected,actual,expected_piece,actual_piece,reason,original_address,
    named:.selected.address,physical:.selected.physical_address,lower_proposal:.selected.native_copy} end;
def attempt($grade;$steps;$ref;$end):
  $ref.decision_offset as $i | $grade.units[1] as $home |
  {exact:$grade.exact,termination:$grade.stop,steps:$grade.steps,
   wrong:($grade.first_wrong|first_wrong),
   decision:(if $i==null then null else
     {offset:$i,expected:$ref.expected[$i],actual:$grade.ids[$i],
      prior_exact:$grade.decision.previous_prefix_exact,correct:$grade.decision.followed_intent,
      physical_home:($home.prefix_exact_through_opener==true and $home.physical_through_period==true),
      home_source:$home.expected_addresses,
      verified_entry:$home.reads[0].home_entry.decision,
      released:($steps[$i-1].ordinary_cursor // null),
      prefix:$grade.ids[:$i],following:$grade.ids[$i:$i+5],
      observed_reads:[$steps[$i:$i+4][]?|named_step],
      action:($steps[$i].home_release_action // (if ($steps|length)==$i then $end else null end))}
   end),
   actions:([range(0;($steps|length)) as $j | $steps[$j] |
     select(.home_release_action!=null) | {offset:$j,event:.home_release_action,emission:named_step}] +
     (if $end==null then [] else [{offset:($steps|length),event:$end,emission:null}] end))};
($raw|INDEX(.id)) as $actual | ($reference[0]|INDEX(.id)) as $ref |
if (map(.id)|sort)!=($actual|keys) or (map(.id)|sort)!=($ref|keys)
then error("incomplete action capture or grade") else . end |
.[] | . as $row | $actual[.id].record.turns as $turns | $turns[1].question_reader_trace as $trace |
{id,pair,horizon,completion,order,wording,fact,expected_text,arm:$arm,prompt_tokens:($turns[1].prompt_ids|length),
 reached:.grade.reached,retry:.grade.retry,earlier:.grade.earlier_reply,earlier_stop:.grade.earlier_stop,
 first:attempt(.grade.first;($trace.first // []);$ref[.id];$trace.home_release_no_read.first.home_release_action),
 returned:attempt(.grade.returned;($trace.retry // $trace.first // []);$ref[.id];
    (if $trace.retry==null then $trace.home_release_no_read.first else $trace.home_release_no_read.retry end).home_release_action)}
