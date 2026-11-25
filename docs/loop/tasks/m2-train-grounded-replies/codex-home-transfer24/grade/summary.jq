def count(f): map(select(f)) | length;
def attempts:
  {issued:length, literal_exact:count(.literal_exact), original_address_exact:count(.original_address_exact),
   early_eos:count(.eos.early), missing_eos:count(.eos.missing), late_eos:count(.eos.late),
   extra_token:count(.eos.extra_token), third_copy:count(.third_job.physical),
   third_release:count(.third_job.physical and .third_job.period.release_armed),
   fourth_opening:count(.fourth_release.opening),
   fourth_literal_period:count(.fourth_release.matched_through_period),
   fourth_physical_period:count(.fourth_release.physical_through_period),
   contradictory_fourth_source:count(.fourth_release.contradictory_source),
   wrong_fourth_period:count(.fourth_release.wrong_period),
   early_fourth_period:count(.fourth_release.early_period),
   verified_diagnostic_eos:count(.fourth_release.diagnostic_eos),
   reported_status:(map(.fourth_release.receipt.status|strings)|group_by(.)|map({status:.[0],n:length})),
   early_fourth_divergence:count(.fourth_release.early_divergence),
   emitted_tokens:(map(.tokens)|add),steps:([.[].steps|numbers]|add),
   terminals:(group_by(.terminal)|map({terminal:.[0].terminal,n:length})),
   first_wrong_tokens:([.[].first_wrong_token|select(.!=null)|{offset,expected,observed}]|
     group_by([.offset,.expected.id,.observed.id])|map(.[0]+{n:length})),
   first_wrong_addresses:([.[].first_wrong_source|select(.!=null)|{offset,expected_source,observed_source}]|
     group_by([.offset,.expected_source,.observed_source])|map(.[0]+{n:length}))};
. as $panel |
{
  issued:length,matched_pairs:(group_by(.pair)|length),
  unchanged_prefixes:count(.unchanged_prefixes), unchanged_stops:count(.unchanged_stop),
  stock:(group_by(.release_action)|map({action:.[0].release_action,score:(map(.stock)|attempts)})),
  arms:[($panel[0].arms|keys[]) as $arm |
    {arm:$arm, paired_literal_exact:($panel|group_by(.pair)|count(all(.[];.arms[$arm].returned.literal_exact))),
     paired_original_address_exact:($panel|group_by(.pair)|count(all(.[];.arms[$arm].returned.original_address_exact))),
     directions:($panel|group_by(.release_action)|map({action:.[0].release_action,
       first:(map(.arms[$arm].first)|attempts),returned:(map(.arms[$arm].returned)|attempts),
       recovered_literal:count(.arms[$arm].returned.literal_exact and (.arms.native.returned.literal_exact|not)),
       lost_literal:count((.arms[$arm].returned.literal_exact|not) and .arms.native.returned.literal_exact),
       recovered_address_exact:count(.arms[$arm].returned.original_address_exact and (.arms.native.returned.original_address_exact|not)),
       lost_address_exact:count((.arms[$arm].returned.original_address_exact|not) and .arms.native.returned.original_address_exact),
       retried:count(.arms[$arm].retries>0),all_pass_steps:([.[].arms[$arm].pass_steps[]]|add)}))}]
}
