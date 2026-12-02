def count(f): map(select(f)) | length;
def histogram: group_by(.) | map({value:first,n:length});
def arms: ["baseline","scope","job","both","correct","swapped","force_true","force_false"];
def score($arm;$i):
  {n:length,
   retried:count((.arms[$arm]|length)==2),
   recognized:count(.arms[$arm][$i].pending.reader_inference.bit != null),
   recognized_correct:count(.arms[$arm][$i].pending.reader_inference.bit == .owed),
   fallback_correct:count(.arms[$arm][$i].pending.reader_inference != null and
     .arms[$arm][$i].pending.reader_inference.bit == null and .arms[$arm][$i].branch_ok),
   gate:count(.arms[$arm][$i].pending.opportunity!=null),
   branch:count(.arms[$arm][$i].branch_ok),
   opener:count(.arms[$arm][$i].opener_ok),
   physical_two:count(.arms[$arm][$i].first_two),
   eos:count(.arms[$arm][$i].terminal=="eos"),
   exact:count(.arms[$arm][$i].exact),
   physical:count(.arms[$arm][$i].exact_physical),
   gains:count((.arms.baseline[$i].exact_physical|not) and .arms[$arm][$i].exact_physical),
   losses:count(.arms.baseline[$i].exact_physical and (.arms[$arm][$i].exact_physical|not)),
   outcomes:([.[].arms[$arm][$i] | [.pending.reader_inference.status,.pending.reader_inference.bit,.pending.opportunity.branch,.terminal,.wrong]] | histogram) };
def scores($i): [arms[] as $arm | {arm:$arm} + score($arm;$i)];
def pairs($key;$phase):
  group_by(.[$key]) |
  map(select(length>1)) |
  . as $groups |
  [arms[] as $arm | {arm:$arm,n:($groups|length),
    all_recognized:count(all(.[];.arms[$arm][$phase].pending.reader_inference.bit == .owed)),
    all_branch:count(all(.[];.arms[$arm][$phase].branch_ok)),
    all_physical:count(all(.[];.arms[$arm][$phase].exact_physical)),
    any_physical:count(any(.[];.arms[$arm][$phase].exact_physical)),
    gain_pairs:count(any(.[]; .arms.baseline[$phase].exact_physical|not) and
      all(.[]; .arms[$arm][$phase].exact_physical)),
    loss_pairs:count(all(.[]; .arms.baseline[$phase].exact_physical) and
      any(.[]; .arms[$arm][$phase].exact_physical|not))}];
def decision_pattern($phase):
  . as $row | ["baseline","scope","job","both"] |
  map(. as $arm | {
    read:($row.arms[$arm][$phase].pending.reader_inference.bit == $row.owed),
    physical:$row.arms[$arm][$phase].exact_physical,
    branch:$row.arms[$arm][$phase].branch_ok
  });
def phase($i):
  {overall:scores($i),
   factorial:[group_by([.scope_wording,.job_wording,.location])[] |
     {scope:first.scope_wording,job:first.job_wording,location:first.location,cases:length,
      outcome_patterns:(map(decision_pattern($i)) | histogram),results:scores($i)}],
   intent_pairs:pairs("repeat_pair";$i), scope_pairs:pairs("scope_pair";$i),
   job_pairs:pairs("job_pair";$i), location_pairs:pairs("location_pair";$i),
   factor_blocks:pairs("factor_block";$i)};
{cases:length, initial:phase(0), returned:phase(-1)}
