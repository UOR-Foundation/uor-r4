def arms:"baseline","eligible","handoff","both","home","wrong","key","badkey";
def hist:group_by(.)|map({value:.[0],n:length});
def n(f):map(select(f))|length;
def count_matches($reply;$wanted):
 ([range(0;($wanted|length))|select($reply[.]!=$wanted[.])][0]//($wanted|length));
def progress($refs;$arm):
 map(. as $row|.arms[$arm][-1] as $p|$refs[.id] as $gold|
   ($gold.home|length) as $second_start|($second_start+($gold.job|length)) as $third_start|
   {wording,first_source:$p.first.authenticated,
    second_matches:count_matches($p.reply[$second_start:];$gold.job),
    second_source:$p.second.authenticated,third_matches:count_matches($p.reply[$third_start:];$gold.job),
    third_source:$p.third.authenticated,exact:$p.exact,
    wrong:$p.wrong,first_release_step:$p.first_release_step})|
 {arm:$arm,home_first:length,physical_home:n(.first_source),
  pending_job:[.[]|select(.first_source)]|{cases:length,first_token:n(.second_matches>=1),
    full_opener:n(.second_matches>=3),full_sourced_job:n(.second_source),
    third_job_opener:n(.second_source and .third_matches>=3),third_job_source:n(.second_source and .third_source),
    exact:n(.exact),mismatches:(map(.wrong)|hist),
    first_release:(map([.first_release_step.form,.first_release_step.emitted,.first_release_step.entry,.first_release_step.action])|hist)}};
($gold[0]|INDEX(.id)) as $refs|map(select(.order=="home_first"))|
 {overall:[arms as $a|progress($refs;$a)],by_wording:[group_by(.wording)[]|{wording:.[0].wording,metrics:[("both","key") as $a|progress($refs;$a)]}]}
