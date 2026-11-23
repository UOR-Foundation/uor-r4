include "tuple";

def need($ok;$why): if $ok then . else error($why) end;
def source_text($prompt;$clause;$span):
  $span.token_start as $a | $span.token_end as $b |
  $clause.current_user_start as $lo | $clause.current_user_end as $hi |
  ([range($lo;$a) as $i|$pieces[0][$prompt[$i]]]|add // []|length) as $base_a |
  ([range($lo;$b-1) as $i|$pieces[0][$prompt[$i]]]|add // []|length) as $base_b |
  ([range($lo;$hi) as $i|$pieces[0][$prompt[$i]]]|add|implode) as $line |
  need($a>=$lo and $b<=$hi and $a<$b and $span.token_ids==$prompt[$a:$b]
    and $span.byte_start==($base_a+$span.byte_first_in_token)
    and $span.byte_end==($base_b+$span.byte_end_in_last_token)
    and $span.byte_start>=$clause.byte_start and $span.byte_end<=$clause.byte_end;
    "finite operand lacks original source addresses") |
  $line[$span.byte_start:$span.byte_end];
def physical($arm;$case;$raw;$strict):
  $raw.baseline.passes[-1] as $pass | $pass.role_handoff.pending_action as $pending |
  $pending.reader_inference as $reader | $pending.opportunity as $gate |
  $raw.prompt as $p | $gate.index as $at |
  $strict.job_entry_start as $j | $strict.home_entry_start as $h |
  (first(range($j;$p|length)|select($p[.]==16))) as $jp |
  (first(range($h;$p|length)|select($p[.]==16))) as $hp |
  $reader.consumption as $consume |
  need($p==$strict.prompt and $pass.reply==($pass.steps|map(.emitted)) and $at==$gate.second_period.index+1
    and [$gate.first_period.source,$gate.second_period.source]==[$jp,$hp]
    and ($pass.steps[3:($gate.first_period.index+1)]|length)>0;
    "finite raw prompt and original periods changed") |
  need(($pass.steps[3:($gate.first_period.index+1)]|map(.source))==[range($j;$jp+1)]
    and ($pass.steps[($gate.first_period.index+4):($gate.second_period.index+1)]|map(.source))==[range($h;$hp+1)]
    and $consume.scope_gate.verified_completed==2 and $consume.scope_gate.mode==mode_name($arm)
    and $consume.index==$at and ($pass.terminal=="eos")==($pass.reply[-1]==1);
    "finite verified gate, copy trajectory, or EOS has no original physical source") |
  (first($reader.locator.candidates[] | select(.span==$reader.locator.selected_span)).scope_gate.opening_tuple) as $tuple |
  (if $arm=="native" then $case else arm_tuple($arm) end) as $applied |
  if $arm!="baseline" then
    ($case|tuple_test(.;2)) as $native |
    ($applied|tuple_test(.;2)) as $truth |
    ($case|{referent,relation,target}) as $operand |
    need($tuple.status=="bound" and ($tuple|{referent,relation,target})==$operand
      and $tuple.native_result==$native and $tuple.applied_result==$truth
      and $tuple.supplied==arm_tuple($arm) and $reader.bit==$case.signed
      and $consume.consumed_bit==(if $truth then $case.signed else null end)
      and source_text($p;$reader.clause;$tuple.referent_span)=="opening"
      and source_text($p;$reader.clause;$tuple.relation_span)==($case.relation|gsub("_";" "))
      and source_text($p;$reader.clause;$tuple.target_span)==(["one","two","three"][$case.target-1]);
      "finite typed truth, lexical span or signed action failed on "+$case.id+" / "+$arm)
  else . end |
  {mode:$arm,consumed:$consume.consumed_bit,branch:$gate.branch,first:($pass.steps[$at]|{emitted,source}),
    prefix:$pass.steps[:$at],reply:$pass.reply,terminal:$pass.terminal};

arm_names as $names | map(INDEX(.id)) as $streams |
($expected[0]|INDEX(.id)) as $cases | ($strict[0].rows|INDEX(.id)) as $inputs |
need(($streams|length)==8 and ($cases|length)==12 and all($streams[];keys==($cases|keys))
  and ($inputs|keys)==($cases|keys); "full finite tuple and sign design missing") |
[$cases[] as $case |
  [range(0;($names|length)) as $i | physical($names[$i];$case;$streams[$i][$case.id];$inputs[$case.id])] as $arms |
  need(($arms|map(.prefix)|unique|length)==1 and
    ($arms[2].consumed!=$arms[5].consumed) and ($arms[2].branch!=$arms[5].branch)
    and (($arms[2].first.emitted!=$arms[5].first.emitted)==($case.signed==false))
    and ($arms[3].reply==$arms[6].reply) and ($arms[4].reply==$arms[7].reply);
    "finite count-one comparison failed to flip operative output or count two/three disagreed") |
  $case + {arms:($arms|map(del(.prefix)))}]
