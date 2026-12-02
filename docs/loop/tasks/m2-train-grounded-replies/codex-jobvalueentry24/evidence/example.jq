def read_at($s):
  {offset:$s.offset,token:$s.word,source:$s.source,action:$s.action,active_before:$s.before,active_after:$s.after,
   release_armed:$s.release_armed,release_pending:$s.release_pending,proposal:$s.proposal_word,proposal_source:$s.proposal_source};
def inspect($a;$role):
  ($a.spans[$role]//{}) as $v |
  {your:read_at($a.your),job:read_at($a.job),is:read_at($a.is),
   physical_value:[$v.path[]?|{offset,token:.word,source,action,before,after,release_armed}],
   period:read_at($v.period),post_period:read_at($v.after_period),post_decision:$v.post_decision,wrong:$a.wrong,
   original_address_miss:$a.wrong_copy,exact:$a.physical_exact,literal:$a.literal_exact,terminal:$a.terminal};
def arm($x;$role):
  {retries:$x.retries,steps:$x.steps,first:inspect($x.first;$role),returned:inspect($x.returned;$role)};
(map(select(.action=="job"))|sort_by(.id)|first) as $n |
($original[0]|INDEX(.id)) as $j | ($rival[0]|INDEX(.id)) as $h |
$n|{id,pair,wording,job_text,home_text,original_job,original_home,expected_head,job_second,home_second,
   native:arm($n;"job"),job:arm($j[.id];"job"),home:arm($h[.id];"home")}
