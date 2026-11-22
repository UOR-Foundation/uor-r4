def require($ok;$why): if $ok then . else error($why) end;
def pivot: .job_copy.release.index + 1;
def phase($target): {
  steps:.steps[:$target], reply:.reply[:$target],
  events:[.miss_events[] | select(.index<$target)],
  job_copy:(.job_copy|del(.next_lookup,.next_exhaustion)),
  direct_retry_evidence:(.direct_retry_evidence|del(.retry_event_ordinals)),
  copy_evidence:(.copy_evidence|del(.retry_event_ordinals)),
  retry_policy, empty_read
};
def first_wrong($pass;$gold):
  $pass.reply as $a |
  first(range(0;([($a|length),($gold|length)]|max)) | select($a[.]!=$gold[.])) as $j |
  {index:$j,relative:($j-($pass|pivot)),expected:$gold[$j],actual:$a[$j],
   action:($pass.steps[$j].action // $pass.exhaustion.action),source:($pass.steps[$j].source // null)};
def score($pass;$gold;$target):
  {exact:($pass.terminal=="eos" and $pass.reply==$gold),
   terminal:$pass.terminal,reply:$pass.reply,
   wrong:(if $pass.reply==$gold then null else first_wrong($pass;$gold) end),
   target_step:$pass.steps[$target], target_exhaustion:(if $pass.steps[$target]==null then $pass.exhaustion else null end),
   branch_exact:($pass.steps[$target].emitted==$gold[$target]),
   fourth_home_gate:$pass.fourth_home.gate,
   third_period:$pass.third_period, period:$pass.job_copy.release,
   unresolved:[$pass.miss_events[]|select(.resolution=="unresolved")|{index,form,entry,dependency}],
   pre_target_events:[$pass.miss_events[]|select(.index<$target)|{index,form,entry,resolution}]
  };
($refs[0]|INDEX(.id)) as $g |
($strict[0].rows|INDEX(.id)) as $i |
($frozen[0]|INDEX(.id)) as $f |
require(length==256 and (map(.id)|unique|length)==256;"output census") |
map(. as $row | $g[.id] as $ref | $f[.id] as $control | $i[.id] as $in |
  require($ref!=null and $control!=null and $in!=null and .prompt==$in.prompt;"input binding "+.id) |
  .baseline.passes as $p |
  require(($p|length)==1 or ($p|length)==2;"pass census "+.id) |
  require(.baseline.reply==$p[-1].reply and
    .baseline.empty_read_retry==(($p|length)==2) and
    $p[0].discarded==(($p|length)==2) and $p[-1].discarded==false and
    $p[0].unresolved_missed==(($p|length)==2) and
    all($p[];.unresolved_missed==any(.miss_events[];.resolution=="unresolved"));"selective retry "+.id) |
  $control.baseline.passes[0] as $first_control |
  ($first_control|pivot) as $target |
  require($target>0 and $target==($ref.prefix|length) and
    ($p[0]|phase($target))==($first_control|phase($target)) and
    $p[0].reply[:$target]==$ref.prefix;"first physical prefix "+.id) |
  [range(0;($p|length)) as $n |
    $p[$n] as $pass |
    ($control.baseline.passes | map(select(.empty_read==$pass.empty_read))|first) as $same |
    ($pass|pivot) as $k |
    require($pass.empty_read==($n==1);"phase "+$row.id) |
    require($k==$target and
      ($pass.steps[$k] // $pass.exhaustion).incoming_cursor==$pass.job_copy.release.source and
      ($pass.steps[$k] // $pass.exhaustion).lookup_cursor==$pass.job_copy.release.source and
      ($pass.steps[$k-1]|[.emitted,.source])==[$pass.job_copy.release.token,$pass.job_copy.release.source] and
      [$pass.steps[].emitted]==$pass.reply;"period or token tape "+$row.id) |
    require(($same==null) or ($pass|phase($k))==($same|phase($k));"same-phase prefix "+$row.id) |
    require(($same==null) or $arm!="native" or
      ($pass.third_period.original_lookup|{ahead,empty_read,forms,history,incoming_cursor,index,lookup_cursor,rows,winner})==
      ($same.third_period.original_lookup|{ahead,empty_read,forms,history,incoming_cursor,index,lookup_cursor,rows,winner});"restored neutral original lookup "+$row.id) |
    $pass.third_period.native_read as $native |
    require(($arm!="native" and $arm!="ordinary") or (
      $pass.third_period.policy==$arm and
      $pass.third_period.placements==[] and
      $pass.third_period.original_lookup.state=="neutral" and
      $pass.third_period.original_lookup.forms==$native.effective_forms and
      $pass.third_period.actual_token==$pass.steps[$k].emitted and
      $pass.third_period.actual_source==$pass.steps[$k].source and
      $native.effective_forms==(if $arm=="native" then $native.promoted_forms else $native.ordinary_forms end) and
      ($native.lexical_input==null or (
        $native.lexical_input.reply_start==($in.prompt|length) and
        $native.lexical_input.turn_tokens==$in.prompt[-30:] and
        $native.lexical_input.open_turn_tokens==$in.prompt[(($in.prompt|rindex(1))+1):]
      )) and
      ($native.ladder==null or
        ($native.ladder.window==(($in.prompt+$pass.reply[:$k])[-192:]) and
         $native.ladder.token==$native.proposal_token))
    );"native search source "+$row.id) |
    score($pass;$ref.gold;$k)+{phase:$n,has_same_phase_control:($same!=null)}
  ] as $scores |
  {id,pair:$ref.pair,intent:$ref.intent,ending:$ref.ending,wording:$ref.wording,
   assignment:$ref.assignment,value_pair:$ref.value_pair,arm:$arm,passes:$scores}
)
