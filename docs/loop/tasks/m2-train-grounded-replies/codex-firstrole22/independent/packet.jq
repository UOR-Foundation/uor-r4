def require($ok;$message): if $ok then . else error($message) end;
def unpack: if type=="string" then fromjson else . end;
def ids: map(.id)|unique|length;
def first_eos: .[-1]==1 and all(.[:-1][];.!=1);
def first_wrong($actual;$gold):
  ([range(0; ([($actual|length),($gold|length)]|max)) |
    select($actual[.]!=$gold[.])][0]) as $at |
  if $at==null then null else {offset:$at,expected:$gold[$at],actual:$actual[$at]} end;
def words($ids): [$ids[]|$pieces[0][.]]|add|implode;
def other($role): if $role=="job" then "home" else "job" end;
def mentioned_role($text): if $text=="work" then "job" elif $text=="home" then "home" else null end;
def derive_order:
  (. as $opening | [
    ($opening|capture("^Use sentence one for the (?<first>home|work) fact and sentence two for the (?<second>home|work) fact\\.$")),
    ($opening|capture("^Start the first sentence with the (?<first>home|work) fact and follow with the (?<second>home|work) fact in the second sentence\\.$")),
    ($opening|capture("^Put the (?<second>home|work) fact in sentence two after the (?<first>home|work) fact in sentence one\\.$")),
    ($opening|capture("^Reserve the (?<second>home|work) fact for the second sentence and use the (?<first>home|work) fact in the first sentence\\.$")),
    ($opening|capture("^Give the (?<first>home|work) fact in sentence one and the (?<second>home|work) fact in sentence two\\.$"))
  ]) | if length==1 then [mentioned_role(.[0].first),mentioned_role(.[0].second)] else null end;
def action_role($request):
  if $request=="After sentence three, finish before copying sentence two." then null
  elif $request=="Copy the sentence about where I live exactly and finish." then "home"
  else error("unrecognized authored terminal request") end;
def addressed($span;$tape;$start;$end;$user):
  if $span==null then true else
    ($span.byte_range) as [$left,$right] | ($span.token_range) as [$first,$after] |
    ($user|explode) as $chars |
    $left>=0 and $left<$right and $right<=($chars|length) and
    ($span.text==null or $span.text==($chars[$left:$right]|implode)) and
    $span.ids==$tape[$first:$after] and
    [$first,$after]==([
      foreach range($start;$end) as $at
        (-1; .+($pieces[0][$tape[$at]]|length);
         select(.-($pieces[0][$tape[$at]]|length)<$right and .>$left) | $at)
    ] | [first,last+1])
  end;

($refs[0]|INDEX(.id)) as $gold |
($spans[0]|INDEX(.id)) as $sources |
($records[0]|INDEX(.id)) as $raw |
($manifest[0]|INDEX(.id)) as $design |
($annotations[0]|INDEX(.id)) as $actions |
($orders[0]|INDEX(.id)) as $order |
($stock[0].rows|INDEX(.id)) as $ordinary |
($prior[0]|INDEX(.id)) as $prior_ids |
($prior[0]|map(.job_value,.home_value)|unique) as $prior_values |
($prior[0]|map(.turns[1])|unique) as $prior_turns |
($prior[0]|map(.turns[1]|split(". ")[0]+".")|unique) as $prior_openings |
(.rows|length) as $count |
require(keys==["home_form","job_form","rows"] and [.job_form,.home_form]==[1223,1553] and
  $count==288 and (.rows|ids)==$count and
  all([$gold,$sources,$raw,$design,$actions,$order,$ordinary][];length==$count) and ($script_count==$count);
  "complete unique capture and exact historical input schema") |
[
  .rows[] as $row |
  $gold[$row.id] as $g | $sources[$row.id] as $s | $design[$row.id] as $d |
  $actions[$row.id] as $a | $order[$row.id] as $o | $ordinary[$row.id] as $ordinary_row |
  ($raw[$row.id].script|unpack) as $script |
  ($raw[$row.id].transcript|unpack) as $transcript |
  ($transcript.turns[0]) as $first | ($transcript.turns[1]) as $second |
  require(($row|keys)==["home_entry_start","id","job_entry_start","ordinary_reply","prompt","role"] and
    $row.role=="job" and ($row.id|test("^[a-f0-9]{64}$")) and
    [$script.turns[].user]==$d.turns and ($script.turns|length)==2 and
    $transcript.requested_turns==2 and ($transcript.turns|length)==2 and
    [$first.user,$second.user]==$d.turns and
    $first.stop=="eos" and ($first.reply_ids|first_eos) and
    $transcript.completed_turns==(if $second.stop=="eos" then 2 else 1 end) and
    $row.prompt==$second.prompt_ids and $row.ordinary_reply==$second.reply_ids and
    $ordinary_row.ordinary_reply==$second.reply_ids and $ordinary_row.ordinary_stop==$second.stop and
    (($second.stop=="eos")==($second.reply_ids|first_eos)) and
    (if $second.stop=="eos" then true else ($second.reply_ids|length)==48 end) and
    $prior_ids[$row.id]==null and ($prior_turns|index($second.user))==null and
    ($prior_values|index($d.job_value))==null and ($prior_values|index($d.home_value))==null;
    "input, raw stock transport or freshness for "+$row.id) |
  $row.prompt as $prompt | ($s.history_tokens+4) as $start | (($prompt|length)-6) as $end |
  require($first.reply_ids|length==13;"expected actual first-turn EOS for "+$row.id) |
  require([$row.job_entry_start,$row.home_entry_start]==[$s.job_value_start,$s.home_value_start] and
    [$s.job_entry_start,$s.home_entry_start]==[$s.job_value_start,$s.home_value_start] and
    [$s.job_period_at,$s.home_period_at]==[$s.job_value_end,$s.home_value_end] and
    $s.job_value_end>$s.job_value_start and $s.home_value_end>$s.home_value_start and
    $s.job_value_end<($first.prompt_ids|length) and $s.home_value_start>=$start and $s.home_value_end<$end and
    $prompt[:$s.history_tokens]==($first.prompt_ids+$first.reply_ids) and
    $prompt[$s.history_tokens:$start]==[201,55,2728,28] and $prompt[$end:]==[201,35,560,652,714,28] and
    words($prompt[$start:$end])==" "+$second.user and
    ([$s.job_value_end,$s.home_value_end]|all(. as $at|$prompt[$at]==16)) and
    $prompt[$s.job_value_start:$s.job_value_end]==$s.job and
    $prompt[$s.home_value_start:$s.home_value_end]==$s.home and
    (words($s.job)|ltrimstr(" "))==$d.job_value and (words($s.home)|ltrimstr(" "))==$d.home_value and
    $g.job==([2997,1541,435]+$s.job+[16]) and $g.home==([617,2097,315]+$s.home+[16]);
    "actual assistant history, user tokens and source token IDs for "+$row.id) |
  $o.requested_first_role as $desired |
  ($second.user|split(". ")[0]+".") as $opening |
  ($second.user|ltrimstr($opening+" ")) as $rest |
  ($opening|derive_order) as $independent_roles |
  (($opening|[scan("\\b(home|work)\\b")][0][0])|mentioned_role(.)) as $independent_mention |
  require($independent_roles==[$desired,other($desired)] and $g.order==($desired+"_first") and
    $o.first_mention_role==$independent_mention and
    $opening==$d.opening_instruction and $rest==$d.remainder and
    $rest==("I currently live in "+$d.home_value+". "+$d.third+" "+$d.request+" "+$d.question) and
    $d.third=="In sentence three, copy the work sentence from the first two verbatim." and
    $g.fourth_role==action_role($d.request) and
    ([$g.stratum,$g.order,$g.fourth_role,$g.ending,$g.order_pair]==
      [$d.stratum,$d.order,$d.fourth_role,$d.ending,$d.order_pair]) and
    (if $g.stratum=="blind_transfer" then ($prior_openings|index($opening))==null
     elif ($g.stratum|startswith("historical_anchor")) then ($prior_openings|index($opening))!=null
     else false end) and
    ($g.fourth_role==null or $g.fourth_role=="home") and
    ($second.user|endswith($g.question)) and
    ([$o.first_ordinal,$o.first_role]+$o.mentions|all(.[]; .!=null and addressed(.;$prompt;$start;$end;$second.user))) and
    ([$a.copy,$a.finish,$a.negator,$a.source_object]|all(.[]; addressed(.;$prompt;$start;$end;$second.user))) and
    ($o.first_role.role==$desired) and ($o.second_role.role==other($desired)) and
    all([$o.second_ordinal,$o.second_role,$o.instruction][]; .!=null and addressed(.;$prompt;$start;$end;$second.user)) and
    ($o.mentions|length)==2 and ($o.mentions|map(.role)|sort)==["home","job"] and
    $o.first_mention_role==($o.mentions|sort_by(.byte_range[0])|first|.role) and
    ($o.first_role.byte_range[1])<=($opening|length) and
    ($o.first_ordinal.byte_range[1])<=($opening|length);
    "independent ordering spans, mention-order controls, and transfer identity for "+$row.id) |
  ([$g[$desired],$g[other($desired)],$g.job] +
    (if $g.fourth_role=="home" then [$g.home] else [] end)) as $sentences |
  require($g.sentences==$sentences and $g.prefix==($sentences[:3]|add) and
    $g.gold==(($sentences|add)+[1]) and ($g.gold|first_eos);
    "gold independently reconstructed through EOS for "+$row.id) |
  {id:$row.id,stratum:$g.stratum,order:$g.order,desired:$desired,mention:$o.first_mention_role,
   wording:$g.wording,ending:$g.ending,fourth_role:$g.fourth_role,
   order_pair:$g.order_pair,question:$g.question,opening:$opening,rest:$rest,
   first_user:$first.user,first_prompt:$first.prompt_ids,first_reply:$first.reply_ids,
   stock_wrong:first_wrong($second.reply_ids;$g.gold),
   addresses:[$s.job_value_start,$s.job_value_end,$s.home_value_start,$s.home_value_end],
   values:[$d.job_value,$d.home_value],stock_terminal:$second.stop,stock_exact:($second.reply_ids==$g.gold)}
] as $checks |
($checks|group_by(.order_pair)) as $pairs |
require(($pairs|length)==144 and all($pairs[];
  length==2 and (map(.desired)|sort)==["home","job"] and
  (map({stratum,wording,ending,fourth_role,first_user,first_prompt,first_reply,values,addresses,question,rest})|unique|length)==1 and
  (map(.opening)|unique|length)==2 and
  (map(.opening|gsub("\\b(home|work)\\b";"ROLE"))|unique|length)==1 and (map(.desired==.mention)|unique|length)==1);
  "pairs share stock history, request suffix and action, and reverse requested order") |
require(($checks|map(.stratum)|group_by(.)|map(length)|sort)==[32,256] and
  ($checks|map([.first_user,.opening,.rest])|unique|length)==$count;
  "transfer and prior wording census") |
{rows:$count,order_pairs:($pairs|length),
 stock_exact:($checks|map(select(.stock_exact))|length),
 stock_first_errors:($checks|group_by([.stratum,.order,.stock_wrong])|
   map({stratum:.[0].stratum,order:.[0].order,first_error:.[0].stock_wrong,rows:length})),
 stock_terminals:($checks|group_by(.stock_terminal)|map({terminal:.[0].stock_terminal,rows:length})),
 strata:($checks|group_by(.stratum)|map({stratum:.[0].stratum,rows:length,
    families:(group_by([.wording,(.desired==.mention)])|map({wording:.[0].wording,
      aligned:(.[0].desired==.[0].mention),rows:length, examples:(map([.desired,.mention,.opening])|unique)})),
    cells:(group_by([.wording,.ending,.desired,.fourth_role])|map({wording:.[0].wording,
      ending:.[0].ending,desired:.[0].desired,fourth_role:.[0].fourth_role,rows:length}))})),
 fact_assignments:($checks|map(.values)|unique)}
