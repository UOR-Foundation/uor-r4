def view: {id,prompt,baseline:(.baseline|.passes|map(del(.first_role.slot_binding)))};
def check($condition;$why): if $condition then . else error($why) end;
. as [$current,$bound,$job,$home] |
($current|INDEX(.id)) as $c |
($bound|INDEX(.id)) as $b |
($job|INDEX(.id)) as $j |
($home|INDEX(.id)) as $h |
check(($c|keys)==($b|keys) and ($c|keys)==($j|keys) and ($c|keys)==($h|keys); "full native-state row census") |
[
  ($c|keys[]) as $id |
  $c[$id] as $current |
  $b[$id] as $bound |
  $bound.baseline.passes[0].first_role.slot_binding as $binding |
  (if $binding.fallback then $current elif $binding.effective_first=="job" then $j[$id]
   elif $binding.effective_first=="home" then $h[$id] else error("effective binding missing "+$id) end) as $complement |
  check(($bound|view)==($complement|view);
    "except treatment receipt, complete path equals chosen constant or baseline fallback: "+$id) |
  {id:$id,status:$binding.status,expected:$binding.effective_first,legacy:$binding.legacy_first,
   first_equal:(($bound|view)==($current|view))}
] |
{cases:length,
 outcomes:(group_by([.status,.expected,.legacy,.first_equal])|
   map({status:first.status,effective:first.expected,legacy:first.legacy,current_full_state_equal:first.first_equal,n:length}))}
