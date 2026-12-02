def freq(f): map(f)|group_by(.)|map({value:.[0],n:length});
def count_if(f): map(select(f))|length;
def first_errors:freq([.returned.offset,.returned.wanted,.returned.got]);
def stats:
 {n:length,anchored:count_if(.anchor!=null),discarded:count_if(.discarded),exact_first:count_if(.exact_first),exact_returned:count_if(.exact_returned),
  through_text_first:count_if(.through_text_first),through_text_returned:count_if(.through_text_returned),
  returned:first_errors, terminal:freq(.terminal), among_anchored:([.[]|select(.anchor!=null)]|{
   n:length,aliases:count_if(.aliases|length>0),fully_sourced:count_if(.sourced_through_repeated_period),discarded:count_if(.discarded),first_wrong:freq([.first_pass.offset,.first_pass.wanted,.first_pass.got]),
   returned:first_errors,remaining_misses:freq(.unresolved_first|length),target_resolutions:freq(.target_events|map(.resolution)),target_certificates:freq(.target_events|map(.certificate.outcome))})};
group_by(.intent)|map({key:.[0].intent,value:stats})|from_entries
