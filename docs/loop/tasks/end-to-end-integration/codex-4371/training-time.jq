# Run with jq -es --arg arm zero|paired -f training-time.jq stderr.
def demand($ok; $message): if $ok then . else error($message) end;
def duration:
  sort | {sum_ms:add,median_ms:.[length/2 | floor],min_ms:first,max_ms:last};
map(select(.protocol == "uor-matched-human-train-frontier/1" and .values.arm == $arm))
| group_by(.values.index) | sort_by(.[0].values.index)
| demand(length == 89; "89 complete training updates required")
| to_entries | map(.key as $k | .value |
  demand(map(.stage) == ["step_start","prepass","paired_guard","committed"]; "missing or repeated training event") |
  map(.values) as [$s,$p,$g,$c] |
  demand(all(.[]; .values.index == ($k+1) and .values.pair == $s.pair)
         and $s.step==3334+$k and $c.step==$s.step
         and $p.elapsed_ms<=$g.elapsed_ms and $g.elapsed_ms<=$c.step_wall_ms;
         "events differ or clocks out of order") |
  {prepass:$p.elapsed_ms, paired_backward_and_checks:($g.elapsed_ms-$p.elapsed_ms),
   update_and_receipt:($c.step_wall_ms-$g.elapsed_ms),total:$c.step_wall_ms,
   elapsed:$c.total_wall_ms,labels:$s.labels,transitions:($s.row_lengths|add-2)})
| demand((map(.transitions)|add)==177717 and (map(.labels)|add)==5900; "training exposure differs")
| last.elapsed as $elapsed |
  {schema:"uor-matched-human-training-wall-time/1",arm:$arm,updates:length,
   full_fit_wall_ms:$elapsed,
   prepass:(map(.prepass)|duration),
   paired_backward_and_checks:(map(.paired_backward_and_checks)|duration),
   update_and_receipt:(map(.update_and_receipt)|duration),
   per_step:(map(.total)|duration),
   causal_transitions_per_second:(177717000/$elapsed),
   supervised_ids_per_second:(5900000/$elapsed)}
