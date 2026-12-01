# jq -n -e --slurpfile aligned aligned.jsonl --slurpfile exchanged exchanged.jsonl \
#   --slurpfile projection projection.json --slurpfile truth truth.json -f verify-train.jq
def assert(test; description):
  if test then . else error(description) end;

def lane($row; $prompt; $target):
  .id == $row.id
  and .input_ids == ($prompt.prefix + $target)
  and (.response_mask | length) == (.input_ids | length)
  and .response_mask == ([
    range(0; $prompt.prefix | length) | 0
  ] + [
    range(0; $target | length) | 1
  ])
  and (.input_ids | length) <= 2048
  and (($prompt.prefix | length) + 32) <= 2048
  and ($target | last) == 1;

def supervised_ids:
  [.lanes[] | . as $lane | range(0; .input_ids | length) | select($lane.response_mask[.] == 1) | $lane.input_ids[.]] | sort;

null
| $truth[0].rows as $labels
| $projection[0].rows as $prompts
| assert(($aligned | length) == 24 and ($exchanged | length) == 24
    and ($labels | length) == 96 and ($prompts | length) == 96;
    "wrong matched TRAIN roster")
| assert(all(range(0;24); . as $i
    | $aligned[$i] as $a
    | $exchanged[$i] as $b
    | ($a.lanes | length) == 4 and ($b.lanes | length) == 4
    and $a.group_id == $b.group_id
    and ($a | supervised_ids) == ($b | supervised_ids)
    and ($a | supervised_ids | map(select(.==1)) | length) == 4
    and all(range(0;4); . as $j
      | ($i * 4 + $j) as $row
      | ($i * 4 + (([1,0,3,2])[$j])) as $other
      | $labels[$row] as $label
      | $prompts[$row] as $prompt
      | $label.group_id == $a.group_id
      and $label.slot == ($j%2) and $label.version == ($j/2 | floor)
      and ($a.lanes[$j] | lane($label;$prompt;$label.target))
      and ($b.lanes[$j] | lane($label;$prompt;$labels[$other].target))));
    "prompt, target exchange, supervision or per-group exposure differs")
| {
    groups:($aligned|length),
    lanes:($labels|length),
    supervised_original_ids:([$aligned[] | supervised_ids | length]|add),
    natural_eos:([$aligned[] | supervised_ids | map(select(.==1)) | length]|add),
    same_prompt_identities_and_exact_complete_target_exchange:true
  }
