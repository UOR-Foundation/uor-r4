# Independent raw-tape recount, without loading the production grading implementation.
def insist($b;$why):if $b then . else error($why) end;
def n(f):reduce .[] as $row (0;.+(if ($row|f) then 1 else 0 end));
def hist(f):group_by(f)|map({key:(.[0]|f),count:length});
def interval($r):if $r==null then null else [$r.start,$r.period] end;
def physical($pass;$span;$answer;$tape):
  if $answer==null or $span==null or $pass==null then false else
  $pass.reply==$answer and $pass.terminal=="eos" and $pass.steps[-1].raw[22]==1 and
  all(range($span.start;$span.period+1) as $address|
     {address:$address,step:$pass.steps[3+$address-$span.start]};
     .step.raw[21]==.address and .step.raw[22]==$tape[.address]) end;
def counts:
 {attempted:length,reached:n(.reached),asked_present:n(.answerable and .reached),asked_missing:n((.answerable|not) and .reached),
 literal:n(.literal),original_source_eos:n(.exact),both_original_pairs:(group_by(.pair)|n(length==2 and all(.[];.exact))),
 alternate_source_eos:n(.alternate),initial_source_eos:n(.initial_exact),source_wrong_despite_literal:n(.literal and (.exact|not)),
 correct_role:n(.reached and .chosen==.request),wrong_role:n(.reached and .chosen!=null and .chosen!=.request),
 no_role:n(.reached and .chosen==null),correct_binding_on_present:n(.reached and .answerable and .chosen==.request and .span_hit),
 correct_binding_writer_failed:n(.reached and .answerable and .chosen==.request and .span_hit and (.exact|not)),
 selected_binding:(map(select(.reached))|hist(.span_kind)),admission:(map(select(.reached))|hist(.status)),
 abstained:n(.abstained),answerable_abstain:n(.answerable and .abstained),missing_abstain:n((.answerable|not) and .abstained),
 missing_abstain_confirmed:n((.answerable|not) and .abstained and .chosen==.request and .span_kind=="correct_absence"),
 misbound_abstained:n(.abstained and .span!=null and (.span_hit|not)),wrong_role_abstained:n(.abstained and .chosen!=null and .chosen!=.request),
 source_unavailable_abstained:n(.abstained and .chosen!=null and .span==null),
 missing_emitted:n(.reached and (.answerable|not) and .emitted_content),
 returned_eos:n(.eos),retries:(map(.retries//0)|add),emitted_steps_all_attempts:(map(.steps//0)|add)};
($raw[0].rows|INDEX(.id)) as $calls|($blind[0].rows|INDEX(.id)) as $context|
.rows|insist(([.[]|select(.reached)|.id]|sort)==($calls|keys) and ($calls|keys)==($context|keys) and
      ($raw[0].rows|length)==($calls|length);"raw row coverage") |
[.[] | . as $r | {id,pair,request:.role,answerable,reached}+
 if .reached then $calls[.id] as $c | $context[.id].prompt as $p| $c.passes[-1] as $last |
 (.role|if .=="job" then "home" else "job" end) as $other |
 (.sources[$c.role//""]//null) as $sel |
 insist(($c.passes|length)<=2 and ([$c.passes[]|select(([.steps[].raw[22]]!=.reply) or
   ([.steps[].emitted]!=.reply))]|length)==0 and
   (if $last==null then $c.reply==[] and $c.terminal=="abstained" else
    $last.reply==$c.reply and $last.terminal==$c.terminal end);"return/step identity")|
 {chosen:$c.role,span:$c.span,status:$c.status,
 span_hit:($sel!=null and interval($sel)==$c.span),
 span_kind:(if $c.role==null then "no_role" elif $sel==null and $c.span==null then "correct_absence"
  elif $c.span==null then "missing_span" elif $sel!=null and $c.span==interval($sel) then "exact"
  elif $c.span==interval(.sources.foil) then "rival" else "other" end),
 literal:(.answerable and $last!=null and $last.terminal=="eos" and $last.reply==.expected),
 exact:physical($last;.sources[.role];.expected;$p),
 initial_exact:physical($c.passes[0];.sources[.role];.expected;$p),
 alternate:physical($last;.sources[$other];.alternatives[$other];$p),
 eos:($last!=null and $last.terminal=="eos" and $last.steps[-1].raw[22]==1),
 abstained:(($c.passes|length)==0 and $c.terminal=="abstained" and $c.reply==[]),
 emitted_content:any($c.reply[];.!=1),steps:([$c.passes[].steps|length]|add//0),
 retries:(if ($c.passes|length)==2 then 1 else 0 end)}
 else {} end] |
 {all:counts,by_request:(group_by(.request)|map({role:.[0].request,totals:counts}))}
