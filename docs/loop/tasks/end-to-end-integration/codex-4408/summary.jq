def n(key): map(select(.[key]==true))|length;
def summarize:
 {pairs:length,exact_both:n("both_exact_through_eos"),discriminating_both:n("both_discriminating_prefixes"),
  original_exact:n("original_exact"),swapped_exact:n("swapped_exact"),changed_emission:n("changed_emission")};
{schema,cap,projection_sha256,truth_sha256,
 arms:[.arms[]|. as $a|(.fact_pairs|map(.+{cohort:$a.rows[.ids[0]].cohort})) as $paired |
   {arm,receipt,by_cohort,paired:($paired|group_by(.cohort)|map({key:.[0].cohort,value:summarize})|from_entries),
    both_requested_slots:($paired|map(.+{passage:$a.rows[.ids[0]].passage})
      |group_by(.cohort,.passage,.family)|map(
        if length!=2 or (map(.slot)|unique|length)!=2 then error("expected both distinct slots") else
        {cohort:.[0].cohort,passage:.[0].passage,family:.[0].family,
         four_exact:all(.[];.both_exact_through_eos),four_discriminating:all(.[];.both_discriminating_prefixes)} end)
      |group_by(.cohort)|map({key:.[0].cohort,value:{groups:length,four_exact:n("four_exact"),four_discriminating:n("four_discriminating")}})|from_entries),
    fact_pairs:$paired,first_errors:[.rows[]|select(.cohort!="guard")|
      {id,cohort,passage,slot,family,facts,first_wrong:.measure.first_wrong,exact,
       movement:.measure.first_wrong_movement,distinguishing,follows_opposite_exactly}]}]}
