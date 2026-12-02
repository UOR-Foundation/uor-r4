# jq -es --slurpfile ref native56.jsonl -f verify.jq transport.jsonl
def check($x;$message): if $x then . else error($message) end;
def ct(f): map(select(f))|length;
def uint: type=="number" and floor==. and .>=0;
def integer: type=="number" and floor==.;
def ids: [range(0;7) as $a|[false,true][] as $r|[false,true][] as $w|[0,1][]|[$a,$r,$w,.]];
def eq_len: .id[0] as $a | [1,3,4,5,6]|index($a)!=null;
def key: @json;
def refid: [.article,.reversed,.swapped_assignment,.side];
def s25($ix;$id): $ix[$id|key];
def record_key: [.id,.write,.actor]|key;
def places($id): [[true,0],[true,1],[false,$id[3]]];
def point($r;$w;$a;$late):
  if $w then $r.writers[$a]|if $late then .writer else .source_actor_end end
  else $r|if $late then .question_assistant_end else .question_after_actor end end;
def steps($r;$w;$a):
  if $w then $r.writers[$a]|[.source_actor_end_step,.writer_step]
  else [$r.query_actor_end_step,$r.assistant_end_step] end;
def coord($pt;$w): if $w then $pt.k else $pt.q end;
def l1($a;$b): reduce range(0;64) as $i (0; . + (($a[$i]-$b[$i])|abs));
def dot($q;$k): ((reduce range(0;64) as $i (0; .+$q[$i]*$k[$i]))+131072)/262144|floor;
def margin($s;$a): $s[$a]-$s[1-$a];
def source_pos($rev;$a): if $rev then 1-$a else $a end;
def maskref($id;$write;$b):
  $id as [$art,$r,$w,$a] |
  if $write and $b!=$a then [$art,$r,$w,$b] else [$art,($r|not),($w|not),$b] end;
def compatible($c;$d;$b;$a):
  steps($c;$b;$a) as [$e,$l] |
  source_pos($c.reversed;$a) as $ord | source_pos($d.reversed;$ord) as $da |
  steps($d;$b;$da) as [$de,$dl] |
  if $d.article!=$c.article and ($b or $d.side==$da) and $e==$de and ($l-$e)==($dl-$de)
  then {donor:($d|refid),actor:$da,final_match:($c.same_final_subtoken_id==$d.same_final_subtoken_id)}
  else empty end;
def remote_donors($refs):
  [$refs[] as $c | ($c|refid) as $id | places($id)[] as [$b,$a] |
   [$refs[] as $d | compatible($c;$d;$b;$a)]|sort_by([(.final_match|not),.donor])|
   {key:([$id,$b,$a]|key),value:.[0]}]|from_entries;
def expected_donor($o;$u):
  $o.id as [$a,$r,$w,$s]|
  if $o.kind=="noop" then [$o.id,$o.actor]
  elif $o.kind=="same_actor" then [[$a,$r,($w|not),$s],$o.actor]
  elif $o.kind=="other_actor" then
    [(if $o.write then [$a,($r|not),($w|not),$s] else [$a,$r,$w,1-$s] end),1-$o.actor]
  else [$u.donor,$u.actor] end;
def assert_keys($given;$expected;$stage):
  check(($given|sort)==($expected|sort); "missing, unexpected or duplicated " + $stage);
def baseline($row;$r): $row.scores==[$r.writers[].native_source_score] and
  $row.margin==$r.native_gold_margin and $row.rank==$r.writers[$r.side].full_memory_rank and
  $row.mass==$r.writers[$r.side].native_sparse_weight;
def valid_grade($r): (.scores|length==2 and all(.[];integer)) and
  .margin==margin(.scores;$r.side) and (.rank|uint and .>0 and .<$r.prompt_token_count) and
  (.mass|uint and .<=32768);
def valid_case($r):
  .names==[$r.writers[].actor] and .values==[$r.writers[].value] and
  .steps==[steps($r;true;0),steps($r;true;1),steps($r;false;$r.side)] and
  (.ordinary_first_id|uint and .>0 and .<4096) and .baseline_scores==[$r.writers[].native_source_score] and
  .baseline_scores==[$r.writers[]|dot($r.question_assistant_end.q;.writer.k)] and
  margin(.baseline_scores;$r.side)==$r.native_gold_margin and
  $r.same_final_subtoken and $r.native_score_top8_sparsemax_parity and $r.source_key_lag_parity;
def valid_recover($ix):
  . as $o|s25($ix;.id) as $r|.id[3] as $s |
  (maskref(.id;.write;$s)) as $target | (maskref(.id;.write;1-$s)) as $foil |
  point($r;.write;$s;.late) as $p |
  point(s25($ix;$target);.write;$s;.late) as $t |
  point(s25($ix;$foil);.write;1-$s;.late) as $f |
  .target_ref==$target and .other_ref==$foil and (.same_distance|uint) and (.other_distance|uint) and
  .margin==.other_distance-.same_distance and
  (if .view=="native64" then
      .same_distance==l1(coord($p;.write);coord($t;.write)) and
      .other_distance==l1(coord($p;.write);coord($f;.write))
   elif .view=="n64" then .same_distance==l1($p.n;$t.n) and .other_distance==l1($p.n;$f.n)
   else .same_distance>=l1($p.n;$t.n) and .other_distance>=l1($p.n;$f.n) end);
def triangle($ab;$ax;$bx):
  ([$ab,$ax,$bx]|all(.[];uint)) and $ab<=$ax+$bx and $ax<=$bx+$ab and $bx<=$ab+$ax;
def valid_causal($ix;$ux):
  . as $o|s25($ix;.id) as $r|s25($ix;.donor) as $d |
  steps($r;.write;.actor) as [$e,$l]|steps($d;.write;.donor_actor) as [$de,$dl]|
  point($r;.write;.actor;true) as $p | point($d;.write;.donor_actor;true) as $t |
  coord($t;.write) as $z |
  expected_donor(.;$ux[record_key])==[.donor,.donor_actor] and
  [.early,.late,.donor_early,.donor_late]==[$e,$l,$de,$dl] and $l-$e==$dl-$de and
  .identical_suffix==true and .source_token_unchanged==true and
  .same_ordinal==(source_pos($r.reversed;.actor)==source_pos($d.reversed;.donor_actor)) and
  .same_last_token==($r.same_final_subtoken_id==$d.same_final_subtoken_id) and
  .projected_donor_vs_own==l1(coord($p;.write);$z) and .donor_vs_own>=l1($p.n;$t.n) and
  triangle(.donor_vs_own;.normalized_donor_distance;.normalized_own_distance) and
  triangle(.projected_donor_vs_own;.projected_donor_distance;.projected_own_distance) and
  (.normalized_donor_distance!=0 or .projected_donor_distance==0) and
  (.normalized_own_distance!=0 or .projected_own_distance==0) and valid_grade($r) and
  (if .kind=="noop" or (.kind=="same_actor" and .write and source_pos($r.reversed;.actor)==0)
   then [.donor_vs_own,.projected_donor_vs_own,.normalized_own_distance,.projected_own_distance]==[0,0,0,0] else true end) and
  (if .projected_own_distance==0 then baseline(.;$r) else true end) and
  (if .write then .scores[1-.actor]==$r.writers[1-.actor].native_source_score else true end) and
  (if .projected_donor_distance==0 then
      .scores==[range(0;2) as $i |
       (if $o.write then $r.question_assistant_end.q else $z end) as $q |
       (if $o.write and $i==$o.actor then $z else $r.writers[$i].writer.k end) as $k |dot($q;$k)]
   else true end);
def sparse($z):
  ([range(1;9) as $k|select(32768+$k*$z[$k-1]>($z[:$k]|add))|$k]|max) as $k |
  ((($z[:$k]|add)-32768)/$k|floor) as $tau | [$z[]|[.-$tau,0]|max];
# The native int midpoint leaves one unit of contrast error when the residual is odd.
# S25 stores the first 64 coordinates. Any odd residual there pins the full-vector maximum.
def residual_floor($ix;$r;$w;$a):
  ($r|refid) as [$n,$ord,$swap,$s] |
  (if $w then [$n,($ord|not),($swap|not),$s] else [$n,$ord,$swap,1-$s] end) as $id |
  s25($ix;$id) as $other |
  point($r;$w;$a;false).n as $x | point($r;$w;$a;true).n as $y |
  point($other;$w;1-$a;false).n as $z | point($other;$w;1-$a;true).n as $t |
  if any(range(0;64); . as $j|(($x[$j]-$z[$j]-$y[$j]+$t[$j])%2)!=0) then 1 else 0 end;
def valid_contrast($r;$floors):
  . as $o|valid_grade($r) and
  (.selected|length==8 and (unique|length)==8 and all(.[];uint and .<$r.prompt_token_count-1)) and
  (.selected_scores|length==8 and all(.[];integer)) and
  .selected_mass==sparse(.selected_scores) and
  ([range(0;8) as $i | [-.selected_scores[$i],.selected[$i]]] | .==sort) and
  all([0,1][]; . as $i | ($o.selected|index($r.writers[$i].writer_step)) as $idx |
    (if $idx!=null then $o.selected_scores[$idx]==$o.scores[$i] else $o.scores[$i]<=$o.selected_scores[-1] end)
    and (if $i!=$r.side then true elif $idx!=null then $o.rank==$idx+1 and $o.mass==$o.selected_mass[$idx]
         else $o.rank>8 and $o.mass==0 end)) and
  (.max_integer_residual|length==3 and all(.[];uint and .<=1)) and
  (.outside_late_global_range|length==3 and all(.[];uint and .<=1024)) and
  all([0,1,2][];. as $i | if (if $i==2 then $o.query_sign else $o.write_sign end)==0
     then $o.max_integer_residual[$i]==0 and $o.outside_late_global_range[$i]==0
     else $o.max_integer_residual[$i]>=$floors[$i] end) and
  (if .write_sign==0 and .query_sign==0 then baseline(.;$r) else true end);
def both(f): group_by(.id[:3])|ct(length==2 and all(f));
def blocks(f): group_by(.id[0])|ct(length==8 and all(f));
def rates:
  {rows:length,positive:ct(.margin>0),ties:ct(.margin==0),configurations:(length/2),
   reciprocal:both(.margin>0),articles:(length/8),all_eight:blocks(.margin>0)};
def recover_table:
  group_by([.write,.late,.view]) | map(.[0] as $f |
    {boundary:(if $f.write then "source" else "question" end),late:$f.late,view:$f.view}+rates);
def contrast_table:
  group_by([.write_sign,.query_sign]) | map(.[0] as $f|
   {write_sign:$f.write_sign,query_sign:$f.query_sign}+rates+
   {rank_one:ct(.rank==1),support:ct(.mass>0),rank_one_reciprocal:both(.rank==1),
    rank_one_all_eight:blocks(.rank==1),support_all_eight:blocks(.mass>0),
    max_rounding_residual:(map(.max_integer_residual|max)|max),
    coordinates_outside_late_range:(map(.outside_late_global_range|add)|add),
    rows_outside_late_range:ct((.outside_late_global_range|add)>0)});
def causal_counts:
  {rows:length,normalized_distinguishable:ct(.donor_vs_own>0),
   normalized_donor_recovered:ct(.donor_vs_own>0 and .normalized_donor_distance==0),
   projected_distinguishable:ct(.projected_donor_vs_own>0),
   projected_donor_recovered:ct(.projected_donor_vs_own>0 and .projected_donor_distance==0),
   changed_normalized:ct(.normalized_own_distance>0),changed_projected:ct(.projected_own_distance>0),
   changed_scores:ct(.changed_scores),changed_preference:ct(.changed_preference),
   strict_reverse:ct(.strict_reverse),positive:ct(.margin>0),rank_one:ct(.rank==1),supported:ct(.mass>0)};
def causal_table:
  group_by([.write,.kind,.mode])|map(.[0] as $f|
   {boundary:(if $f.write then "source" else "question" end),donor:$f.kind,mode:$f.mode,
    all:causal_counts,matched_absolute:(map(select(.early==.donor_early and .late==.donor_late))|causal_counts),
    first_source:(map(select(.write and source_pos(.id[1];.actor)==0))|causal_counts),
    queried_source:(map(select(.write and .id[3]==.actor))|causal_counts),
    common_ordinal:ct(.same_ordinal),common_cue:ct(.same_last_token)});
def signum: if .>0 then 1 elif .<0 then -1 else 0 end;
. as $events |
group_by(.event)|map({key:.[0].event,value:.})|from_entries as $e |
check(($e|keys)==["case","causal","complete","contrast","missing_unrelated","recover"]; "event types") |
check(($e.complete|length)==1 and $events[-1]==$e.complete[0] and $e.complete[0]==
 {event:"complete",count:56,model:"672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e",
  tokenizer:"a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377",
  s25:"bab471e1f418bdd527956573b61d6991c08b5c3108482e417634e0d437e27af9"}; "input or completion receipt") |
assert_keys([$ref[]|refid];ids;"S25 reference cases") |
assert_keys([$e.case[].id];ids;"ordinary cases") |
INDEX($ref[];refid|key) as $ix |
check(([$ref[]|select(.writers[0].actor_bpe_len==.writers[1].actor_bpe_len)|.article]|unique)==[1,3,4,5,6];
      "wrong matched BPE-length subset") |
check(all($e.case[];valid_case(s25($ix;.id))); "archived case, vectors or source score mismatch") |
assert_keys([$e.recover[]|[.id,.write,.late,.view]];
      [ids[] as $i|[true,false][] as $b|[true,false][] as $l|["native64","n64","n_full"][]|[$i,$b,$l,.]];
      "identity observations") |
check(all($e.recover[];valid_recover($ix)); "reference pairing, L1 distance or 2AFC margin") |
assert_keys([$e.contrast[]|[.id,.write_sign,.query_sign]];[ids[] as $id|[-1,0,1][] as $w|[-1,0,1][]|[$id,$w,.]];"projection conditions") |
([$ref[] as $r|{key:($r|refid|key),value:[residual_floor($ix;$r;true;0),residual_floor($ix;$r;true;1),residual_floor($ix;$r;false;$r.side)]}]|from_entries) as $floor |
check(all($e.contrast[];valid_contrast(s25($ix;.id);$floor[.id|key])); "projection score, rank, sparse mass or integer error") |
remote_donors($ref) as $ux |
assert_keys([$e.missing_unrelated[]|record_key];[$ux|to_entries[]|select(.value==null)|.key];"missing unrelated donors") |
assert_keys([$e.causal[]|[.id,.write,.actor,.kind,.mode]];
      [ids[] as $id|places($id)[] as [$b,$a]|
       (["noop","other_actor","same_actor"] + (if $ux[[$id,$b,$a]|key]!=null then ["unrelated"] else [] end))[] as $g |
       ["both","carry","shift"][]|[$id,$b,$a,$g,.]];
      "causal conditions") |
check(all($e.causal[];valid_causal($ix;$ux));"donor identity, timestep, distance, control or patched score") |
[$e.causal[] | s25($ix;.id) as $r | .+{changed_scores:(.scores!=[$r.writers[].native_source_score]),
  changed_preference:((.margin|signum)!=($r.native_gold_margin|signum)),
  strict_reverse:(.margin*$r.native_gold_margin<0)}] as $causal |
{validated:{events:($events|length),cases:($e.case|length),causal:($causal|length),
    recovery:($e.recover|length),contrast:($e.contrast|length),missing_unrelated:($e.missing_unrelated|length),
    reference_recomputed_64_coordinate_views:($e.recover|ct(.view!="n_full"))},
 strata:[["all_seven","equal_name_lengths"][] as $stratum |
   {subset:$stratum,article_ids:(if $stratum=="all_seven" then [0,1,2,3,4,5,6] else [1,3,4,5,6] end),
    recovery:($e.recover|map(select($stratum=="all_seven" or eq_len))|recover_table),
    contrast:($e.contrast|map(select($stratum=="all_seven" or eq_len))|contrast_table),
    causal:($causal|map(select($stratum=="all_seven" or eq_len))|causal_table)}]}
