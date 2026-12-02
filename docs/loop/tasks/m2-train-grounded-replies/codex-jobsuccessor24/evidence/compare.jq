def count(f): map(select(f))|length;
def sound($ok;$msg): if $ok then . else error($msg) end;
def bare: del(.passes[].job_successor_receipt);
($predecessor[0].rows|INDEX(.id)) as $old | ($auth[0].rows|INDEX(.id)) as $a |
($wrong[0].rows|INDEX(.id)) as $w | ($ref[0].rows|INDEX(.id)) as $rs |
sound((.rows|map(.id)|sort)==($old|keys) and ($old|keys)==($a|keys) and ($a|keys)==($w|keys);
    "control row set differs") |
[.rows[] | . as $n | $a[.id] as $true | $w[.id] as $false | $rs[.id] as $r | ($r.home_period+2) as $i |
 sound((bare)==$old[.id]; "native changed a predecessor field "+.id) |
 sound(all([$true,$false][]; .passes[0].steps[:$i]==$n.passes[0].steps[:$i] and
   .passes[0].job_opener_receipt==$n.passes[0].job_opener_receipt);
   "first copies or fixed opener differ "+.id) |
 sound($r.pending!="stop" or all([$true,$false][]; bare==($n|bare));"changed stop "+.id) |
 {id,pair:$r.pair,action:$r.pending,opener:$n.passes[0].job_opener_receipt.status,
  same_first_tokens:($true.passes[0].reply==$false.passes[0].reply),
  both_emit_job:($true.passes[0].steps[$i].emitted==1541 and $false.passes[0].steps[$i].emitted==1541),
  different_job_address:($true.passes[0].steps[$i].source!=$false.passes[0].steps[$i].source),
  both_fallback:([$true,$false]|all(.passes|length==2)),
  same_fallback:(if ([$true,$false]|all(.passes|length==2)) then
    ($true.passes[-1]|del(.job_successor_receipt))==($false.passes[-1]|del(.job_successor_receipt))
    else null end)}] |
 {reached:length,stops:count(.action=="stop"),repeats:count(.action=="job"),
  repeat_contrast:(map(select(.action=="job"))|{fixed_opener:count(.opener=="selected"),
   both_emit_job:count(.both_emit_job),distinct_job_addresses:count(.both_emit_job and .different_job_address),
   same_first_tokens:count(.same_first_tokens),both_fallback:count(.both_fallback),same_fallback:count(.same_fallback)})}
