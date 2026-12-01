# Descriptive TRAIN comparison, given already measured and independently graded picks.
($q|INDEX(.case_id)) as $queries
| ($truth|INDEX(.case_id)) as $gold
| ($pred|group_by(.arm)|map({key:.[0].arm,value:INDEX(.case_id)})|from_entries) as $heads
| ($heads.frozen|keys) as $ids
| if ($q|length)!=287 or ($queries|length)!=287 or ($queries|keys)!=$ids then error("missing or duplicate query") else . end
| {question_swap_pairs:($pairs|length), distinct_raw_question_carries:([$pairs[] | .case_ids as [$a,$b] |
      select($queries[$a].carry!=$queries[$b].carry)]|length),
   trained_vs_frozen:[["aligned","exchanged"][] as $name | [$ids[] as $id |
       $heads.frozen[$id].selected.prefix_index as $old | $heads[$name][$id].selected.prefix_index as $new |
       $gold[$id].source.copy_tokens.start as $target |
       {changed:($old!=$new),recovered:($old!=$target and $new==$target),lost:($old==$target and $new!=$target)} ] as $r |
       {arm:$name,changed:([$r[]|select(.changed)]|length),recovered:([$r[]|select(.recovered)]|length),
        lost:([$r[]|select(.lost)]|length)}]}
