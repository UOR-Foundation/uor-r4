def n(f): map(select(f))|length;
def counts(f): group_by(f)|map({value:(.[0]|f),n:length});
def phase:
  {n:length,exact:n(.x.exact),physical:n(.x.physical),retries:n(.retried),
   gain:n(.x.physical==true and .b.physical==false),loss:n(.x.physical==false and .b.physical==true),
   later:n(.x.wrong!=null and .b.wrong!=null and .x.wrong[0]>.b.wrong[0]),
   earlier:n(.x.wrong!=null and .b.wrong!=null and .x.wrong[0]<.b.wrong[0]),
   changed_at_same:n(.x.wrong!=null and .b.wrong!=null and .x.wrong[0]==.b.wrong[0] and .x.wrong!=.b.wrong),
   wrong_shapes:(map(select(.x.wrong!=null))|counts([(if .x.i!=null then .x.wrong[0]-.x.i else null end),.x.wrong[1],.x.wrong[2]]))};
def grouped: group_by(.group)|map({group:.[0].group,reading:phase});
def detail:
  {bound:(map(select(.cohort=="bound"))|phase),
   all_determinate:(map(select(.determinate))|phase),
   crossing:(map(select(.cohort=="bound" and .crossed))|phase),
   by_decision:(map(select(.cohort=="bound" and .crossed) | .group=[.b.read,.b.applied,.stop])|grouped),
   by_cohort:(map(.group=.cohort)|grouped),
   prior_pass:(map(select(.b.physical))|phase)};
(.[0]|INDEX(.id)) as $baseline |
map(. as $arm | {arm:.[0].arm,results:([0,-1]|map(. as $k | [$arm[] | . as $r |
  $baseline[.id] as $b | . + {x:.passes[$k],b:$b.passes[$k],crossed:$b.passes[-1].crossing,retried:((.passes|length)>1)}] |
  {phase:(if $k==0 then "initial" else "returned" end),detail:detail}))})
