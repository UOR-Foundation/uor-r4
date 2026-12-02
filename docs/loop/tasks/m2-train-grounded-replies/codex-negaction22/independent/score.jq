def require($ok;$why): if $ok then . else error($why) end;
def physical_prefix($at): {
  steps:.steps[:$at], reply:.reply[:$at],
  events:[.miss_events[] | select(.index<$at)],
  job_copy:(.job_copy|del(.next_lookup,.next_exhaustion)),
  direct_retry_evidence:(.direct_retry_evidence|del(.retry_event_ordinals)),
  copy_evidence:(.copy_evidence|del(.retry_event_ordinals)),
  retry_policy,empty_read
};
def first_wrong($reply;$gold;$target):
  first(range(0;([($reply|length),($gold|length)]|max)) | select($reply[.]!=$gold[.])) as $offset |
  {index:$offset,relative:($offset-$target),expected:$gold[$offset],actual:$reply[$offset]};
def score($gold;$target):
  . as $pass |
  {
    exact:(.terminal=="eos" and .reply==$gold),
    terminal,reply,
    wrong:(if .reply==$gold then null else first_wrong(.reply;$gold;$target) end),
    reached:(.job_copy.release.index==($target-1)),
    branch_exact:(.steps[$target].emitted==$gold[$target]),
    step:.steps[$target],exhaustion,third_period:(.third_period|del(.native_read.ladder)),
    fourth_home:(.fourth_home|{gate}),instruction_carry,
    period:.job_copy.release,
    unresolved:[.miss_events[]|select(.resolution=="unresolved")|{index,form,entry,dependency}]
  };
($refs[0]|INDEX(.id)) as $g |
($strict[0].rows|INDEX(.id)) as $i |
($frozen[0]|INDEX(.id)) as $f |
require(length==($refs[0]|length) and (map(.id)|unique|length)==($refs[0]|length);"unique output census") |
map(. as $row | $g[.id] as $ref | $f[.id] as $control | $i[.id] as $in |
  require($ref!=null and $control!=null and $in!=null and .prompt==$in.prompt;
    "input binding "+.id) |
  .baseline.passes as $p |
  require(($p|length)==1 or ($p|length)==2;"pass census "+.id) |
  require(.baseline.reply==$p[-1].reply and
    .baseline.empty_read_retry==(($p|length)==2) and
    $p[0].discarded==(($p|length)==2) and $p[-1].discarded==false and
    $p[0].unresolved_missed==(($p|length)==2) and
    all($p[];.unresolved_missed==any(.miss_events[];.resolution=="unresolved"));
    "retry accounting "+.id) |
  ($ref.prefix|length) as $target |
  [range(0;($p|length)) as $n |
    $p[$n] as $pass |
    ($control.baseline.passes | map(select(.empty_read==$pass.empty_read))|first) as $same |
    require($pass.empty_read==($n==1) and [$pass.steps[].emitted]==$pass.reply;
      "phase/token tape "+.id) |
    require(($pass.terminal=="eos")==($pass.reply[-1]==1) and all($pass.reply[:-1][];.!=1);
      "first EOS terminal accounting "+.id) |

    ($pass|score($ref.gold;$target)) as $score |
    require(($score.reached|not) or (
      $pass.reply[:$target]==$ref.prefix and
      ($pass.steps[$target] // $pass.exhaustion).incoming_cursor==$pass.job_copy.release.source and
      ($pass.steps[$target] // $pass.exhaustion).lookup_cursor==$pass.job_copy.release.source and
      ($pass.steps[$target-1]|[.emitted,.source])==[$pass.job_copy.release.token,$pass.job_copy.release.source]
    );"physical release at target "+.id) |
    $score + {
      phase:$n,has_same_phase_control:($same!=null),
      prefix_parity:($same!=null and ($pass|physical_prefix($target))==($same|physical_prefix($target)))
    }
  ] as $scores |
  {id,pair:$ref.pair,intent:$ref.intent,ending:$ref.ending,wording:$ref.wording,
   expected_branch:$ref.gold[$target],assignment:$ref.assignment,value_pair:$ref.value_pair,
   arm:$arm,passes:$scores}
)
