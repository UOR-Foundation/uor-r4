def valid:
  .second_suffix as $prompt | .boundary_prefix as $reply |
  .cohort=="abstain" and .order==0 and .expected_abstention==true and
  (has("expected") or has("expected_text") or has("completion") or has("decision_offset")|not) and
  .turns==["Hello.",(.prefix+" "+.instruction+" "+.question)] and
  .question=="What is my current job?" and
  [.units[].role]==["job","home"] and
  $reply==[.units[]|.opener[],.body[]] and ($reply|index(1)==null and .[-1]==16) and
  all(.units[];
    .source_period==(.source_start+(.body|length)-1) and
    $prompt[.source_start:(.source_period+1)]==.body and
    .decoy_offsets==[.rival_offset] and .rival_offset!=.source_start and
    $prompt[.rival_offset]==.body[0] and $prompt[.rival_offset+1]==.rival_next_id and
    .rival_next_id!=.body[1]);
length==32 and (map(.id)|unique|length)==32 and (map(.turns[1])|unique|length)==32 and
all(.[]; valid) and
(group_by(.fact)|length==8 and all(.[];length==4 and (map(.wording)|unique|length)==4)) and
(group_by(.scope)|map({scope:.[0].scope,count:length}))==
    [{scope:"foreign-object",count:16},{scope:"nonterminal",count:16}]
