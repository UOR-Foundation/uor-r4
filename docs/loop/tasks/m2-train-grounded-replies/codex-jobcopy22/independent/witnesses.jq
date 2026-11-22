def view:
  {terminal,retry_cause,discarded,first_wrong,
   target,next_advance,job_copy:(if .job_copy==null then null else {arm_index:.job_copy.arm_index,reads:.job_copy.reads,
     release:.job_copy.release, next_lookup:(.job_copy.next_lookup|if .==null then null else
       {index,action,incoming_cursor,lookup_cursor,entry,source,emitted,stock_source,stock_token} end),
     next_exhaustion:.job_copy.next_exhaustion} end)};
def signature:
  [.ending,.intent,.eligible[0],.advance[0].first_wrong.index,.persistent[0].first_wrong.index,
   .persistent[0].job_copy.period_source,.persistent[0].next_release.source_role,
   .persistent[0].job_copy.next_lookup.emitted,.persistent[0].terminal,
   .persistent[-1].first_wrong.index,.persistent[-1].terminal];
def examples:
  group_by(signature) |
  map({rows:length, example:(.[0]|{id,intent,ending,roles,
    advance:(.advance|map(view)),persistent:(.persistent|map(view))})});
{matched:([.[0][]|select(.intent=="stop")]+[.[1][]|select(.intent=="continue")]|examples),
 crossed:([.[0][]|select(.intent=="continue")]+[.[1][]|select(.intent=="stop")]|examples)}
