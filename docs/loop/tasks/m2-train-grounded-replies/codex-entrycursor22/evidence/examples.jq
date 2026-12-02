($m[0]|INDEX(.id)) as $facts|
def brief:
 {terminal,exact,is_source,entry,source_start,source_period,copy_mode,arm_index,
  source_chain:[.reads[]|[.index,.source,.emitted,.action]],release,next,first_wrong,first_unresolved:.unresolved[0]};
sort_by(.pair,.intent)|group_by([.ending,.intent,.baseline[-1].exact,.direct[-1].exact])|
map(first|{id,pair,intent,ending,wording,job:$facts[.id].job_value,home:$facts[.id].home_value,
  baseline_first:(.baseline[0]|brief),baseline_returned:(.baseline[-1]|brief),
  direct_first:(.direct[0]|brief),direct_returned:(.direct[-1]|brief)})
