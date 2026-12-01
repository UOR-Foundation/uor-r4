# Compact TRAIN readback for a single completed ordinary arm and a physical frozen reference.
def check($ok; $msg): if $ok then . else error($msg) end;
def wrong($target; $actual):
  [range(0; ([($target|length),($actual|length)]|max)) | select($target[.]!=$actual[.])][0];
def dist: group_by(.) | map({key:.[0],value:length}) | from_entries;
def motion($b; $a):
  if $b==null and $a==null then "kept_exact"
  elif $b==null then "lost_exact" elif $a==null then "gained_exact"
  elif $a>$b then "later" elif $a<$b then "earlier" else "same_offset" end;
check($t[0].cohort=="train" and ($t[0].rows|length)==96 and
      ($f|length)==96 and ($a|length)==96; "incomplete TRAIN join") |
[range(96) as $i | $t[0].rows[$i] as $r | $a[$i] as $seen | $f[$i] as $base |
 check($r.id==$i and $seen.id==$i and $base.id==$i and
       $r.prefix_u16le_sha256==$seen.prefix_u16le_sha256 and $r.prefix_u16le_sha256==$base.prefix_u16le_sha256 and
       $r.target[-1]==1 and ($seen.emitted|length)>0 and
       (($seen.stop=="eos")==($seen.emitted[-1]==1)); "invalid capture") |
 wrong($r.target;$seen.emitted) as $err | wrong($r.target;$base.emitted) as $before |
 {group:$r.group_id,year:($r.slot==$r.edited_slot),exact:($err==null and $seen.stop=="eos"),
  stop:$seen.stop,err:$err,first_correct:($seen.emitted[0]==$r.target[0]),
  motion:motion($before;$err), changed:($base.emitted!=$seen.emitted)}] as $rows |
($rows|group_by(.group)) as $articles |
check(($articles|length)==24 and all($articles[];length==4); "bad article roster") |
{cohort:"TRAIN",arm:$arm,checkpoint_sha256:$model,ordinary_capture_sha256:$capture,
 stock_matching_boundaries:$boundaries,rows:96,exact_through_eos:([$rows[]|select(.exact)]|length),
 four_reply_articles_exact:([$articles[]|select(all(.[];.exact))]|length),
 correct_first_original_id:([$rows[]|select(.first_correct)]|length),
 stop:([$rows[].stop]|dist),first_wrong_offset:([$rows[]|select(.err!=null)|.err|tostring]|dist),
 first_wrong_offset_edited_year:([$rows[]|select(.year and .err!=null)|.err|tostring]|dist),
 first_error_movement_vs_frozen:([$rows[].motion]|dist),
 any_emission_changed_vs_frozen:([$rows[]|select(.changed)]|length)}
