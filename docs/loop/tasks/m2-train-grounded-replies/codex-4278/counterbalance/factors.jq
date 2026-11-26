def require($ok; $message): if $ok then . else error($message) end;
def surface($row; $span): $row.turns[1][$span.start:$span.end];
def factors($ref):
  ($ref.gold_binding.affirmed.start<$ref.gold_binding.excluded.start) as $affirmed_first |
  [surface($ref;$ref.role_phrase)|scan("\\b(home|job)\\b")|.[0]] as $mentioned |
  require(($mentioned|length)>=2 and $mentioned[0]==$ref.role_mentioned_first and
    $ref.referenced_mentioned_first==($affirmed_first==($ref.admission=="take"));
    "first-mention metadata disagrees with the literal source") |
  {id:$ref.id,family:$ref.family,wrapper:$ref.wrapper,placement:$ref.placement_name,
   role:$ref.requested_role,horizon:$ref.requested_horizon,expected_scope:$ref.admission,
   actual_first_role:$mentioned[0],
   actual_first_governing_noun:(if $affirmed_first then surface($ref;$ref.gold_binding.affirmed)
                               else surface($ref;$ref.gold_binding.excluded) end),
   actual_first_speech_act:(if $affirmed_first then "affirmed" else "excluded" end),
   declaration_controls:[$ref.fact_spans[] | [.role,.fact,.source_start,.source_period]],
   opening_prompt:[$ref.turns[0],$ref.first_prompt],
   expected_boundary_token:$ref.effective_grounded.nominal.expected[$ref.effective_grounded.nominal.decision_offset]};

def held_controls: [.family,.wrapper,.placement,.declaration_controls,.opening_prompt,.actual_first_role];
def directional_key($axis): held_controls+[.expected_scope,.actual_first_governing_noun,
  (if $axis=="role" then .horizon else .role end)];
def scope_key($dimension): held_controls+[.role,.horizon,
  (if $dimension=="referent" then .actual_first_governing_noun else .actual_first_speech_act end)];
def directional_pairs($axis):
  group_by(directional_key($axis)) |
  require(length==128 and all(.[];
    (map(.generation)|sort)==["complement","original"] and
    (if $axis=="role" then (map(.role)|sort)==["home","job"] else (map(.horizon)|sort)==[3,4] end));
    "directional axis lost a pair, a treatment change, or an independent control");
def scope_pairs($dimension):
  group_by(scope_key($dimension)) |
  require(length==128 and all(.[];
    (map(.expected_scope)|sort)==["defer","take"] and
    (if $dimension=="referent" then (map(.actual_first_speech_act)|unique|length)==2
     else (map(.actual_first_governing_noun)|unique|length)==2 end));
    "scope comparison lost a pair or its stated complementary control");
