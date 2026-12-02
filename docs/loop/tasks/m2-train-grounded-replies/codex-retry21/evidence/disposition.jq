# Compare actual retained replies to their own unchanged first pass. The three states
# are always executed. Only the grader joins request intent with the supplied state.
($g[0].rows|INDEX(.id)) as $gold | ($sel[0]|INDEX(.id)) as $other |
[.[] as $p | $gold[$p.id] as $r |
 ["baseline","correct","swapped"][] as $arm |
 (if $arm=="baseline" then "baseline" else $r[$arm+"_state"] end) as $key |
 $p[$key] as $b | $other[$p.id][$key] as $s | $s.passes[0] as $f |
 if $b.passes[0].reply!=$f.reply or $b.passes[0].steps!=$f.steps then error("changed first pass") else . end |
 {id:$p.id,pair_id:$r.pair_id,wording:$r.wording,intent:$r.intent,arm:$arm,state:$key,
  blanket_retry:$b.empty_read_retry,selective_retry:$s.empty_read_retry,
  first_pass_exact:($f.reply==$r.gold),blanket_exact:($b.reply==$r.gold),selective_exact:($s.reply==$r.gold),
  events:($f.miss_events|length),witnesses:([$f.miss_events[].resolution]|group_by(.)|map({key:.[0],value:length})|from_entries)}] |
{rows:.,classes:(group_by([.arm,.intent,.wording])|map({arm:.[0].arm,intent:.[0].intent,wording:.[0].wording,
  n:length,blanket_retry:(map(select(.blanket_retry))|length),selective_retry:(map(select(.selective_retry))|length),
  first_pass_exact:(map(select(.first_pass_exact))|length),
  exact_first_lost_by_selective:(map(select(.first_pass_exact and (.selective_exact|not)))|length),
  exact_saved_by_selective_retry:(map(select((.first_pass_exact|not) and .selective_exact))|length)}))}
