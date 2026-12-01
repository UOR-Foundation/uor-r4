def check($ok;$why): if $ok then . else error($why) end;
def first_diff($a;$b): [range(([($a|length),($b|length)]|max))|select($a[.]!=$b[.])][0];
def feature_state: {h_coarse,h_fine,carry_i32le_sha256,shift_hist_i32le_sha256};
def cell($perm;$id): ($perm[$id]/64|floor);
def counts:
   {positions:length, conditional_wins:([.[]|select(.target==.score.winner)]|length),
    strict_coarse:([.[]|select(.score.coarse_gap>0)]|length),
    strict_fine:([.[]|select(.score.fine_gap>0)]|length),
    strict_both:([.[]|select(.score.coarse_gap>0 and .score.fine_gap>0)]|length),
    ties:{coarse:([.[]|select(.score.coarse_gap==0)]|length),
          fine:([.[]|select(.score.fine_gap==0)]|length)},
    losses:([.[]|select(.failure!=null)]|group_by(.failure)|map({key:.[0].failure,value:length})|from_entries)};
def checked_score($perm;$s):
  check(($s.winner>=1 and $s.winner<=4095 and $s.target>=1 and $s.target<=4095) and
    (if $s.target==$s.winner then $s.rank==1 and $s.coarse_gap>=0 and $s.fine_gap>=0
     elif cell($perm;$s.target)==cell($perm;$s.winner) then $s.rank>1 and $s.fine_gap<=0
     else $s.rank>1 and $s.coarse_gap<=0 end);
     "head margins or admissibility disagree with physical election");
def classify($perm;$s):
  if $s.target==$s.winner then null
  elif cell($perm;$s.target)!=cell($perm;$s.winner) then
    if $s.coarse_gap==0 then "coarse_tie" else "coarse_outranked" end
  elif $s.fine_gap==0 then "fine_tie"
  else "fine_outranked" end;
def witness($pair):
  check(($pair|length)==2 and $pair[0].sweep==0 and $pair[1].sweep==256 and
    all($pair[];(.position_ranks|length)==108); "invalid fit sweep endpoints") |
  [$pair[] | . as $phase | reduce .position_ranks[] as $r ({};
    ($r.id|tostring) as $id |
    check(.[$id]==null or .[$id]==$r;"duplicated supervised request changed sweep score") |
    .[$id]=$r)];
def arm($name;$teacher;$f;$ordinary;$sweep;$feature_sha):
  check($teacher.prefixes==252 and ($teacher.teacher|length)==252 and
     ($f|length)==252 and ($ordinary|length)==88 and
     $teacher.all_gpu_feature_words_state_and_winners_match and
     $teacher.feature_tape_sha256==$feature_sha and
     ([$ordinary[].id]==[range(88)]) and
     ([$f[].id]==[range(252)]) and ([$teacher.teacher[].request]==[range(252)]);
     "incomplete or misordered sealed model arm") |
  {name:$name,checkpoint_sha256:$teacher.checkpoint_sha256,teacher:$teacher.teacher,
   features:$f,ordinary:$ordinary,sweep:$sweep};
def rivals($p;$inv;$score;$rank):
  if $rank==null then null
  else
    check($rank.target_token==$score.target and
      $rank.coarse.target_row==cell($p;$score.target) and $rank.fine.target_row==$p[$score.target] and
      $score.coarse_gap==($rank.coarse.target_score-$rank.coarse.rival_score) and
      $score.fine_gap==($rank.fine.target_score-$rank.fine.rival_score);
      "sweep rank and physical head report disagree") |
    {coarse:($rank.coarse+{rival_cell:$rank.coarse.rival_row}),
     fine:($rank.fine+{rival_original_id:$inv[$rank.fine.rival_row]})}
  end;
def boundary($arm;$p;$inv;$join):
  $arm.teacher[$join.request] as $s |
  check($s.target==$join.target and $s.assignment=="aligned" and
    $s.winner==$arm.features[$join.request].winner; "teacher/feature/original target mismatch") |
  checked_score($p;$s) |
  {offset:$join.offset,request:$join.request,target:$s.target,
   score:{winner:$s.winner,full_id_rank:$s.rank,coarse_gap:$s.coarse_gap,fine_gap:$s.fine_gap},
   failure:classify($p;$s),
   sweep:rivals($p;$inv;$s;$arm.sweep[($join.request|tostring)])};

def ordinary_at($arm;$row;$offset;$step):
  $arm.ordinary[$row.id] as $o |
  check($o.prefix_u16le_sha256==$row.prefix_u16le_sha256;
     "ordinary prefix differs from authenticated row") |
  ($offset!=null and ($o.emitted|length)>$offset and $o.emitted[:$offset]==$row.target[:$offset]) as $reached |
  (if $reached then
     check($step.score.winner==$o.emitted[$offset] and
        $arm.features[$step.request].carry_i32le_sha256==$o.state_boundaries[$offset].carry_i32le_sha256 and
        $arm.features[$step.request].shift_hist_i32le_sha256==$o.state_boundaries[$offset].shift_hist_i32le_sha256;
        "physical state disagrees at a boundary reached by ordinary generation")
   else . end) |
  {reached_teacher_prefix:$reached,
   free_id_at_offset:(if $offset==null then null else $o.emitted[$offset] end),
   exact_through_eos:($o.emitted==$row.target), first_wrong_offset:first_diff($o.emitted;$row.target)};

def collision($rows;$p;$mode):
  [$rows[] as $r |
   (if $mode=="joint" then [$r.h_coarse,$r.h_fine]
    elif $mode=="coarse" then $r.h_coarse
    else [cell($p;$r.target),$r.h_fine] end) as $key |
   {key:$key,id:$r.id,target:$r.target,
    competing_label:(if $mode=="coarse" then cell($p;$r.target) else $r.target end)}]
  | group_by(.key)
  | [.[]|select(length>1) | . as $group |
     range(length) as $i | range($i) as $j |
     select($group[$i].competing_label!=$group[$j].competing_label) |
     [$group[$j],$group[$i]] | map({id,target})]
  | {pairs:length,request_targets:.};

def opposite_preference($p;$step;$opposite):
  (cell($p;$step.target)==cell($p;$opposite)) as $same_cell |
  (if $same_cell then $step.score.fine_gap else $step.score.coarse_gap end) as $gap |
  (if $same_cell then $step.score.winner==$opposite
   else cell($p;$step.score.winner)==cell($p;$opposite) end) as $opposite_is_best |
  {decisive_head:(if $same_cell then "fine" else "coarse" end),
   target_minus_opposite_gap:(if $opposite_is_best then $gap else null end),
   preference:(if $gap>0 then "strict_target"
               elif $opposite_is_best and $gap==0 then "tie"
               elif $opposite_is_best then "strict_opposite"
               else "unresolved" end)};

$truth[0] as $truth |
$permutation[0].vocab_perm as $perm |
check($truth.schema=="uor-r4.4408-crossed-facts-truth/1" and ($truth.rows|length)==88 and
     ($perm|sort)==[range(4096)] and ($joins|length)==252 and
     ([$joins[].request]==[range(252)]) and ($train|length)==108 and $train_requests==$eval_requests[:108] and
     ([$train[].id]==[range(108)]) and $truth.projection_sha256==$projection_sha;
     "wrong panel schema, keys, projection hash, or vocabulary") |
(reduce range(4096) as $id ([];.[$perm[$id]]=$id)) as $inverse |
witness($crossed_s) as $cw | witness($single_s) as $sw |
check(($cw[0]|length)==108 and ($cw[1]|length)==108 and
      ($sw[0]|length)==54 and ($sw[1]|length)==54 and
      all($sw[0][]; .id as $i | .==$cw[0][($i|tostring)]);
      "supervision coverage or frozen common-rival mismatch") |
[arm("frozen";$frozen_t[0];$frozen_f;$frozen_o;$cw[0];$frozen_sha),
 arm("single";$single_t[0];$single_f;$single_o;$sw[1];$single_sha),
 arm("crossed";$crossed_t[0];$crossed_f;$crossed_o;$cw[1];$crossed_sha)] as $arms |
[$joins[]|select(.id<24)] as $train_joins |
check(($train_joins|length)==108 and all($train_joins[];
   .request as $i | ($train[$i]|feature_state)==($frozen_f[$i]|feature_state) and
      $train[$i].winner==$frozen_f[$i].winner);
    "training capture and frozen evaluation boundary disagree") |
[$train_joins[] as $j |
  $train[$j.request]+{target:$j.target}] as $for_collisions |
[$truth.rows[]|select(.cohort=="train_wording") | . as $row |
   [$train_joins[]|select(.id==$row.id)] as $sites |
   check(($sites|map(.target))==$row.target; "train truth and complete supervised positions differ") |
   {id:$row.id,passage:$row.passage,slot:$row.slot,family:$row.family,facts:$row.facts,
    arms:[$arms[] as $arm |
      [$sites[]|boundary($arm;$perm;$inverse;.)] as $tape |
      first_diff($arm.ordinary[$row.id].emitted;$row.target) as $error |
      $tape[$error // 0] as $site |
      ordinary_at($arm;$row;$error;$site) as $ordinary |
      check($error==null or ($error<($tape|length) and $ordinary.reached_teacher_prefix);
        "first free failure does not join its own real target history") |
      {arm:$arm.name,positions:$tape,counts:($tape|counts), ordinary:$ordinary,
       first_error:(if $error==null then null else
           {offset:$error,observed:$ordinary.free_id_at_offset,at_fitted_checkpoint:$site,
            at_frozen_checkpoint:boundary($arms[0];$perm;$inverse;$sites[$error])} end)}]}] as $train_rows |
check(($train_rows|length)==24;"expected 24 complete train histories") |
([$train_rows[]|select(.facts=="original")|. as $a |
  $train_rows[]|select(.facts=="swapped" and .slot==$a.slot and .family==$a.family) |
  {original:$a.id,swapped:.id,
   arms:[$arms[].name as $name |
      {arm:$name,both_exact:(any($a.arms[];.arm==$name and .ordinary.exact_through_eos)
            and any(.arms[];.arm==$name and .ordinary.exact_through_eos))}]}]) as $paired |
check(($paired|length)==12;"expected 12 train fact reversal pairs") |
(any($paired[].arms[];.arm=="crossed" and .both_exact)) as $crossed_fits |
(if $crossed_fits then
   [$truth.rows[]|select(.cohort=="held_known" or .cohort=="held_fresh") | . as $row |
     first_diff($row.target;$row.opposite_target) as $offset |
     check($offset!=null and $row.target[$offset]!=1 and $row.opposite_target[$offset]!=1;
       "held comparison has no distinguishing content ID") |
     ([$joins[]|select(.id==$row.id and .offset==$offset)]|check(length==1;"missing held score")|.[0]) as $j |
     {id:$row.id,cohort:$row.cohort,slot:$row.slot,family:$row.family,facts:$row.facts,
      offset:$offset,target:$row.target[$offset],opposite_target:$row.opposite_target[$offset],
      arms:[$arms[] as $arm | boundary($arm;$perm;$inverse;$j) as $step |
       ordinary_at($arm;$row;$offset;$step) as $ordinary |
       {arm:$arm.name,conditional:$step.score,
        conditional_head_preference:opposite_preference($perm;$step;$row.opposite_target[$offset]),
        conditional_choice:(if $step.score.winner==$step.target then "target"
           elif $step.score.winner==$row.opposite_target[$offset] then "opposite" else "other" end),
        ordinary:$ordinary, free_reply_changed_from_frozen:($arm.ordinary[$row.id].emitted!=$arms[0].ordinary[$row.id].emitted)}]}]
 else null end) as $held |
{schema:"uor-r4.4408-train-fit-readback/1",scope:"exploratory existing measurements only",
 run_seal_sha256:$run_seal,eval_seal_sha256:$eval_seal,train_seal_sha256:$train_seal,source_sha256:$source_sha,
 checkpoints:[$arms[]|{arm:.name,checkpoint_sha256}],
 distinct_train_boundaries:108,
 collision_counts:{coarse:collision($for_collisions;$perm;"coarse"),
                  fine_same_cell:collision($for_collisions;$perm;"fine"),
                  joint_original_id:collision($for_collisions;$perm;"joint")},
 by_arm:[$arms[].name as $name |
   [$train_rows[].arms[]|select(.arm==$name)] as $summ |
   {arm:$name,counts:([$summ[].positions[]]|counts),
    free_exact:([$summ[]|select(.ordinary.exact_through_eos)]|length),
    free_exact_pairs:([$paired[].arms[]|select(.arm==$name and .both_exact)]|length)}],
 rows:$train_rows, paired:$paired, held_after_crossed_train_pair_fit:$held,
 held_score_limit:"Reported margins are against strongest coarse/in-cell rivals. A direct target-versus-opposite gap is unrecorded when the opposite is not a witnessed rival."}
