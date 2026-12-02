def arms:"eligible","handoff","both","wrong","home","key","badkey";
def n(f):map(select(f))|length;
def hist:group_by(.)|map({value:.[0],n:length});
def addr($read):[$read[]?|.source];
def compare($reads;$s;$p):
 $s!=null and $p!=null and ($reads|length)>0 and addr($reads)==[range($s;$p+1)] and
 $reads[-1].token==16 and ($reads|map(.index))==[range($reads[0].index;$reads[-1].index+1)];
def metrics($a):[.[]|. as $r|.arms[$a][-1] as $p|$p.handoff as $h|$h.release as $l|
 {order,exact:$p.exact,selected:$p.receipt.inferred,consumed:$p.receipt.consumed,opening:$p.form,opener:$p.first_opener,
  status:$h.status,home_entry:$h.home_entry,job_entry:$h.job_entry,home_period:$h.home_period,job_period:$h.job_period,
  home_copy:compare($h.home_reads;$h.home_entry.expected_source;$h.home_entry.span.period),
  job_copy:compare($h.job_reads;$h.job_entry.expected_source;$h.job_entry.span.period),
  same_source_read:($h.home_entry.expected_source!=null and $h.home_entry.candidate_source==$h.home_entry.expected_source),
  wrong_same_token:($h.home_entry.same_token==true and $h.home_entry.expected_source!=$h.home_entry.candidate_source),
  opening_candidates:$p.receipt.lookup.state_lookup.forms,
  slots:[($p.receipt.lookup.state_lookup.rows[]?|select(.tier=="own" and .stage=="answer"))|[.form,.entries[0].token,.entries[0].right,.entries[0].wrong]],
  release_index:$l.index,job_selected:$l.job_selected,post_token:$l.emitted_token,
  release_valid:($h.home_period!=null and $l!=null and $l.index==$h.home_period.index+1 and $l.period==$h.home_period),
  release_lookup:(if $l==null then null else [$l.lookup.forms,$l.lookup.outcome,$l.lookup.winner.form,$l.lookup.winner.token,$l.emitted_token] end),
  release_rows:(if $l==null then null else [$l.lookup.rows[]?|[.form,.tier,.stage,.present,([.entries[]?.status]|unique)]] end)}]|
 {arm:$a,n:length,opening_queries:(map([.consumed,.opening,.opener])|hist),opening_slots:(map(.slots)|hist),
  statuses:(map(.status)|hist),home_entry_attempts:n(.home_entry!=null),valid_home_copy:n(.home_copy),
  wrong_same_token:n(.wrong_same_token),accepted_wrong_address:n(.wrong_same_token and .home_copy),
  home_first_valid_copy:n(.order=="home_first" and .home_copy),
  releases:n(.release_index!=null),valid_releases:n(.release_valid),live_job_wins:n(.release_lookup[2]==1223 and .release_lookup[3]==2997),selected_job_opener:n(.job_selected==true),
  release_outcomes:(map(.release_lookup)|map(select(.!=null))|hist),release_row_evidence:(map(.release_rows)|map(select(.!=null))|hist),
  job_entry_attempts:n(.job_entry!=null),complete_job_copy:n(.job_copy),
  sourced_home_then_job:n(.order=="home_first" and .home_copy and .job_copy)};
{all:[arms as $a|metrics($a)]}
