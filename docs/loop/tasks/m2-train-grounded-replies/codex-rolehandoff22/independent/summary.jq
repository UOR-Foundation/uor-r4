def row_attempts:
  [.[] as $r | ($r.phases[] as $phase |
    ($r|del(.phases)) + {attempt:(if $phase.number==0 then "initial" else "retry" end), phase:$phase}),
    ($r|del(.phases)) + {attempt:"returned",phase:$r.phases[-1]}];
def count(f): map(select(f))|length;
def summarize:
  {rows:length, retries:count(.phase.number==1), exact:count(.phase.exact), eos:count(.phase.terminal=="eos"),
   native_role_correct:count(.desired==.phase.opening.reader.inferred),
   native_role_abstained:count(.phase.opening.reader.inferred==null),
   first_opener:count(.desired==.phase.opening.selected),
   first_sentence_text:count(.phase.sentences[0].text),
   first_physical:count(.phase.first_physical),
   physical_second:count(.phase.sentences[1].physical),
   two_text:count(.phase.two_text), two_physical:count(.phase.two_physical),
   third_job:count(.phase.sentences[2].text), third_job_physical:count(.phase.sentences[2].physical),
   three_text:count(.phase.three_text), three_physical:count(.phase.three_physical),
   fourth_home:count(.phase.sentences[3].physical), 
   handoff_entries:count(.phase.handoff.home_entry!=null),
   handoff_home_periods:count(.phase.handoff.home_period!=null),
   handoff_releases:count(.phase.handoff.release!=null),
   handoff_live_wins:count(.phase.handoff.release.job_selected==true and .phase.handoff.release.lookup.winner!=null),
   handoff_saved_key_wins:count(.phase.handoff.key_recovery.status=="consumed"),
   handoff_job_periods:count(.phase.handoff.job_period!=null),
   handoff_status:(group_by(.phase.handoff.status)|map({status:.[0].phase.handoff.status,rows:length})),
   first_error:(group_by([.phase.error.phase,.phase.error.offset,.phase.error.expected,.phase.error.actual])|
     map({phase:.[0].phase.error.phase,offset:.[0].phase.error.offset,
          expected:.[0].phase.error.expected,actual:.[0].phase.error.actual,rows:length}))};
row_attempts as $attempts |
{arms:($attempts|group_by([.arm,.attempt])|map(.[0]|{arm,attempt}) as $keys |
   ($attempts|group_by([.arm,.attempt])) as $cells |
   [range(0;($keys|length))| . as $n| $keys[$n]+($cells[$n]|summarize)]),
 splits:($attempts|group_by([.arm,.attempt,.stratum,.wording,.desired,.alignment,.ending,.fourth])|
   map((.[0]|{arm,attempt,stratum,wording,desired,alignment,ending,fourth})+summarize))}
