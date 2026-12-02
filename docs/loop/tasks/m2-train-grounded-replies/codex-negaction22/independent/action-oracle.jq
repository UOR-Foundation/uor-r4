def ws: .==32 or .==9 or .==10 or .==12 or .==13;
def adjacent($bytes;$end;$start):
  $end<$start and all($bytes[$end:$start][];ws);
def addresses($chunks;$start):
  [foreach range(0;($chunks|length)) as $i (
    {end:0};
    .end as $base|{start:$base,end:($base+($chunks[$i]|length)),offset:($start+$i)}
  )];
def span($bytes;$addresses;$locator;$tape;$left;$right):
  [$addresses[]|select(.start<$right and .end>$left)] as $overlap |
  if ($overlap|length)==0 or any($overlap[];. as $a |
    any($bytes[([$left,$a.start]|max):([$right,$a.end]|min)][];ws|not) and
    ($locator.token_offsets|index($a.offset))==null)
  then null
  else $overlap[0] as $first|$overlap[-1] as $last|
    {byte_start:$left,byte_end:$right,token_start:$first.offset,token_end:($last.offset+1),
     byte_first_in_token:($left-$first.start),byte_end_in_last_token:($right-$last.start),
     token_ids:$tape[$first.offset:($last.offset+1)]}
  end;
def vocabulary($bytes;$locator):
  [$bytes[$locator.byte_start:$locator.byte_end]|implode|
    match("[A-Za-z0-9'\u0080-\u00ff]+";"g") |
    {key:(.string|ascii_downcase),start:(.offset+$locator.byte_start),end:(.offset+.length+$locator.byte_start)}];
def in_set($value;$set): $set|index($value)!=null;
def repeat_object($bytes;$words;$idx):
  reduce ($words[($idx+1):($idx+8)][]) as $word
    ({end:$words[$idx].end,active:true,found:null};
      if (.active|not) or (.found!=null) then .
      elif (adjacent($bytes;.end;$word.start)|not) then .active=false
      elif $word.key=="home" then .found=$word
      elif in_set($word.key;["a","an","the","my","your","another","second","sentence","about","of","naming"])
        then .end=$word.end
      else .active=false end)|.found;
def actions($bytes;$addresses;$words;$locator;$tape):
  [range(0;($words|length)) as $i|$words[$i] as $anchor|
   (if in_set($anchor.key;["stop","end","finish"]) then
      select($i==0 or (in_set($words[$i-1].key;["a","an","the","this","that","my","your"]) and
                       adjacent($bytes;$words[$i-1].end;$anchor.start)|not)) |
      {kind:"stop", object:null}
    elif in_set($anchor.key;["repeat","echo","add","copy"]) then
      repeat_object($bytes;$words;$i) | select(.!=null) |
      span($bytes;$addresses;$locator;$tape;.start;.end) | select(.!=null) |
      {kind:"repeat_home",object:.}
    else empty end) |
   .anchor=span($bytes;$addresses;$locator;$tape;$anchor.start;$anchor.end) |
   .span=span($bytes;$addresses;$locator;$tape;$anchor.start;(.object.byte_end//$anchor.end)) |
   select(.anchor!=null and .span!=null)];
def negators($bytes;$addresses;$words;$locator;$tape):
  ([100,111,110,226,128,153,116]|implode) as $curly |
  [$words[]|select(in_set(.key;["not","never","no","don't",$curly]))|
   span($bytes;$addresses;$locator;$tape;.start;.end)|select(.!=null)];
def expected_interpretation($arm;$old;$locator;$tape;$chunks;$start):
  {mode:$arm,baseline_state:$old,action:null,negator:null,action_matches:[],negator_matches:[],
   binding:"no_clause",polarity:null,proposed_state:$old,disposition:"baseline_fallback"} |
  if $locator.byte_start==null then .
  else
    ($chunks|add) as $bytes|addresses($chunks;$start) as $addresses |
    vocabulary($bytes;$locator) as $words |
    .action_matches=actions($bytes;$addresses;$words;$locator;$tape) |
    .negator_matches=negators($bytes;$addresses;$words;$locator;$tape) |
    if (.action_matches|length)!=1 then
      .binding=(if (.action_matches|length)==0 then "no_action" else "ambiguous_action" end)
    else
      .action=.action_matches[0] |
      .negator=(if (.negator_matches|length)==1 then .negator_matches[0] else null end) |
      .binding=(if (.negator_matches|length)==0 then "no_negator"
                elif (.negator_matches|length)>1 then "ambiguous_negator"
                elif adjacent($bytes;.negator.byte_end;.action.anchor.byte_start) then "directed"
                else "out_of_scope" end) |
      .polarity=(if ($arm=="bound-negator" and .binding=="directed") or
                    ($arm=="global-negator" and .negator!=null) then "negated" else "affirmative" end) |
      .proposed_state=(if (.action.kind=="stop")!=(.polarity=="negated") then "stop" else "home" end) |
      .disposition=(if .polarity=="affirmative" then "unsigned_action"
                    elif $arm=="bound-negator" then "directed_flip" else "clause_wide_flip" end)
    end
  end;
