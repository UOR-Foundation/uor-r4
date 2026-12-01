# Detached reducer for one arm and split. No native scores are computed here.
def expect($predicate;$why): if $predicate then . else error($why) end;
def count_if(f): map(select(f))|length;
def integer: type=="number" and floor==.;
def index_unique: . as $all | INDEX(.case_id) | expect(length==($all|length);"duplicate case ID");
def valid_field:
  . as $a | ($a|length)>=2 and $a[-1]==null and
  (reduce $a[:-1][] as $v ({ok:true,idx:0,seen:{}};
    ($v[1]|tostring) as $id | (.seen[$id]//0) as $ordinal |
    .ok = (.ok and ($v|type)=="array" and ($v|length)==3 and
           all($v[];integer and .>=0) and $v[1]>=2 and $v[1]<4096 and $v[0]<2048 and
           $v[0]==$a[0][0]+.idx and $v[2]==$ordinal) |
    .idx+=1 | .seen[$id]=($ordinal+1)) | .ok);
def common_length($a;$b):
  ([($a|length),($b|length)]|min) as $n |
  (first(range(0;$n) | . as $i | select($a[$i]!=$b[$i])) // $n);
def observation($r;$t;$other;$expected;$matefield):
  $r.candidates as $c |
  expect(($c|map(.address))==$expected and ($expected|valid_field);"candidate address field mismatch") |
  expect(($c|all(.[];.score|integer)) and ($c|length)>1;"scores or field size") |
  ($c|map(.score)|max) as $max |
  [$c|to_entries[]|select(.value.score==$max)|.key] as $top |
  $top[0] as $i |
  (if ($top|length)!=1 or $max<=0 then "prior"
   elif $c[$i].address==null then "no_source" else "source" end) as $action |
  expect($action==$r.decision and $r.top_ties==($top|length) and $r.best_index==$i and $r.best_score==$max and $r.best_address==$c[$i].address; "cold decision disagrees with physical candidate scores") |
  ($expected|index([$t.address])) as $gold |
  expect($gold!=null;"annotated action absent") |
  $c[$gold].score as $gs |
  ([$c|to_entries[]|select(.key!=$gold)|.value.score]|max) as $rival |
  (if $other==null then null else ($expected|index([$other.address])) end) as $mate |
  expect($other==null or ($mate!=null and $mate!=$gold);"partner label unavailable or identical") |
  (if $matefield==null then null else common_length($expected[:-1];$matefield[:-1]) end) as $shared |
  ([$c|to_entries[]|select(.key!=$gold and .key!=$mate and .value.address!=null)|.value.score]|max) as $third |
  {
    case_id:$r.case_id, group_id:$r.group_id, article:$t.article, partner_id:$t.partner_id,
    supported:($t.address!=null), action:$action,
    emitted_address:(if $action=="source" then $c[$i].address else null end),
    correct:($action!="prior" and $c[$i].address==$t.address),
    same_id_wrong_address:($action=="source" and $t.address!=null and $c[$i].address!=$t.address and $c[$i].address[1]==$t.address[1]),
    tie:(($top|length)>1), nonpositive:($max<=0),
    selected_differing_tail:(if $shared==null then null else ($action=="source" and $i>=$shared) end),
    gold_margin_over_strongest_other_site:(if $third==null then null else $gs-$third end),
    gold_score:$gs, highest_wrong_score:$rival, gold_rank:(1 + ($c|count_if(.score>$gs))),
    gold_margin_full_field:($gs-$rival), gold_margin_over_partner:(if $mate!=null then $gs-$c[$mate].score else null end)
  };
def summary:
  {rows:length, supported:count_if(.supported), source_starts:count_if(.supported and .correct),
   true_no_source:count_if(.supported==false), strict_no_source:count_if(.supported==false and .correct),
   source_on_unsupported:count_if(.supported==false and .action=="source"),
   same_id_wrong_address:count_if(.same_id_wrong_address), prior:count_if(.action=="prior"),
   chose_differing_tail:count_if(.selected_differing_tail==true), tied_max:count_if(.tie), nonpositive_max:count_if(.nonpositive)};
($raw|index_unique) as $captures | ($truth|index_unique) as $labels | ($fields|index_unique) as $decks |
expect(($captures|length)>0 and ($captures|keys)==($labels|keys) and ($labels|keys)==($decks|keys);"population mismatch") |
[$raw[] as $r | $labels[$r.case_id] as $t | $decks[$r.case_id] as $f |
 expect($r.arm==$arm and $r.split==$split and $r.prefix_sha256==$f.prefix_sha256 and $r.group_id==$t.group_id;"row identity mismatch") |
 (if $t.partner_id==null then null else $labels[$t.partner_id] end) as $other |
 expect($split=="controls" or ($other!=null and $other.partner_id==$r.case_id and $other.group_id==$r.group_id and $other.article==$t.article);"nonreciprocal pair") |
 observation($r;$t;$other;$f.addresses;(if $other==null then null else $decks[$other.case_id].addresses end))] as $rows |
($rows|if $split=="controls" then [] else group_by(.group_id) |
 expect(all(.[];length==2 and any(.[];.supported));"group shape") |
 map({both_supported:all(.[];.supported), correct:all(.[];.correct),
      beat_partner:all(.[];.gold_margin_over_partner>0)}) end) as $pairs |
{arm:$arm,split:$split, counts:($rows|summary),
 by_article:($rows|group_by(.article)|map({article:.[0].article,counts:summary})),
 paired:{two_source:($pairs|count_if(.both_supported)),two_source_correct:($pairs|count_if(.both_supported and .correct)),
 mixed:($pairs|count_if(.both_supported==false)),mixed_correct:($pairs|count_if(.both_supported==false and .correct)),
 two_source_beat_partner:($pairs|count_if(.both_supported and .beat_partner)),mixed_beat_partner:($pairs|count_if(.both_supported==false and .beat_partner))},rows:$rows}
