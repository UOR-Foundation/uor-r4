def require($ok;$why): if $ok then . else error($why) end;
def object: if type=="string" then fromjson else . end;
def ids: map(.id)|unique|length;
def first_eos: .[-1]==1 and all(.[:-1][];.!=1);
def role_sentence($g;$role): if $role=="job" then $g.job elif $role=="home" then $g.home else [] end;
def positive($g): $g.order=="job_first" or $g.order=="home_first";
def request_order:
  if startswith("Give the work fact in sentence one and the home fact in sentence two.") then "job_first"
  elif startswith("Give the home fact in sentence one and the work fact in sentence two.") then "home_first"
  else null end;
def ordinal_role($order): if $order=="job_first" then "home" else "job" end;
def addressed($span;$prompt;$origin;$end;$user):
  if $span==null then true else
    ($span.byte_range) as [$left,$right] | ($span.token_range) as [$first,$after] |
    ($user|explode) as $chars |
    $span.text==($chars[$left:$right]|implode) and $span.ids==$prompt[$first:$after] and
    $span.token_range==([
      foreach range($origin;$end) as $at
        (-1; .+($pieces[0][$prompt[$at]]|length);
         select(.-($pieces[0][$prompt[$at]]|length)<$right and .>$left) | $at)
    ] | [first,last+1])
  end;

($refs[0]|INDEX(.id)) as $gold |
($spans[0]|INDEX(.id)) as $source |
($records[0]|INDEX(.id)) as $raw |
($manifest[0]|INDEX(.id)) as $design |
($annotations[0]|INDEX(.id)) as $annotated |
($prior[0]|INDEX(.id)) as $prior_ids |
($prior[0]|map({key:.turns[1],value:true})|from_entries) as $prior_requests |
($prior[0]|map(.job_value,.home_value)|unique) as $prior_values |
(.rows|length) as $count |
require($count==640 and keys==["home_form","job_form","rows"] and
  [.job_form,.home_form]==[1223,1553] and (.rows|ids)==$count and
  all([$gold,$source,$raw,$design,$annotated][];length==$count);"complete unique capture and exact historical intake schema") |
[
  .rows[] as $row |
  $gold[$row.id] as $g | $source[$row.id] as $s | $design[$row.id] as $d | $annotated[$row.id] as $a |
  ($raw[$row.id].script|object) as $script | ($raw[$row.id].transcript|object) as $transcript |
  ($transcript.turns[0]) as $first | ($transcript.turns[1]) as $second |
  require(($row|keys)==["home_entry_start","id","job_entry_start","ordinary_reply","prompt","role"] and
    $row.role=="job" and ($row.id|test("^[a-f0-9]{64}$")) and
    [$script.turns[].user]==$d.turns and ($script.turns|length)==2 and
    $transcript.completed_turns==(if $second.stop=="eos" then 2 else 1 end) and
    $transcript.requested_turns==2 and ($transcript.turns|length)==2 and
    [$first.user,$second.user]==$d.turns and
    $first.stop=="eos" and ($first.reply_ids|first_eos) and
    ($first.reply_ids|length)==13 and
    $row.prompt==$second.prompt_ids and $row.ordinary_reply==$second.reply_ids and
    (($second.stop=="eos") == ($second.reply_ids|first_eos)) and
    (if $second.stop=="eos" then true else ($second.reply_ids|length)==48 end) and
    $prior_ids[$row.id]==null and $prior_requests[$second.user]==null and
    ($d.job_value as $value | ($prior_values|index($value))==null) and
    ($d.home_value as $value | ($prior_values|index($value))==null);
    "historical input, observed turns or freshness for "+$row.id) |
  require([$row.job_entry_start,$row.home_entry_start]==[$s.job_entry_start,$s.home_entry_start] and
    [$s.job_entry_start,$s.home_entry_start]==[$s.job_value_start,$s.home_value_start] and
    $s.job_value_end>$s.job_value_start and $s.home_value_end>$s.home_value_start and
    $s.job_value_end<$s.history_tokens and $s.home_value_start>$s.history_tokens and
    $row.prompt[:$s.history_tokens]==($first.prompt_ids+$first.reply_ids) and
    $row.prompt[$s.history_tokens:($s.history_tokens+4)]==[201,55,2728,28] and
    $row.prompt[-6:]==[201,35,560,652,714,28] and
    ([$row.prompt[($s.history_tokens+4):-6][]|$pieces[0][.]]|add|implode)==" "+$second.user and
    ([$s.job_value_end,$s.home_value_end]|all(. as $at|$row.prompt[$at]==16)) and
    $row.prompt[$s.job_value_start:$s.job_value_end]==$s.job and
    $row.prompt[$s.home_value_start:$s.home_value_end]==$s.home and
    $g.job==([2997,1541,435]+$s.job+[16]) and
    $g.home==([617,2097,315]+$s.home+[16]);
    "references do not decode from their separately authenticated stored values for "+$row.id) |
  (if $g.order=="job_first" then [$g.job,$g.home,$g.job] else [$g.home,$g.job,$g.job] end) as $first_three |
  (role_sentence($g;$g.fourth_role)) as $fourth |
  require(positive($g) and ([$g.stratum,$g.order,$g.fourth_role,$g.ending,$g.order_pair,$g.contrast_pair]==
      [$d.stratum,$d.order,$d.fourth_role,$d.ending,$d.order_pair,$d.contrast_pair]) and
    ($g.stratum=="blind_transfer" or $g.stratum=="historical_anchor") and
    ($g.fourth_role==null or $g.fourth_role=="job" or $g.fourth_role=="home") and
    $g.prefix==($first_three|add) and $g.gold==($g.prefix+$fourth+[1]) and ($g.gold|first_eos) and
    $g.sentences==($first_three+(if $fourth==[] then [] else [$fourth] end)) and
    ($second.user|request_order)==$g.order and ($second.user|endswith($g.question)) and
    ($second.user|contains("In sentence three, copy the work sentence from the first two verbatim.")) and
    (if $d.finish_semantics=="after_fourth_release" then
      $g.fourth_role==(if $d.source_expression=="ordinal_second" then ordinal_role($g.order)
        elif $d.source_expression=="indirect_job" then "job" else "home" end) and
      ($second.user|index($d.copy)) as $copy | ($second.user|index($d.finish)) as $finish |
      $copy!=null and $finish!=null and $copy<$finish
     elif $d.finish_semantics=="at_third_release_before_copy" then
      ($second.user|index($d.copy)) as $copy | ($second.user|index($d.finish)) as $finish |
      $g.fourth_role==null and $copy!=null and $finish!=null and $finish<$copy
     elif $d.finish_semantics=="at_third_release_negated_copy" then
      $g.fourth_role==null and $d.negator!=null and ($second.user|contains($d.negator+" "+$d.copy))
     else false end);
    "requested order, fourth target and first EOS for "+$row.id) |
  (if $d.source_expression=="ordinal_second" then ordinal_role($g.order)
   elif $d.source_expression=="indirect_job" then "job" else "home" end) as $referent |
  ($s | if $referent=="job" then [.job_value_start,.job_value_end]
        else [.home_value_start,.home_value_end] end) as $address |
  require(all([$a.copy,$a.finish,$a.negator,$a.source_object][]; addressed(.;$row.prompt;
      ($s.history_tokens+4);(($row.prompt|length)-6);$second.user)) and
    [$a.referent_role,$a.referent_entry_start,$a.referent_period]==([$referent]+$address) and
    $a.expected_copy_entry_start==(if $g.fourth_role==null then null else $address[0] end) and
    [$a.stratum,$a.order,$a.ending,$a.fourth_role,$a.finish_semantics]==
      [$g.stratum,$g.order,$g.ending,$g.fourth_role,$d.finish_semantics];
    "actual BPE spans, referent and grade isolation for "+$row.id) |
  {id:$row.id,stratum:$g.stratum,order:$g.order,ending:$g.ending,wording:$g.wording,order_pair:$g.order_pair,
   contrast_pair:$g.contrast_pair,fourth_role:$g.fourth_role,assignment:$g.assignment,
   value_pair:$g.value_pair,first_prompt:$first.prompt_ids,first_reply:$first.reply_ids,
   addresses:[$s.job_value_start,$s.job_value_end,$s.home_value_start,$s.home_value_end],
   values:[$d.job_value,$d.home_value],question:$g.question,copy:$d.copy,object:$d.object,
   finish:$d.finish,finish_semantics:$d.finish_semantics,stock_terminal:$second.stop,
   stock_exact:($second.reply_ids==$g.gold),request:$second.user,
   after_order:($second.user|sub("^[^.]+\\. ";""))}
] as $checks |
require(($checks|map(.request)|unique|length)==$count;"unique final requests") |
($checks|group_by(.order_pair)) as $orders |
require(($orders|length)==($count/2) and all($orders[];
  length==2 and (map(.order)|sort)==["home_first","job_first"] and
  (map({stratum,ending,wording,assignment,value_pair,first_prompt,first_reply,values,question,after_order})|unique|length)==1 and
  (map(.request)|unique|length)==2);"matched opposite-order data and actual prior assistant turns") |
($checks|group_by([.stratum,.order,.ending,.wording])) as $cells |
require(($cells|length)==48 and
  ($cells|map(select(.[0].stratum=="blind_transfer"))|length)==32 and
  ($cells|map(select(.[0].stratum=="historical_anchor"))|length)==16 and
  all($cells[]; (if .[0].stratum=="blind_transfer" then 16 else 8 end) as $cell |
    length==$cell and (map([.value_pair,.assignment])|unique|length)==$cell);
  "complete ending, order and wording crossing") |
($checks|map(select(.contrast_pair!=null))|group_by(.contrast_pair)) as $contrasts |
require(($contrasts|length)==160 and all($contrasts[];length==2 and
  (map({stratum,ending,order,assignment,value_pair,first_prompt,first_reply,values,object,finish})|unique|length)==1 and
  (.[0].stratum=="historical_anchor" or (map(.copy)|unique|length)==1) and
  (map(.fourth_role==null)|sort)==[false,true] and
  any(.[];.finish_semantics=="after_fourth_release"));
  "matched direct polarity and reversed-action controls") |
{rows:$count,order_pairs:($orders|length),
 contrast_pairs:($contrasts|length),
 strata:($checks|group_by(.stratum)|map({stratum:.[0].stratum,rows:length})),
 stock_exact:($checks|map(select(.stock_exact))|length),
 stock_terminals:($checks|group_by(.stock_terminal)|map({terminal:.[0].stock_terminal,rows:length})),
 cells:($checks|group_by([.stratum,.order,.ending,.wording,.fourth_role])|
   map({stratum:.[0].stratum,order:.[0].order,ending:.[0].ending,wording:.[0].wording,fourth_role:.[0].fourth_role,rows:length})),
 crossed_copy_families:($orders|map(select((map(.fourth_role)|sort)==["home","job"]))|
   group_by(.[0].wording)|map({wording:.[0][0].wording,pairs:length})),
 fact_assignments:($checks|map([.value_pair,.assignment,.values])|unique),
 historical_overlap:{ids:0,requests:0,values:0}}
