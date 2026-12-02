def count(test): map(select(test))|length;
def score:
  {attempts:length, exact:count(.exact),
   exact_physical:count(.exact and all(.sentences[];.physical)),
   two_physical:count(.first_two_physical), third_job_text:count(.third_job.text),
   third_job_physical:count(.third_job.physical),
   third_job_full_address:count(.third_job.original_job_relation),
   terminal_matches:count(.terminal_matches), opportunities:count(.pending.opportunity!=null),
   statuses:(map(.pending.status // "unavailable")|group_by(.)|map([.[0],length])),
   after_second:(map(select(.first_two_physical)|.second_release|{emitted,action,form,entry})|
     group_by(.)|map({step:.[0],rows:length})),
   terminal_lookups:(map(select(.bank!=null)|.bank|{preceding_sentence,instruction,emission:.emission.emitted})|
     group_by(.)|map({lookup:.[0],rows:length})),
   wrong:(map(select(.wrong!=null)|{offset:.wrong[0],expected:.wrong[1],actual:.wrong[2],source:.wrong_step.source})|
     group_by([.offset,.expected,.actual])|map({first:.[0],rows:length}))};
def pairs($arm;$key): group_by(.[$key]) |
  {total:length,initial_exact:count(all(.[];.arms[$arm].phases[0].exact)),
   returned_exact:count(all(.[];.arms[$arm].phases[-1].exact))};

. as $rows |
{rows:length,ordinary_exact:count(.ordinary_exact),
 fixed_contrasts:{initial:count(.contrasts.initial_reply),returned:count(.contrasts.returned_reply),
   different_retry:count(.contrasts.actual_retry_pattern),
   initial_shared_prefix:count(.contrasts.initial_shared_prefix),
   returned_shared_prefix:count(.contrasts.returned_shared_prefix),
   inferred_matches_none:count(.contrasts.inferred_as_none),
   inferred_matches_job:count(.contrasts.inferred_as_job)},
 inference:($rows|group_by([.repeat_wording,.owed,.arms.inferred.phases[0].pending.bit,
     .arms.inferred.phases[0].pending.inference.status])|
   map({wording:.[0].repeat_wording,owed:.[0].owed,
     bit:.[0].arms.inferred.phases[0].pending.bit,
     status:.[0].arms.inferred.phases[0].pending.inference.status,rows:length})),
 arms:[
   ["baseline","none","job","correct","swapped","inferred"][] as $arm |
   {arm:$arm,retries:($rows|count(.arms[$arm].retry)),
    pairs:{order:($rows|pairs($arm;"order_pair")),
      repeat:($rows|pairs($arm;"repeat_pair")),terminal:($rows|pairs($arm;"terminal_pair"))},
    initial:($rows|map(.arms[$arm].phases[0])|score),
    returned:($rows|map(.arms[$arm].phases[-1])|score),
    cells:($rows|group_by([.order,.owed,.terminal_action])|map({
      order:.[0].order,owed:.[0].owed,terminal_action:.[0].terminal_action,rows:length,
      retries:count(.arms[$arm].retry),initial:(map(.arms[$arm].phases[0])|score),
      returned:(map(.arms[$arm].phases[-1])|score)})),
    wording_cells:($rows|group_by([.wording,.repeat_wording,.ending,.order,.owed,.terminal_action])|
      map({cell:(.[0]|{wording,repeat_wording,ending,order,owed,terminal_action}),rows:length,
        retries:count(.arms[$arm].retry),
        initial_exact:count(.arms[$arm].phases[0].exact),returned_exact:count(.arms[$arm].phases[-1].exact),
        returned_third_job:count(.arms[$arm].phases[-1].third_job.physical),
        returned_opportunity:count(.arms[$arm].phases[-1].pending.opportunity!=null)}))}
 ]}
