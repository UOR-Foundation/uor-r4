def n(f): map(select(f))|length;
def hist(f): map(f)|group_by(.)|map({value:.[0],rows:length})|sort_by(-.rows,.value);
def sum(f): map(f)|add//0;
def counts:
  {job_through_period:n(.job_through_period),home_through_period:n(.home_through_period),
   third_opener:n(.third_opener),third_through_period:n(.third_through_period),
   opener_same_token:n(.third.opener.same_token),authentic_opener:n(.third.opener.authentic_address),
   decoy_opener:n(.third.opener.decoy_address), selected_opener:n(.third.opener.receipt.status=="selected"),
   selected_opener_discarded:n(.discarded and .third.opener.receipt.status=="selected"),
   job_token:n(.third.successor.literal_job),job_authentic_source:n(.third.successor.authentic_address),
   job_selected_source:n(.third.successor.selected_address),
   same_token_user_job:n(.third.successor.rival_address), selected_job:n(.third.successor.receipt.status=="selected"),
   selected_job_discarded:n(.discarded and .third.successor.receipt.status=="selected"),
   successor_exhausted_before_emit:n(.third.successor.exhausted_before_emit),
   connector_is:n(.third.connector.literal_is), connector_native_is:n(.third.connector.native_is),
   third_first_value_original:n(.third.first_original_value.original_address),
   qualified_original_job_entry:n(.third.first_original_value.qualified), qualified_original_period:n(.third.original_period.qualified),
   third_period_original:n(.third.original_period.original_address),third_eos:n(.third.eos.emitted_at_end),
   truncated_at_verified_home:n(.truncated_at_verified_home),authenticated_full_exact:n(.authenticated_full_exact),
   after_home:hist(.after_home|if .==null then null else {actual,expected,terminal} end),
   authentic_eos_row_available:n(.posts_home.status=="selected"),attempted_eos_query:n(.posts_home.pending=="stop"),
   emitted_eos:n(.emitted_eos),eos_after_verified_home:n(.eos_after_verified_home),
   eos_at_true_release:n(.eos_at_true_release),early_eos:n(.eos_early),late_eos:n(.eos_late),
   missing_eos:n(.eos_missing),literal_exact:n(.literal_exact),physical_exact:n(.exact),
   first_wrong:hist(.first_wrong),first_wrong_token:hist(.first_wrong_token),
   first_wrong_source:hist(.first_wrong_source),first_wrong_copy_source:hist(.first_wrong_copy_source)};
def pair_summary($arm;$stage):
  [group_by(.pair)[] | {pair:.[0].pair,
    reached:all(.[];.reached),both_literal:all(.[]; .reached and (.arms[$arm][$stage].literal_exact==true)),
    both_authenticated:all(.[]; .reached and (.arms[$arm][$stage].authenticated_full_exact==true)),both_exact:all(.[]; .reached and (.arms[$arm][$stage].exact==true)),
    two:([.[]|select(.pending=="stop")|.arms[$arm][$stage].exact][0]//false),
    three:([.[]|select(.pending=="job")|.arms[$arm][$stage].exact][0]//false)}];
def movement($arm;$stage):
  [.[]|select(.reached)|
    .arms.native[$stage] as $n | .arms[$arm][$stage] as $x |
    {id,pair,pending,native:($n|{first_wrong,after_home,exact,eos_at_true_release}),
     alternative:($x|{first_wrong,after_home,exact,eos_at_true_release}),
     wrong_offset_delta:(if $n.first_wrong!=null and $x.first_wrong!=null
                         then $x.first_wrong.offset-$n.first_wrong.offset else null end)}];
def coverage($arm):
  {planned:length,reached:n(.reached),attempted:n(.arms[$arm].attempts>0),
   first:(map(.arms[$arm].first // {})|counts),
   returned:(map(.arms[$arm].returned // {})|counts),
   attempts:sum(.arms[$arm].attempts//0),retries:sum(.arms[$arm].retries//0),
   steps:sum(.arms[$arm].steps//0),
   matched_attempt_prefixes:sum(.control[$arm].matched_attempt_prefixes//0),
   unmatched_native_retry:n(.control[$arm].unmatched_native_retry),
   unmatched_arm_retry:n(.control[$arm].unmatched_arm_retry)};
. as $all |
{planned_rows:length,planned_pairs:(group_by(.pair)|length),reached_rows:n(.reached),
 stock:[group_by(.pending)[]|{pending:.[0].pending,planned:length,reached:n(.reached),
    literal_exact:n(.stock.literal_exact),first_wrong_token:hist(.stock.first_wrong_token)}],
 arms:[["predecessor","native","authenticated","wrong-address"][] as $a |
   {arm:$a,overall:coverage($a),
    directions:[group_by(.pending)[] | {pending:.[0].pending,counts:coverage($a)}],
    pairs:[["first","returned"][] as $stage |
      pair_summary($a;$stage) as $p |{stage:$stage,planned:($p|length),reached:($p|n(.reached)),
        both_literal:($p|n(.both_literal)),both_authenticated:($p|n(.both_authenticated)),
        both_exact:($p|n(.both_exact)),two_only:($p|n(.two and (.three|not))),
        three_only:($p|n(.three and (.two|not))),exact_pairs:[$p[]|select(.both_exact)|.pair]}],
    movement:(if ($a=="authenticated" or $a=="wrong-address") then
      [["first","returned"][] as $stage | {stage:$stage,rows:movement($a;$stage)}] else null end)}]}
