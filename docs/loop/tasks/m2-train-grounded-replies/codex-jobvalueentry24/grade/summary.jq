def n(f): map(select(f))|length;
def sum(f): map(f)|add//0;
def hist(f): map(f)|group_by(.)|map({value:.[0],rows:length})|sort_by(-.rows,.value);
def counts:
  {job_through_period:n(.job_through_period),home_through_period:n(.home_through_period),
   authenticated_opener:n(.third.opener.authentic_address),authenticated_job:n(.third.successor.authentic_address),
   native_connector:n(.value.eligible),entry_selected:n(.value.entry.selected),entry_literal_job:n(.value.entry.literal_job),
   entry_original_job:n(.value.entry.original_job),entry_original_home:n(.value.entry.original_home),
   entry_source_less_collision:n(.value.entry.source_less_collision),
   second_literal_job:n(.value.second.literal_job),second_literal_home:n(.value.second.literal_home),
   second_original_job:n(.value.second.original_job),second_original_home:n(.value.second.original_home),
   second_source_less:n(.value.second.actual!=null and .value.second.source==null),
   job_value_literal:n(.value.job.literal),home_value_literal:n(.value.home.literal),
   job_value_physical:n(.value.job.physical),home_value_physical:n(.value.home.physical),
   selected_period_released:n(.value.period.released),selected_period_native_lookup:n(.value.post_period.native),
   selected_period_cap:n(.value.post_period.terminal=="cap"),
   selected_period_exhaustion:n(.value.post_period.terminal=="exhausted"),
   selected_period_eos:n(.value.post_period.native and .value.post_period.actual.id==1),
   selected_period_next:hist(.value.post_period|if .==null then null else {actual,terminal,native} end),
   emitted_eos:n(.emitted_eos),early_eos:n(.eos_early),late_eos:n(.eos_late),missing_eos:n(.eos_missing),
   literal_exact:n(.literal_exact),original_address_exact:n(.original_address_exact),
   first_wrong:hist(.first_wrong),first_wrong_token:hist(.first_wrong_token),
   first_wrong_source:hist(.first_wrong_source)};
def coverage($arm):
  {planned:length,reached:n(.reached),attempted:n(.arms[$arm].attempts>0),
   first:(map(.arms[$arm].first // {})|counts),returned:(map(.arms[$arm].returned // {})|counts),
   attempts:sum(.arms[$arm].attempts//0),retries:sum(.arms[$arm].retries//0),steps:sum(.arms[$arm].steps//0),
   discarded_steps:sum([.arms[$arm].passes[]?|select(.discarded)|.steps]|add//0),
   matched_attempt_prefixes:sum(.control[$arm].matched_attempt_prefixes//0),
   unmatched_native_retry:n(.control[$arm].unmatched_native_retry),unmatched_arm_retry:n(.control[$arm].unmatched_arm_retry)};
def pairs($arm;$stage):
  [group_by(.pair)[] | {pair:.[0].pair,
    reached:all(.[];.reached),both_literal:all(.[]; .arms[$arm][$stage].literal_exact==true),
    both_exact:all(.[]; .arms[$arm][$stage].original_address_exact==true),
    stop:any(.[]; .pending=="stop" and .arms[$arm][$stage].original_address_exact==true),
    job:any(.[]; .pending=="job" and .arms[$arm][$stage].original_address_exact==true)}] as $pairs |
  {stage:$stage,planned:($pairs|length),reached:($pairs|n(.reached)),
   both_literal:($pairs|n(.both_literal)),both_exact:($pairs|n(.both_exact)),
   two_only:($pairs|n(.stop and (.job|not))),three_only:($pairs|n(.job and (.stop|not))),
   exact_pairs:[$pairs[]|select(.both_exact)|.pair]};
{planned_rows:length,planned_pairs:(group_by(.pair)|length),reached_rows:n(.reached),
 stock:[group_by(.pending)[]|{pending:.[0].pending,planned:length,reached:n(.reached),literal_exact:n(.stock.literal_exact),
                             first_wrong_token:hist(.stock.first_wrong_token)}],
 arms:[["predecessor","native","job","home"][] as $arm |
       {arm:$arm,overall:coverage($arm),
        directions:[group_by(.pending)[]|{pending:.[0].pending,counts:coverage($arm)}],
        pairs:[["first","returned"][] as $stage | pairs($arm;$stage)]}]}
