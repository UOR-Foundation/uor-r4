def count_true(key): map(select(.[key] == true)) | length;
def pair_summary:
  {pairs:length,
   both_exact_through_eos:count_true("both_exact_through_eos"),
   both_correct_through_distinguishing_token:count_true("both_discriminating_prefixes"),
   changed_emission:count_true("changed_emission")};
{schema,cap,projection_sha256,truth_sha256,
 arms:[.arms[]|{arm,receipt,by_cohort,
   fixed_question_reversals:{
     held:([.fact_pairs[]|select(.family!="canonical")]|pair_summary),
     canonical:([.fact_pairs[]|select(.family=="canonical")]|pair_summary)},
   fact_pairs,first_errors:[.rows[]|select(.cohort!="guard")|
     {id,cohort,slot,family,facts,first_wrong:.measure.first_wrong,
      movement:.measure.first_wrong_movement,
      distinguishing,exact, follows_opposite_exactly}]}]}
