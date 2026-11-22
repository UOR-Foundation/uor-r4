def freq(f):map(f)|group_by(.)|map({v:.[0],n:length});
def n(f):map(select(f))|length;
def audit($traces):
 [$traces[]|select(.job_carry.anchor_token==2997)|
  . as $t|.job_carry as $c|$c.decisions[0] as $d|
  {id,pair,intent,wording,n_decisions:($c.decisions|length),termination:$c.end.reason,terminal,
   first_selection:[$d.effective_history,$d.q.outcome,$d.q.winner.form,$d.emitted_token],
   first_rows:($d.q.populated|length),correct_fst:($d.emitted_token==1541),third_steps,
   correct_value_prefix:(.third_job_prefix|length>0),
   sourced_value:(.third_job_prefix|length>0 and all(.[];.observed.source==.wanted_source and .observed.emitted==.wanted)),
   incorrect_source:([.third_job_prefix[]|select(.observed.source!=.wanted_source or .observed.emitted!=.wanted)][0]),
   wrong:[$t.expected,$t.actual,$t.first],relative_error:(if $t.first!=null then $t.first-$t.home_boundary else null end)}] |
 group_by(.intent)|map({intent:.[0].intent,armed:length,first_selections:freq(.first_selection),end:freq(.termination),terminals:freq(.terminal),
    correct_job:n(.correct_fst),through_job_opening:n(.correct_value_prefix),complete_job_sourced:n(.sourced_value),first_error:freq([.relative_error,.wrong[0],.wrong[1]]),
    first_bad_value_source:freq(if .incorrect_source==null then null else [.incorrect_source.wanted_source,.incorrect_source.observed.source,.incorrect_source.observed.kind] end)});
{by_arm:{job_neutral:audit($job[0]),form:audit($form[0]),history:audit($hist[0]),both:audit($both[0])},
 examples:[.rows[]|select(.intent=="away" and .arms["job-neutral"].entry!=null)]|sort_by(.id)|.[0:1]|map(
 {id,pair_id,intent,wording,job,home,job_boundary,home_boundary,arms:(.arms|map_values({first,expected_piece,actual_piece,text,exact,terminal}))})}
