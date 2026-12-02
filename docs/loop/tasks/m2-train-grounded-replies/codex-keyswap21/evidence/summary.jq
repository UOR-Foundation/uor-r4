def counts: group_by(.)|map({value:.[0],n:length});
def pass_counts:
  {reached:(map(select(.boundary!=null))|length),emitted_you:(map(select(.boundary.actual==617))|length),
   original_you:(map(select(.boundary.exact_source))|length),exact:(map(select(.exact))|length),
   wrong:(map(.wrong|select(.!=null)|{expected,actual,from_job_end})|counts),
   offsets:(map(.wrong.offset|select(.!=null))|counts),
   after_release:(map(.boundary|{token:.actual,original:.exact_source,forms:.form,probes,occupied})|counts)};
def score:
  {rows:length,retries:(map(select(.retry))|length),first:(map(.passes[0])|pass_counts),
   returned:(map(.passes[-1])|pass_counts),
   stops:(map(select(.intent=="stop" and .passes[-1].exact))|length),
   continues:(map(select(.intent=="continue" and .passes[-1].exact))|length),
   exact_pairs:(group_by(.pair)|map(select(length==2 and all(.[];.passes[-1].exact)))|length)};
{total:score,by_wording:(group_by(.wording)|map({wording:.[0].wording}+score))}
