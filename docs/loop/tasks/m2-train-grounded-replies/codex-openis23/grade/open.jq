def need($ok;$message): if $ok then . else error($message) end;
def policy:
  . as $b | .empty_read_retry==.passes[0].unresolved_missed and
  (.passes|map(.empty_read))==(if .empty_read_retry then [false,true] else [false] end) and
  all(.passes[]; .retry_policy=="selective" and .discarded==((.empty_read|not) and .unresolved_missed)) and
  all(.passes[1:][]; .job_open==null);
def no_offer: del(.baseline.passes[0].job_open);
def first_error($opener;$value):
  if $opener==null then $value elif $value==null or $opener.index<=$value.index then $opener else $value end;
def grade($old;$a;$w;$arm;$score):
  $w.opener as $o | $old.baseline.passes[0] as $before | $a.baseline.passes[0] as $after |
  $before.steps[2] as $native | $after.steps[2] as $actual | $after.job_open as $offer |
  ($before.reply[:2]==[2997,1541] and $native.form==1223) as $opportunity |
  ($opportunity and $native.proposal_raw[21:23]==[($native.source // 4294967295),$native.emitted]) as $reached |
  need($o.is_at==$w.job[0]-1 and $o.job_at==$o.is_at-1 and
    $w.prompt[$o.job_at:$o.is_at+1]==[1541,435] and $w.prompt[$o.is_at]==$w.gold[2] and
    ($o.neutral_is_at==null or ($w.prompt[$o.neutral_is_at]==435 and $o.neutral_is_at>=$w.current_user[0] and $o.neutral_is_at<$w.current_user[1]));
    "invalid original successor or equal-token rival at "+$w.id) |
  need($a.home_locator==$old.home_locator and ($old.baseline|policy) and ($a.baseline|policy);
    "changed read, retry policy or discarded attempt at "+$w.id) |
  need($before.steps[:2]==$after.steps[:2] and $native.incoming_cursor==$actual.incoming_cursor and
    $native.proposal_raw==$actual.proposal_raw;"changed prefix or native proposal at "+$w.id) |
  need(if $arm=="native" or ($reached|not) then $offer==null and $a==$old
    else $offer!=null and [$offer.index,$offer.form,$offer.job_entry_start,$offer.declaration_start,$offer.source_verified,$offer.expected_source,$offer.expected_token]==
      [2,1223,$w.job[0],($o.job_at-5),true,$o.is_at,435] and
      [$offer.native_token,$offer.native_source]==[$native.emitted,$native.source] and
      ($offer.offered_token==(if $offer.offered_source==null then null else $w.prompt[$offer.offered_source] end)) and
      (if $arm=="verified" then $offer.offered_source==$o.is_at and
          (if $offer.status=="latched" then [$actual.action,$actual.attempt_source,$actual.emitted,$actual.source]==["job_open_successor",$o.is_at,435,$o.is_at] and
            ($after.steps[3]==null or $after.steps[3].incoming_cursor==$o.is_at)
           else ($offer.status=="native_authenticated" and $native.source==$o.is_at and $actual==$native and ($a|no_offer)==$old) end)
       else $offer.offered_source==$o.neutral_is_at and
          $offer.status==(if $native.source==$o.is_at and $native.emitted==435 then "native_authenticated" elif $o.neutral_is_at==null then "rival_unavailable" else "wrong_address" end) and
          ($a|no_offer)==$old end)
    end;"unbound offer or changes outside first-pass opportunity at "+$w.id) |
  ($score.attempts | to_entries | map(.key as $i | .value |
    (if $i==0 and $reached and $o.is_at!=$actual.source then
       {index:2,expected_source:$o.is_at,actual_source:$actual.source,expected_token:435,actual_token:$actual.emitted}
     else null end) as $err |
    . + {original_first_wrong:first_error($err;.source_first_wrong),
      joined_first_wrong:first_error($err;.physical_first_wrong),original_exact:(.physical_exact and $err==null)})) as $attempts |
  $score+{attempts:$attempts,wording:$w.wording,question:$w.question,fact_values:$w.fact_values,
    open_gate:{opportunity:$opportunity,reached:$reached,offer:$offer,expected_source:$o.is_at,neutral_rival:$o.neutral_is_at,
      native_source:$native.source,native_token:$native.emitted,actual_source:$actual.source,actual_token:$actual.emitted,
      next_cursor:$after.steps[3].incoming_cursor},unchanged_passes:($before==$after)};
($native[0]|INDEX(.id)) as $n | ($raw[0]|INDEX(.id)) as $r | ($scores[0]|INDEX(.id)) as $s |
[.[] as $w | grade($n[$w.id];$r[$w.id];$w;$arm;$s[$w.id])]
