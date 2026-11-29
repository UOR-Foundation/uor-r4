def check($ok; $why): if $ok then . else error($why) end;
def hash_ok: type=="string" and test("^[a-f0-9]{64}$");
def integer_word: type=="number" and floor==. and .>=-4194304 and .<=4194304;
def by_request: map({key:(.request|tostring),value:.}) | from_entries;
def features_only: {h_coarse,h_fine,carry_i32le_sha256,shift_hist_i32le_sha256};
def comparison($a;$b):
  check(($a|length)==1024 and ($b|length)==1024 and all($a[],$b[];integer_word);
    "unexpected signed Q15 feature word or dimensions") |
  reduce range(1024) as $i
    ({changed_words:0,abs_l1_words:0,max_abs_delta_words:0,signed_delta_sum_words:0,
      opposite_nonzero_sign:0,zero_to_nonzero:0,nonzero_to_zero:0,
      same_nonzero_sign_changed:0,both_zero:0};
     $a[$i] as $x | $b[$i] as $y |
     ($y-$x) as $d | ($d|fabs) as $m |
     .abs_l1_words += $m | .max_abs_delta_words = ([.max_abs_delta_words,$m]|max) |
     .signed_delta_sum_words += $d |
     if $x==$y then
       if $x==0 then .both_zero += 1 else . end
     else
       .changed_words += 1 |
       if $x==0 then .zero_to_nonzero += 1
       elif $y==0 then .nonzero_to_zero += 1
       elif (($x<0)!=($y<0)) then .opposite_nonzero_sign += 1
       else .same_nonzero_sign_changed += 1 end
     end) |
  .equal = ($a==$b) |
  check(.equal==(.changed_words==0) and .equal==(.abs_l1_words==0) and
    .equal==(.max_abs_delta_words==0) and
    .changed_words==(.opposite_nonzero_sign+.zero_to_nonzero+.nonzero_to_zero+.same_nonzero_sign_changed) and
    (.signed_delta_sum_words|fabs)<=.abs_l1_words; "inconsistent exact feature displacement");
def first_diff($a;$b): [range(([($a|length),($b|length)]|max)) | select($a[.]!=$b[.])][0];
def unique_join($joins;$id;$offset):
  [$joins[] | select(.id==$id and .offset==$offset)] |
  check(length==1; "missing or duplicate teacher boundary join") | .[0];

def arm_receipts($name;$features;$teacher;$ordinary;$feature_sha;$checkpoint_sha):
  check(($features|length)==144 and ($ordinary|length)==64 and
        $teacher.prefixes==144 and ($teacher.teacher|length)==144 and
        $teacher.all_gpu_feature_words_state_and_winners_match and
        $teacher.checkpoint_sha256==$checkpoint_sha and
        $teacher.feature_tape_sha256==$feature_sha and
        ([$features[].id]==[range(144)]) and
        ([$ordinary[].id]==[range(64)]);
        "incomplete, unpinned or unordered arm receipts") |
  $teacher.teacher|by_request as $scores |
  check(($scores|length)==144; "duplicate teacher requests") |
  {name:$name,features:$features,scores:$scores,ordinary:$ordinary,
   feature_tape_sha256:$feature_sha,checkpoint_sha256:$checkpoint_sha};

def arm_pair($arms;$a;$b;$ja;$jb;$offset):
  [$arms[] as $arm |
   $arm.features[$ja.request] as $fa | $arm.features[$jb.request] as $fb |
   $arm.scores[($ja.request|tostring)] as $ta | $arm.scores[($jb.request|tostring)] as $tb |
   check($ta.target==$ja.target and $tb.target==$jb.target and
      $ta.assignment=="aligned" and $tb.assignment=="aligned" and
      $ta.winner==$fa.winner and $tb.winner==$fb.winner;
      "teacher score and physical winner do not join") |
   def side($row;$feature;$score):
     $arm.ordinary[$row.id] as $o |
     check($o.prefix_u16le_sha256==$row.prefix_u16le_sha256;
       "ordinary role prefix hash disagrees with evaluation truth") |
     ($o.emitted[:$offset]==$row.target[:$offset] and ($o.emitted|length)>$offset) as $reached |
     check(if $reached then
        $o.emitted[$offset]==$score.winner and
        $o.state_boundaries[$offset].carry_i32le_sha256==$feature.carry_i32le_sha256 and
        $o.state_boundaries[$offset].shift_hist_i32le_sha256==$feature.shift_hist_i32le_sha256
      else true end; "reached ordinary state differs from forced-prefix witness") |
     {conditional:{target:$score.target,winner:$score.winner,rank:$score.rank,
                   coarse_gap:$score.coarse_gap,fine_gap:$score.fine_gap},
      free:{reached_shared_target_prefix:$reached,emitted_at_offset:$o.emitted[$offset],
            first_wrong_offset:first_diff($o.emitted;$row.target),
            correct_through_distinguishing_token:($o.emitted[:($offset+1)]==$row.target[:($offset+1)]),
            exact_through_eos:($o.emitted==$row.target)}};
   side($a;$fa;$ta) as $original | side($b;$fb;$tb) as $swapped |
   {arm:$arm.name,original:$original,swapped:$swapped,
    conditional_winner_changed:($ta.winner!=$tb.winner),
    conditional_both_targets_elected:($ta.winner==$ta.target and $tb.winner==$tb.target),
    free_both_reached_shared_prefix:($original.free.reached_shared_target_prefix and $swapped.free.reached_shared_target_prefix),
    free_both_correct_through_distinguishing_token:($original.free.correct_through_distinguishing_token and $swapped.free.correct_through_distinguishing_token)}];

$truth[0] as $t |
$projection[0] as $p |
check($t.schema=="uor-r4.4407-wording-fact-truth/1" and $t.projection_sha256==$projection_sha and
      ($t.rows|length)==64 and ($p.rows|length)==64 and
      ([$t.rows[].id]==[range(64)]) and ([$p.rows[].id]==[range(64)]) and
      ($joins|length)==144 and ($requests|length)==144 and
      ([$joins[].request]==[range(144)]) and ([$requests[].id]==[range(144)]);
      "sealed evaluation packet and requests do not join") |
[arm_receipts("frozen";$frozen_f;$frozen_t[0];$frozen_o;$frozen_feature_sha;$frozen_checkpoint_sha),
 arm_receipts("repeated";$repeated_f;$repeated_t[0];$repeated_o;$repeated_feature_sha;$repeated_checkpoint_sha),
 arm_receipts("diverse";$diverse_f;$diverse_t[0];$diverse_o;$diverse_feature_sha;$diverse_checkpoint_sha)] as $arms |
check(all($frozen_f[]; (.h_coarse|length)==1024 and (.h_fine|length)==1024 and
         all(.h_coarse[],.h_fine[];integer_word) and
         (.carry_i32le_sha256|hash_ok) and (.shift_hist_i32le_sha256|hash_ok));
      "invalid feature tape words or state hashes") |
check(all(range(144); . as $i | ($frozen_f[$i]|features_only)==($repeated_f[$i]|features_only)
  and ($frozen_f[$i]|features_only)==($diverse_f[$i]|features_only));
  "identical-prefix feature or recurrent state differs across readout-only checkpoints") |
[$t.rows[] | select(.facts=="swapped") |
  . as $b |
  [$t.rows[] | select(.facts=="original" and .slot==$b.slot and .family==$b.family)] |
  check(length==1; "missing or duplicate unreversed prompt") | .[0] as $a |
  first_diff($a.target;$b.target) as $offset |
  check($a.passage==$b.passage and $a.target==$b.opposite_target and
    $b.target==$a.opposite_target and $offset!=null and $offset<($a.target|length) and
    $offset<($b.target|length) and $a.target[$offset]!=1 and $b.target[$offset]!=1 and
    $a.target[:$offset]==$b.target[:$offset];
    "discriminating token does not follow identical causal answer IDs") |
  unique_join($joins;$a.id;$offset) as $ja | unique_join($joins;$b.id;$offset) as $jb |
  check($ja.target==$a.target[$offset] and $jb.target==$b.target[$offset] and
    $requests[$ja.request].prefix==($p.rows[$a.id].prefix+$a.target[:$offset]) and
    $requests[$jb.request].prefix==($p.rows[$b.id].prefix+$b.target[:$offset]);
    "conditional requests had unexpected history or target") |
  $frozen_f[$ja.request] as $fa | $frozen_f[$jb.request] as $fb |
  {passage:$a.passage,slot:$a.slot,family:$a.family,original_id:$a.id,swapped_id:$b.id,
   offset:$offset,preceding_target_ids:$a.target[:$offset],
   original_request:$ja.request,swapped_request:$jb.request,
   feature_displacement:{coarse:comparison($fa.h_coarse;$fb.h_coarse),
                         fine:comparison($fa.h_fine;$fb.h_fine),
                         carry_hash_equal:($fa.carry_i32le_sha256==$fb.carry_i32le_sha256),
                         shift_hash_equal:($fa.shift_hist_i32le_sha256==$fb.shift_hist_i32le_sha256)},
   state_hashes:{original:($fa|del(.h_coarse,.h_fine,.id,.winner)),swapped:($fb|del(.h_coarse,.h_fine,.id,.winner))},
   arms:arm_pair($arms;$a;$b;$ja;$jb;$offset)}] as $pairs |
check(($pairs|length)==12; "expected 12 paired fixed-question reversals") |
{schema:"uor-r4.4407-fixed-question-state-readback/1",scope:"exploratory descriptive readback of sealed captures",
 comparison_at:"first distinct target original ID after identical preceding answer IDs",
 checked_identical_prefix_across_arms:{rows:144,coarse_fine_words_per_row:2048,
  exactly_equal_feature_words_and_carry_shift_hashes:true},
 projection_sha256:$projection_sha,run_seal_sha256:$run_seal,panel_seal_sha256:$panel_seal,source_sha256:$source_sha,
 arm_receipts:[$arms[]|{arm:.name,feature_tape_sha256,checkpoint_sha256}],
 pairs:$pairs,
 census:{
  pairs:($pairs|length),
  exact_state_equality:{coarse:([$pairs[]|select(.feature_displacement.coarse.equal)]|length),
                        fine:([$pairs[]|select(.feature_displacement.fine.equal)]|length),
                        carry_hash:([$pairs[]|select(.feature_displacement.carry_hash_equal)]|length),
                        shift_hash:([$pairs[]|select(.feature_displacement.shift_hash_equal)]|length)},
  by_arm:([$pairs[].arms[]]|group_by(.arm)|map({arm:.[0].arm,
     conditional_winner_changed:([.[]|select(.conditional_winner_changed)]|length),
     conditional_both_targets_elected:([.[]|select(.conditional_both_targets_elected)]|length),
     free_both_reached_shared_prefix:([.[]|select(.free_both_reached_shared_prefix)]|length),
     free_both_correct_through_distinguishing_token:([.[]|select(.free_both_correct_through_distinguishing_token)]|length)}))}}
