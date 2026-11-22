def pass:
  {exact,eos,has_target,no_wrong,terminal,retry_causes};
def arms:
  with_entries(.value |= {rows,first:(.first|pass),retained:(.retained|pass),
    discarded:(.discarded|pass),additional_attempts:(.additional_attempts|pass),
    gained_first,lost_first,gained_retained,lost_retained});
def tally:
  {all:(.all|arms),pairs,
   by_ending:[.by_ending[]|{ending,arms:(.arms|arms),pairs}]};
def selection:
  if .==null then null else
    {index,expected,actual,source:.decision.step.source,action:.decision.step.action}
  end;
def first:
  {terminal,discarded,first_wrong:(.first_wrong|selection),job_copy,
    retry_cause:(.retry_cause|if .==null then null else {index,form,failure:.dependency.failure,action:.decision.action} end)};
. as $counts |
($witnesses[0].matched |
  map(select(.example.ending=="job" and .example.persistent[0].job_copy.arm_index!=null)) |
  group_by([.example.intent,.example.persistent[0].job_copy.release.source]) |
  map(.[0].example | {id,intent,ending,
    baseline_first:(.advance[0]|first),
    persistent_first:(.persistent[0]|first),
    persistent_retained:(.persistent[-1]|first)})) as $witness |
{matched:($counts.matched|tally),crossed:($counts.crossed|tally),witnesses:$witness}
