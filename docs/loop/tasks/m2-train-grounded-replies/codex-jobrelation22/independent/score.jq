def check($ok; $why): if $ok then . else error($why) end;
def step_info($pass; $at):
  $pass.steps[$at] | if .==null then null else
    {index,emitted,source,form,form_index,entry,action,incoming_cursor,lookup_cursor,fallback}
  end;
def period_indices($reply): [range(0; $reply|length) | select($reply[.]==16)];
def source_bounds($span; $role): [$span[$role+"_entry_start"],$span[$role+"_value_end"]];
def sentence($p; $tape; $ref; $span; $role; $start; $end):
  source_bounds($span; $role) as [$left,$period] |
  (if $end==null or $start==null then [] else $p.steps[$start:$end+1] end) as $steps |
  ($steps|map(.emitted)) as $actual |
  ($steps[3:]|map(.source)) as $addresses |
  {role:$role,start:$start,end:$end,text:($actual==$ref[$role]),
   value_addresses:$addresses,expected_addresses:[$left,$period],
   physical:($actual==$ref[$role] and $addresses==[range($left;$period+1)]
     and ($steps[3:]|map(.emitted))==$tape[$left:$period+1]),
   period:(if $end==null then null else step_info($p;$end) end)};
def first_wrong($reply; $wanted):
  first(range(0; [$reply,$wanted]|map(length)|max) as $k |
    select($reply[$k]!=$wanted[$k]) | [$k,$wanted[$k],$reply[$k]]) // null;
def read_identity: if .==null then null else [.token,.source,.entry] end;
def actual_identity: if .==null then null else [.emitted,.source,.entry] end;
def verify_relation($p; $i; $s; $at):
  $p.role_handoff.relation as $record |
  if $mode=="handoff-key" then check($record==null;"predecessor relation trace")
  else
    $record.event as $event |
    check($record.mode==($mode|ltrimstr("relation-")) and ($event==null)==($at==null);
      "single relation event at real key consumption: "+$i.id) |
    if $event==null then . else
      $i.prompt as $tape | ($tape|length)-8 as $question |
      $i.job_entry_start as $value | ($value-2) as $origin |
      $s.job_value_end as $period |
      $p.steps[$at] as $step |
      ($event.emitted|read_identity) as $emitted |
      check([$event.index,$event.incoming_cursor,$event.lookup_cursor]==[$at,$step.incoming_cursor,$step.lookup_cursor]
        and [$event.question_tail_address,$event.question_tail_token]==[$question,$tape[$question]]
        and $emitted==($step|actual_identity)
        and ($event.proposal==null or $event.proposal.source==null or
          $event.proposal.token==$tape[$event.proposal.source]);
        "relation boundary, question fence and emitted winner: "+$i.id) |
      if $record.mode=="veto" then
        ($event.proposal.entry[0]==2 and $event.proposal.source==$question) as $must_veto |
        check(if $must_veto then
          $event.status=="question_pointer_vetoed" and $event.rejected==$event.proposal
          and ($event.selected.entry[0]!=2 or $event.selected.source!=$question)
          and ($step.entry[0]!=2 or $step.source!=$question)
        else $event.status=="veto_ineligible" and $event.rejected==null end;
          "veto eligibility and actual fallback: "+$i.id)
      else
        [range(1;$tape|length) | select(.!=$origin and $tape[.]==$tape[$origin])][-1] as $rival |
        check([$event.expected_source,$event.expected_token,$event.value_address,$event.period_address]
          ==[$origin,$tape[$origin],$value,$period]; "original job relation identity: "+$i.id) |
        if $record.mode=="wrong" then
          check(if $rival==null then $event.status=="rival_unavailable" and $event.candidate==null
          else $event.status=="wrong_address" and $event.candidate.source==$rival
            and $event.candidate.token==$tape[$origin] and $event.same_token
            and $event.candidate_cursor==$rival-1 and $event.rejected==$event.candidate
          end; "same-token distinct address rejected: "+$i.id) |
          check(($event.selected|read_identity)==($event.proposal|read_identity)
            and all($p.role_handoff.job_reads[]; .index>$at); "rejected source preserves native resolution: "+$i.id)
        else
          $p.role_handoff.job_reads as $reads |
          check($event.status=="authenticated" and $event.same_token and $event.rejected==null
            and $event.candidate_cursor==$origin-1 and $event.candidate.source==$origin
            and ($event.candidate|read_identity)==$emitted
            and ($reads|length)>0 and ($reads|length)<=$period-$origin+1
            and ($reads|map(.source))==[range($origin;$origin+($reads|length))]
            and all($reads[]; . as $r |
              $p.steps[$r.index] as $actual |
              $actual.action=="role_job_copy" and $r.index==($at+$r.source-$origin)
              and [$r.token,$r.source,$r.incoming_cursor,$r.lookup_cursor]
                  ==[$actual.emitted,$actual.source,$actual.incoming_cursor,$actual.lookup_cursor]
              and $r.cursor==$r.source-1
              and ($r.index==$at or ($r.incoming_cursor==$r.cursor and $r.lookup_cursor==$r.cursor)))
            and $p.role_handoff.job_period==(if $reads[-1].source==$period then $reads[-1] else null end);
          "authenticated relation, live cursor and any actual physical period: "+$i.id)
        end
      end
    end
  end;
def score_pass($p; $k; $n; $i; $ref; $span):
  $p.reply as $reply | $i.prompt as $prompt | ($prompt+$reply) as $tape |
  check($p.empty_read==($k==1) and $p.discarded==($k<$n-1)
    and ($p.steps|map(.index))==[range(0;$reply|length)]
    and ($p.steps|map(.emitted))==$reply
    and ($p.terminal=="eos")==($reply[-1]==1)
    and all($reply[:-1][]; .!=1)
    and $p.unresolved_missed==any($p.miss_events[]; .resolution=="unresolved")
    and all($p.steps[]; .source==null or
      (.source>=0 and .source<($prompt|length)+.index and $tape[.source]==.emitted));
    "attempt or step/source identity: "+$i.id) |
  period_indices($reply) as $ends |
  [0, ($ends[0]|if .==null then null else .+1 end),
      ($ends[1]|if .==null then null else .+1 end),
      ($ends[2]|if .==null then null else .+1 end)] as $starts |
  (if $ref.order=="home_first" then ["home","job","job"] else ["job","home","job"] end)
    + (if $ref.fourth_role!=null then [$ref.fourth_role] else [] end) as $roles |
  [range(0;$roles|length) as $s |
    sentence($p;$prompt;$ref;$span;$roles[$s];$starts[$s];$ends[$s])] as $sentences |
  first_wrong($reply;$ref.gold) as $wrong |
  $p.role_handoff.key_recovery as $key |
  $p.role_handoff.release as $release |
  (if $key.status=="consumed" then $key.index+1 else null end) as $opportunity |
  check($opportunity==null or
    ($release.job_selected and $release.index==$key.index and
     $key.origin.winner==$key.reread.winner and $key.consumed_token==2997 and
     $reply[$key.index]==2997 and $p.steps[$key.index].source==null and
     $p.role_handoff.home_period.index+1==$key.index and
     $p.role_handoff.home_period.source==$span.home_value_end and
     $p.steps[$key.index-1].emitted==16);
    "saved key release identity: "+$i.id) |
  verify_relation($p;$i;$span;$opportunity) |
  {phase:$k,returned:($p.discarded|not),terminal:$p.terminal,
   exact:($p.terminal=="eos" and $reply==$ref.gold),reply:$reply,
   wrong:$wrong,wrong_step:(if $wrong==null then null else step_info($p;$wrong[0]) end),
   sentences:$sentences,prebranch_ok:($reply[:($ref.prefix|length)]==$ref.prefix),
   saved_opening:$opportunity,after_saved:(if $opportunity==null then null else step_info($p;$opportunity) end),
   antecedent:(if $opportunity==null then null else {opening:$p.first_role,
     steps:($p.steps[:$opportunity]|map({index,emitted,source,entry,incoming_cursor,lookup_cursor,action})),
     release:$release,key:$key,home_reads:$p.role_handoff.home_reads} end),
   after_second:(if $starts[2]==null then null else step_info($p;$starts[2]) end),
   end_step:step_info($p;($reply|length)-1),
   relation:($p.job_relation // $p.role_handoff.relation // null)};

($strict[0].rows|INDEX(.id)) as $inputs |
($references[0]|INDEX(.id)) as $gold |
($spans[0]|INDEX(.id)) as $addresses |
check(length==($inputs|length) and length==($gold|length) and length==($addresses|length)
  and (map(.id)|unique|length)==length; "one trace per sealed input") |
map(. as $row | $inputs[$row.id] as $i | $gold[$row.id] as $g | $addresses[$row.id] as $s |
  .baseline.passes as $passes | ($passes|length) as $n |
  check($i!=null and $g!=null and $s!=null and .prompt==$i.prompt and ($n==1 or $n==2)
    and .baseline.empty_read_retry==($n==2) and $passes[0].unresolved_missed==($n==2)
    and .baseline.reply==$passes[-1].reply and .baseline.steps==$passes[-1].steps;
    "input tape or actual retry identity: "+$row.id) |
  {id,order:$g.order,pair:$g.order_pair,wording:$g.wording,stratum:$g.stratum,ending:$g.ending,
   mention:$g.mention_order,fourth:($g.fourth_role//"stop"),retry:($n==2),
   phases:[range(0;$n) as $k | score_pass($passes[$k];$k;$n;$i;$g;$s)]})
