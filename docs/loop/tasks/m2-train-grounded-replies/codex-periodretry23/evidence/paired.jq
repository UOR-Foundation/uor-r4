[inputs|{key:(input_filename|split("/")|last|rtrimstr(".jsonl")),value:.}]|group_by(.key)|map({key:.[0].key,value:(map(.value)|INDEX(.id))})|from_entries as $sets |
def n(f): map(select(f))|length;
def compare($baseline;$arm):
 [$sets[$arm][] as $s | $sets[$baseline][$s.id] as $b |
 {previous:$b,actual:$s}]|
 {baseline:$baseline,arm:$arm,rows:length,
  first_recovered:n((.previous.passes[0].physical|not) and .actual.passes[0].physical),
  first_regressed:n(.previous.passes[0].physical and (.actual.passes[0].physical|not)),
  returned_recovered:n((.previous.passes[-1].physical|not) and .actual.passes[-1].physical),
  returned_regressed:n(.previous.passes[-1].physical and (.actual.passes[-1].physical|not)),
  retries_removed:n(.previous.retry and (.actual.retry|not)),
  needed_retries_removed:n(.previous.retry and (.previous.passes[0].physical|not) and .previous.passes[-1].physical and (.actual.retry|not)),
  redundant_retries_removed:n(.previous.retry and .previous.passes[0].physical and (.actual.retry|not)),
  retries_added:n((.previous.retry|not) and .actual.retry)};
[compare("native";"job"),compare("native";"gated"),compare("native-wrong";"job-wrong"),
 compare("native-wrong";"gated-wrong"),compare("native";"gated-home-rival"),compare("job-wrong";"gated-wrong")]
