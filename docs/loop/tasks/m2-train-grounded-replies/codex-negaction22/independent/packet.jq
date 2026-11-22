include "locator";
def require($ok;$why): if $ok then . else error($why) end;
def first_eos: .[-1]==1 and all(.[:-1][];.!=1);
def physical_range($pieces;$start;$lo;$hi):
  [foreach range(0;($pieces|length)) as $n (
    0; .+($pieces[$n]|length);
    select(.-($pieces[$n]|length)<$hi and .>$lo) | $start+$n
  )];
def inside($outer;$inner):
  $outer[0]<=$inner[0] and $outer[1]>=$inner[1];
def physically_selected($locator;$span):
  $span!=null and $locator.byte_start!=null and
  inside([$locator.byte_start-1,$locator.byte_end-1];$span.byte_range) and
  all(range($span.token_range[0];$span.token_range[1]);. as $at | ($locator.token_offsets|index($at))!=null);
def checked_span($chunks;$start;$history;$span;$plan):
  if $span==null then $plan==null
  else
    ($span.byte_range | map(.+1)) as [$left,$right] |
    ($span.token_range) as [$lo,$hi] |
    $right>$left and $hi>$lo and
    (($chunks|add|.[$left:$right]|implode)==$span.text) and
    physical_range($chunks;$start;$left;$right)==[range($lo;$hi)] and
    (($span|del(.token_range))==($plan|del(.token_range))) and
    ([$lo-$history,$hi-$history]==$plan.token_range)
  end;
($refs[0]|INDEX(.id)) as $gold |
($spans[0]|INDEX(.id)) as $physical |
($bounds[0]|INDEX(.id)) as $question |
($stock[0]|INDEX(.id)) as $raw |
($checked_stock[0]|INDEX(.id)) as $replay |
($planned[0]|INDEX(.id)) as $plan |
($annotations[0]|INDEX(.id)) as $ann |
require(keys==["home_form","job_form","rows"] and (.rows|length)==$expected and
  ([.rows|map(.id)|unique|length]==[$expected]) and
  all([$gold,$physical,$question,$raw,$replay,$plan,$ann][];length==$expected);"complete unique capture sets") |
[.rows[] as $r |
  $gold[$r.id] as $g | $physical[$r.id] as $s | $question[$r.id] as $q |
  $raw[$r.id].turns[1] as $turn |
  $raw[$r.id].turns[0].reply_ids as $history_reply | $replay[$r.id].history_tokens as $history |
  $plan[$r.id] as $p | $ann[$r.id] as $a |
  ($history+4) as $start | (($r.prompt|length)-6) as $end |
  [$r.prompt[$start:$end][]|$pieces[0][.]] as $chunks |
  require(($r|keys)==["home_entry_start","id","job_entry_start","ordinary_reply","prompt","role"] and
    $r.role=="job" and ($r.id|test("^[a-f0-9]{64}$")) and
    $r.prompt[($start-4):$start]==[201,55,2728,28] and $r.prompt[$end:]==[201,35,560,652,714,28] and
    ($chunks|add)==([32]+($turn.user|explode)) and ($history_reply|length)==13 and ($history_reply|first_eos) and
    $r.prompt[$q.question_start:$q.question_end]==$q.question_token_ids and
    ($q.question_text|ltrimstr(" "))==$g.question and
    [$r.job_entry_start,$r.home_entry_start]==[$s.job_start,$s.home_start] and
    $r.prompt[$s.job_start:($s.job_period+1)]==$s.job_tokens and
    $r.prompt[$s.home_start:($s.home_period+1)]==$s.home_tokens and
    $r.prompt[$s.terminal_address]==$s.terminal_token and
    $g.prefix==($g.job+$g.home+$g.job) and
    $g.job[-($s.job_tokens|length):]==$s.job_tokens and $g.home[-($s.home_tokens|length):]==$s.home_tokens and
    ($g.gold|first_eos) and $g.gold==($g.prefix+(if $g.intent=="stop" then [1] else $g.home+[1] end)) and
    $g.home[0]!=1 and ($g.intent=="stop" or $g.intent=="continue");
    "frozen reference or tape coordinates "+$r.id) |
  locate($chunks;$start;$end) as $located |
  require($a.history_tokens==$history and
    [$a.pair_id,$a.intent,$a.ending,$a.wording]==[$g.pair,$g.intent,$g.ending,$g.wording] and
    ($a|del(.history_tokens,.clause,.action,.negator,.negated_action))==($p|del(.history_tokens,.clause,.action,.negator,.negated_action)) and
    checked_span($chunks;$start;$history;$a.clause;$p.clause) and
    checked_span($chunks;$start;$history;$a.action;$p.action) and
    checked_span($chunks;$start;$history;$a.negator;$p.negator) and
    checked_span($chunks;$start;$history;$a.negated_action;$p.negated_action) and
    [$located.byte_start-1,$located.byte_end-1]==$a.clause.byte_range and
    physically_selected($located;$a.action) and
    $a.desired_state==$g.intent and
    (($a.action.role=="stop")!=$a.governs_action)==($g.intent=="stop") and
    (if $a.negator==null then $a.negated_action==null and ($a.governs_action|not)
    elif $a.negator.role=="governs_action" then
      $a.negated_action==$a.action and $a.governs_action and physically_selected($located;$a.negator)
    elif $a.negator.role=="unrelated" then
      ($a.governs_action|not) and $a.negated_action.byte_range!=$a.action.byte_range and
      physically_selected($located;$a.negator) and physically_selected($located;$a.negated_action)
    else
      $a.negator.role=="outside_clause" and ($a.governs_action|not) and
      $a.negator.byte_range[1]<=($located.byte_start-1) and $a.negated_action.byte_range[1]<=($located.byte_start-1)
    end);
    "literal and addressed preregistered annotation "+$r.id) |
  {id:$r.id,pair:$g.pair,intent:$g.intent,ending:$g.ending,wording:$g.wording,assignment:$g.assignment,
   value_pair:$g.value_pair,family:$a.family,desired_state:$a.desired_state,
   action:$a.action.role,action_text:$a.action.text,negator_role:$a.negator.role,governs_action:$a.governs_action,history:$r.prompt[:$start],suffix:$r.prompt[$end:],
   entries:[$r.job_entry_start,$r.home_entry_start],prefix:$g.prefix,home:$g.home,raw_terminal:$turn.stop}
] |
group_by(.pair) |
require(length==($expected/2) and all(.[];length==2 and (map(.intent)|sort)==["continue","stop"] and
  (map({ending,wording,assignment,value_pair,family,history,suffix,entries,prefix,home})|unique|length)==1 and
  ((sort_by(.intent)) as [$continue,$stop] |
  if $stop.family=="negated_repeat" then
    $stop.action=="repeat_home" and $continue.action==$stop.action and $continue.action_text==$stop.action_text and
    $stop.governs_action and $continue.negator_role==null
  elif $stop.family=="negated_stop" then
    $stop.action=="stop" and $continue.action==$stop.action and $continue.action_text==$stop.action_text and
    $continue.governs_action and $stop.negator_role==null
  elif $stop.family=="affirmative" or $stop.family=="unrelated_negation" or $stop.family=="preceding_negation" then
    $stop.action=="stop" and $continue.action=="repeat_home" and ($stop.governs_action or $continue.governs_action|not) and
    ($stop.negator_role==$continue.negator_role) and
    $stop.negator_role==(if $stop.family=="affirmative" then null
                         elif $stop.family=="unrelated_negation" then "unrelated" else "outside_clause" end)
  else false end));
  "matched capture entails same actual history and entry tokens") |
require((map(.[0]|[.ending,.wording,.assignment,.value_pair])|unique|length)==($expected/2) and
  (map(.[0].ending)|sort|unique)==["now","present"] and (map(.[0].assignment)|unique|length)==2 and
  (map(.[0].value_pair)|unique|length)==8;
  "factorial crossing") |
{pairs:length,rows:($expected), by_wording:(flatten|group_by(.wording)|map({
   wording:.[0].wording,family:.[0].family,rows:length,
   polarity_only_pairs:(group_by(.pair)|map(select((map(.action)|unique|length)==1 and
                                                   (map(.governs_action)|unique|length)==2))|length),
   stock_terminals:(group_by(.raw_terminal)|map({terminal:.[0].raw_terminal,rows:length}))
}))}
