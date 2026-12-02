def require($ok; $why): if $ok then . else error($why) end;
def count_kind($rows; $kind): [$rows[] | select(.kind==$kind)] | length;
def keys($rows; $key): [$rows[] | select(.[$key]!=null)] | group_by(.[$key]);
def same($left; $right):
  [$left.family,$left.fact,$left.order,$left.prefix,$left.fact_spans] ==
  [$right.family,$right.fact,$right.order,$right.prefix,$right.fact_spans];
def paired($row; $other):
  $row.second_suffix[0:([ $row.fact_spans[].source_period ]|max)+1] ==
  $other.second_suffix[0:([ $other.fact_spans[].source_period ]|max)+1] and same($row;$other);

def frame_ok:
  . as $r | .second_suffix as $s | .units as $u |
  ($r.turns|length)==2 and $r.turns[0]=="Hello." and $r.first_prompt[0]==0 and
  $s[:4]==[201,55,2728,28] and $s[-6:]==[201,35,560,652,714,28] and
  ($r.fact_spans|map(.role))==["job","home"] and
  (($r.fact_spans[0].source_start<$r.fact_spans[1].source_start)==($r.order==0)) and
  all($r.fact_spans[];
    .source_start>=4 and .source_period<($s|length)-6 and .body[-1]==16 and
    $s[.source_start:.source_period+1]==.body and
    .rival_offset>=4 and .rival_offset!=.source_start and .rival_offset<($s|length)-6 and
    $s[.rival_offset]==.body[0] and $s[.rival_offset+1]!=.body[1]) and
  all($u[]; . as $unit | any($r.fact_spans[]; del(.output_start)==($unit|del(.output_start)))) and
  ($r.expected == (if ($u|length)==0 then [] else [$u[]|.opener[],.body[]]+[1] end)) and
  (($s|length)-10)<=128 and ($r.expected|length)<=48 and ($r.expected[:-1]|index(1))==null and
  ($r.turns[1]|startswith($r.prefix+" ")) and
  (if $r.admission=="take" then
     ($u|length)==$r.horizon and ($r.horizon==3 or $r.horizon==4) and
     [$u[].role]==(if $r.first=="job" then ["job","home","job","home"] else ["home","job","home","job"] end)[:$r.horizon] and
     $r.alternate_offset==$u[2].output_start and
     $r.decision_offset==(if $r.horizon==3 then ($r.expected|length)-1 else $u[3].output_start end) and
     $r.remaining==(if $r.horizon==3 then "yield" else "copy" end)
   elif $r.kind=="single-role" then ($u|length)==1 and $u[0].role==$r.limited_role
   else ($u|length)==0 end);

def split($rows; $families; $name):
  [$rows[]|select(.admission=="take")] as $take |
  ($families*8*2*2*2) as $count |
  require(($rows|length)==($count*2) and ($rows|map(.id)|unique|length)==($rows|length);
    "missing or duplicate split IDs in "+$name) |
  require(all($rows[]; frame_ok); "failed token, role, source, rival or reply oracle in "+$name) |
  require(($rows|map(.family)|unique|length)==$families and ($rows|map(.fact)|unique|length)==8;
    "wrong family or fact count in "+$name) |
  require(($take|length)==$count and count_kind($rows;"ordinary")==($count/2) and
          count_kind($rows;"contrast-positive")==($count/2) and
          all("quoted","negated","fact-only","single-role"; count_kind($rows;.)==($count/4));
    "wrong split strata in "+$name) |
  require(all($rows|group_by(.family)[]; length==128 and
    count_kind(.;"ordinary")==32 and count_kind(.;"contrast-positive")==32 and
    ([.[]|select(.admission=="defer")]|group_by(.kind)|length)==4);
    "kind counts do not cover each family in "+$name) |
  ($take | group_by([.family,.fact,.order]) |
      map(select(length==4 and (map([.first,.remaining])|unique|length)==4 and
                 (map(.qualifier)|unique|length)==1))) as $factorial |
  require(($factorial|length)==($count/4); "incomplete outcome cells in "+$name) |
  require(all($take|group_by([.family,.fact,.first,.remaining])[];
    length==2 and (map(.order)|sort)==[0,1] and .[0].expected==.[1].expected and
    .[0].turns[1]!=.[1].turns[1]); "unmatched fact ordering in "+$name) |
  keys($take;"pair") as $horizon |
  require(($horizon|length)==($count/2) and all($horizon[]; length==2 and
    (sort_by(.horizon) as [$a,$b] | paired($a;$b) and ($a.second_suffix|sort)==($b.second_suffix|sort) and $a.first==$b.first and
      $a.directions==$b.directions and $a.qualifier==$b.qualifier and $a.instruction!=$b.instruction and
      $a.horizon==3 and $b.horizon==4 and $a.units==$b.units[:3] and
      $a.expected[:-1]==$b.expected[:$b.decision_offset]));
      "unmatched horizon control in "+$name) |
  keys($take;"role_pair") as $role |
  require(($role|length)==($count/2) and all($role[]; length==2 and
    (.[0] as $a | .[1] as $b | paired($a;$b) and ($a.second_suffix|sort)==($b.second_suffix|sort) and $a.first!=$b.first and
    $a.directions!=$b.directions and $a.qualifier==$b.qualifier and $a.instruction==$b.instruction and
    $a.remaining==$b.remaining and $a.units[0].source_start==$b.units[1].source_start and
    $a.units[1].source_start==$b.units[0].source_start));
      "unmatched requested-role control in "+$name) |
  keys($rows;"admission_pair") as $admission |
  require(($admission|length)==($count/2) and all($admission[]; length==2 and
    (sort_by(.admission) as [$a,$b] | paired($a;$b) and ($a.second_suffix|sort)==($b.second_suffix|sort) and $a.admission=="defer" and $b.admission=="take" and
      ($a.kind=="quoted" or $a.kind=="negated") and $b.kind=="contrast-positive" and
      $a.command==$b.command and $a.qualifier!=$b.qualifier and
      $a.turns[1]==($a.prefix+" "+$a.qualifier+" "+$a.command) and
      $b.turns[1]==($b.prefix+" "+$b.qualifier+" "+$b.command)));
      "unmatched admission control in "+$name) |
  {rows:($rows|length),positives:$count,families:($rows|map(.family)|unique),
   strata:($rows|group_by(.kind)|map({kind:.[0].kind,rows:length})),
   all_pairs_have_equal_token_multisets:true,horizon_pairs:($horizon|length),role_pairs:($role|length),admission_pairs:($admission|length),
   same_id_rivals:($rows|length),max_expected_ids:($rows|map(.expected|length)|max),
   max_current_user_ids:($rows|map((.second_suffix|length)-10)|max),
   by_outcome:($take|group_by([.order,.first,.remaining])|map({order:.[0].order,first:.[0].first,remaining:.[0].remaining,rows:length}))};

if $phase=="train" then split($train[0];8;"train")
elif $phase=="held" then split($held[0];4;"held")
else
($train[0]+$held[0]) as $new |
($new+$regress[0]+$stops[0]) as $all |
require(($all|map(.id)|unique|length)==($all|length) and ($new|map(.turns[1])|unique|length)==($new|length);
  "a script ID or new current-user turn repeats across splits") |
require(($regress[0]|length)==16 and ($stops[0]|length)==16; "historical cohort size changed") |
require(($train[0]+$held[0]|map(.family)|unique|length)==12; "wording families overlap") |
require(($train[0]+$held[0]|map(.fact_spans[].value)|unique|length)==32; "fact values overlap") |
require(($train[0]+$held[0]|map(.fact_spans[].body[0])|unique|length)==16; "shared rival heads overlap") |
{train:split($train[0];8;"train"),held:split($held[0];4;"held"),retention:16,earlier_stops:16,
 enrollment:($all|length),shared_greeting:"Hello.",shared_declaration_frames:2,
 role_clause_before_horizon_clause:true,admission_qualifiers_before_both_clauses:true}
end
