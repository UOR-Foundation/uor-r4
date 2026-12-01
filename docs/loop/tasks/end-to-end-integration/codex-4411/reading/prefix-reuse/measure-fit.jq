# Usage: jq -Rs --arg arm NAME --slurpfile tape TAPE.jsonl --slurpfile steps STEPS.jsonl -f measure-fit.jq SAMPLES.csv
def need($ok;$message): if $ok then . else error($message) end;
def median: sort | length as $n | (.[(($n-1)/2|floor)] + .[($n/2|floor)])/2;
split("\n") | map(select(length>0)) |
need(.[0]=="utc,driver_pid,arm,completed_steps,gpu_utilization_percent,device_used_MiB,power_W";"unknown sampler") |
.[1:] | map(split(",") | map(gsub("^ +| +$";"")) | select(.[2]==$arm) |
  {time:(.[0]|fromdateiso8601),pid:.[1],step:(.[3]|tonumber),util:(.[4]|tonumber),
   used:(.[5]|tonumber),power:(.[6]|tonumber)} | select(.step>0 and .step<768)) as $s |
need(($s|length)>=2 and ([$s[].pid]|unique)==["843146"] and ($steps|length)==768
  and ($tape|length)==24 and all($s[];.power>0 and .used>0);"missing samples or scheduled steps") |
($tape|INDEX(.group_id)) as $g | $s[0].step as $lo | $s[-1].step as $hi |
($steps[$lo:$hi] | to_entries | map(.key as $i|.value as $step|$g[$step.group] as $article|
   need($step.step==($lo+1+$i) and ($article.lanes|length)==4 and
        $step.supervised_ids==([$article.lanes[].response_mask|add]|add);"bad step join") |
   {inputs:([$article.lanes[].input_ids|length-1]|add), targets:$step.supervised_ids})) as $work |
[range(1; ($s|length)) as $i|$s[$i-1] as $a|$s[$i] as $b|($b.time-$a.time) as $dt|
 need($dt>=1 and $dt<=45 and $b.step>$a.step;"irregular or missing observed fit interval") |
 $dt*($a.power+$b.power)/2] as $joules |
($s[-1].time-$s[0].time) as $seconds |
{arm:$arm,first_observed_completed_step:$lo,last_observed_completed_step:$hi,
 elapsed_seconds:$seconds,samples:($s|length),completed_updates:($hi-$lo),
 causal_lane_transitions:([$work[].inputs]|add),supervised_original_ids:([$work[].targets]|add),
 lane_transitions_per_second:(([$work[].inputs]|add)/$seconds),
 supervised_original_ids_per_second:(([$work[].targets]|add)/$seconds),
 sampled_board_W_min:([$s[].power]|min),sampled_board_W_max:([$s[].power]|max),
 sampled_board_W_time_weighted:($joules|add/$seconds),
 approximate_board_Wh_in_measured_interval:($joules|add/3600),
 max_sampled_device_used_MiB:([$s[].used]|max),
 median_sampled_gpu_utilization_percent:([$s[].util]|median)}
