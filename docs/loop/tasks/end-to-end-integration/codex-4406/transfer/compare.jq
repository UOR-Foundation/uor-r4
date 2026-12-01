def check($ok; $message): if $ok then . else error($message) end;
def teacher_index:
  .teacher | map({key:([.request,.assignment]|tojson),value:.}) | from_entries;
def difference($a; $b):
  {rank:($b.rank-$a.rank),coarse_gap:($b.coarse_gap-$a.coarse_gap),
   fine_gap:($b.fine_gap-$a.fine_gap)};
def vector_delta($a; $b):
  check(($a|length)==1024 and ($b|length)==1024; "feature dimensions differ") |
  reduce range(1024) as $i ({absolute_l1:0,absolute_max:0,identical_words:0};
    (($a[$i]-$b[$i]) | fabs) as $m |
    .absolute_l1 += $m | .absolute_max = ([.absolute_max,$m]|max) |
    .identical_words += (if $m==0 then 1 else 0 end));
def first_error($emitted; $targets):
  ([range($targets|length) | select($emitted[.] != $targets[.])][0] //
   (if ($emitted|length)>($targets|length) then ($targets|length) else null end));
def state_words: {carry_i32le_sha256,shift_hist_i32le_sha256};
def cell($perm; $token): ($perm[$token]/64|floor);
def diagnose($perm; $score):
  if $score.winner==$score.target then "target_elected"
  elif cell($perm;$score.winner) != cell($perm;$score.target) then
    if $score.coarse_gap==0 then "coarse_tie" else "coarse_outranked" end
  elif $score.fine_gap==0 then "fine_tie"
  else "fine_outranked"
  end;
def checked_native($fit; $held; $fitf; $heldf):
  check(all([$fit,$held][];
            .all_gpu_feature_words_state_and_winners_match and .prefixes==40 and (.teacher|length)==44)
            and $fit.checkpoint_sha256==$held.checkpoint_sha256
            and ($fitf|length)==40 and ($heldf|length)==40; "unverified or incomplete teacher tape");

$fit_teacher[0] as $fit |
$held_teacher[0] as $held |
$fit_frozen[0] as $fit_base |
$held_frozen[0] as $held_base |
$permutation[0].vocab_perm as $perm |
checked_native($fit;$held;$fit_features;$held_features) |
checked_native($fit_base;$held_base;$fit_features;$held_features) |
check(($perm|length)==4096 and ($perm|sort)==[range(4096)] and
      $fit.feature_tape_sha256==$fit_sha and $held.feature_tape_sha256==$held_sha and
      $fit.checkpoint_sha256==$ordinary_manifest[0].checkpoint_sha256;
      "checkpoint, feature tape or permutation identity differs") |
($fit|teacher_index) as $ft |
($held|teacher_index) as $ht |
($fit_base|teacher_index) as $fb |
($held_base|teacher_index) as $hb |
($joins[0]|group_by(.source_id,.assignment)) as $groups |
check(($groups|length)==8 and ($joins[0]|length)==44; "boundary joins have wrong census") |
[$groups[] |
  sort_by(.offset) as $events |
  $events[0] as $start |
  ($events|map(.target)) as $targets |
  $ordinary[$start.fit_evaluation_id] as $fit_row |
  $ordinary[$start.held_evaluation_id] as $held_row |
  check($fit_row.id==$start.fit_evaluation_id and $held_row.id==$start.held_evaluation_id
        and ($events|map(.offset))==[range($events|length)]; "ordinary roster or answer offset differs") |
  first_error($fit_row.emitted;$targets) as $fit_error |
  first_error($held_row.emitted;$targets) as $held_error |
  [$events[] as $event |
   ($event|[.fit_request,.assignment]|tojson) as $fit_key |
   ($event|[.held_request,.assignment]|tojson) as $held_key |
   $ft[$fit_key] as $a | $ht[$held_key] as $b |
   $fb[$fit_key] as $base_a | $hb[$held_key] as $base_b |
   $fit_features[$event.fit_request] as $af | $held_features[$event.held_request] as $bf |
   check(all([$a,$b,$base_a,$base_b][]; .target==$event.target and .rank>=1 and .rank<=4095) and
         $af.id==$event.fit_request and $bf.id==$event.held_request and
         $a.winner==$af.winner and $b.winner==$bf.winner;
         "teacher/feature boundary identity differs") |
   $event.offset as $position |
   check((if $fit_error==null or $position<=$fit_error then
           $fit_row.emitted[:$position]==$targets[:$position] and $a.winner==$fit_row.emitted[$position] and
           ($af|state_words)==($fit_row.state_boundaries[$position]|state_words)
         else true end) and
         (if $held_error==null or $position<=$held_error then
           $held_row.emitted[:$position]==$targets[:$position] and $b.winner==$held_row.emitted[$position] and
           ($bf|state_words)==($held_row.state_boundaries[$position]|state_words)
         else true end);
         "teacher winner disagrees with self-fed ordinary trace on matching prefix") |
   {offset:$position,target:$event.target,fit:$a,held:$b,
    held_minus_fit:difference($a;$b),
    fit_acquired_vs_frozen:difference($base_a;$a),
    held_acquired_vs_frozen:difference($base_b;$b),
    fit_failure_stage:diagnose($perm;$a),held_failure_stage:diagnose($perm;$b),
    fit_first_unassisted_error:($position==$fit_error),
    held_first_unassisted_error:($position==$held_error),
    feature_word_difference:{coarse:vector_delta($af.h_coarse;$bf.h_coarse),
                             fine:vector_delta($af.h_fine;$bf.h_fine)}}] as $boundaries |
  check(($fit_error==null or $fit_error<($boundaries|length)) and
        ($held_error==null or $held_error<($boundaries|length)); "unmappable ordinary error after EOS") |
  {source_id:$start.source_id,assignment:$start.assignment,
   first_fit_error:($boundaries|map(select(.fit_first_unassisted_error))[0]),
   first_held_error:($boundaries|map(select(.held_first_unassisted_error))[0]),
   boundaries:$boundaries}] as $rows |
{arm:$arm,checkpoint_sha256:$fit.checkpoint_sha256,
 fit_feature_tape_sha256:$fit_sha,held_feature_tape_sha256:$held_sha,rows:$rows}
