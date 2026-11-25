# Read the frozen signed recovered control directly from its raw integer traces.
# Pass --slurpfile raw anchor.recovered/fresh.raw/rows.jsonl and the fresh references.
def tally(f): map(select(f)) | length;
($raw|INDEX(.id)) as $records |
["first","retry"] | map(. as $phase |
  [$refs[0][] as $ref | $records[$ref.id].record.turns[1] as $turn |
    $turn.question_reader_trace[$phase] as $steps |
    ($ref.units[2].output_start+3) as $job |
    $steps[$job] as $entry | $entry.home_entry as $e |
    ($turn.prompt_ids+[$steps[:$job][].words[22]]) as $tape |
    $ref.decision_offset as $boundary |
    {wanted:$ref.completion,
     generated_job_proposal:($e.candidate==$e.proposed and
       $e.proposed.source>=($turn.prompt_ids|length) and
       $tape[$e.proposed.source]==$e.proposed.token and $tape[$e.expected]==$e.proposed.token),
     job_refusal:($e.decision=="refused" and $e.reason=="address_mismatch"),
     job_literal:($entry.words[16]==0 and $entry.words[21]==4294967295 and
       $entry.effective_read.source==null and $entry.words[22]==$e.proposed.token),
     opening:[$steps[$boundary:$boundary+3][]|.words[22]],
     opening_sources:[$steps[$boundary:$boundary+3][]|.words[21]],
     opening_tags:[$steps[$boundary:$boundary+3][]|.words[16]],
     lead:$steps[$boundary].words[22]}] as $cases |
  ($cases|map(select(.wanted=="home"))) as $homes |
  {phase:$phase,issued:($cases|length),generated_same_id_job_proposed:($cases|tally(.generated_job_proposal)),
   original_address_mismatch:($cases|tally(.job_refusal)),selected_literal_job_entry:($cases|tally(.job_literal)),
   requested_fourth:($homes|length),spelled_home_opening:($homes|tally(.opening==[617,2097,315])),
   emitted_you_with_source:($homes|tally(.lead==617 and .opening_sources[0]!=4294967295)),
   emitted_you_without_source:($homes|tally(.lead==617 and .opening_sources[0]==4294967295)),
   spelled_opening_all_three_literals:($homes|tally(.opening==[617,2097,315] and .opening_tags==[0,0,0])),
   spelled_opening_all_three_sourceless:($homes|tally(.opening==[617,2097,315] and
       .opening_sources==[4294967295,4294967295,4294967295]))})
