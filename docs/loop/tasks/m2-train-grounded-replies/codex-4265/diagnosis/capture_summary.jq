def n(test): map(select(test)) | length;
def histogram(transform): map(transform) | group_by(.) | map({value:.[0], count:length});
def distance($left; $right):
  if $left == null or $right == null then null
  else [range(0;32) as $i | ($left[$i] - $right[$i] | fabs)] | add end;

def paired($lane; $pair; $point):
  map(select(.[$pair] != null)) | group_by(.[$pair]) |
  map(select(length == 2) | if .[0][$lane][$point].expected == .[1][$lane][$point].expected
      then error("invalid frozen opposite pair") else . end |
    .[0] as $left | .[1] as $right |
    [$left[$lane][$point],$right[$lane][$point]] as $choices |
    {key_l1:distance($left.key;$right.key), key_same:($left.key != null and $left.key == $right.key),
     choices:$choices | map({expected,actual,target_reached,actual_reached}),
     exact_count:([$left[$lane].exact,$right[$lane].exact] | map(select(.)) | length)}) |
  {pairs:length, key_distance:histogram(.key_l1),
   separable_keys:n(.key_l1 > 0), collisions:n(.key_same),
   output_anti_pair:n(.choices[0].actual == .choices[1].expected and .choices[1].actual == .choices[0].expected and
                        ($point == "opening" or all(.choices[];.target_reached))),
   output_flip:n(.choices[0].actual != .choices[1].actual and
                  all(.choices[];.actual != "no_read" and .actual != "other") and
                  ($point == "opening" or all(.choices[];.actual_reached))),
   both_target_reached:(if $point == "opening" then null else n(all(.choices[];.target_reached)) end),
   same_choice_both_target_reached:(if $point == "opening" then null else
      n(all(.choices[];.target_reached) and .choices[0].actual == .choices[1].actual) end),
   both_correct:n(all(.choices[];.actual == .expected and ($point == "opening" or .target_reached))),
   exact_members:histogram(.exact_count)};

def lane_summary($lane):
  {issued:length, modes:histogram(.mode), second_turns:n(.second_turn_reached),
   opening_correct:n(.[$lane].opening | .actual == .expected),
   third_target_reached:n(.[$lane].third.target_reached),
   third_target_with_sources:n(.[$lane].third.target_reached_with_sources),
   third_target_choice: (map(select(.[$lane].third.target_reached)) |
      histogram(.[$lane].third | [.expected,.actual])),
   third_real_wrong_prefix: (map(select(.[$lane].third.actual_reached and (.[$lane].third.target_reached | not))) |
      histogram(.[$lane].third | [.expected,.actual])),
   third_unreached: n(.[$lane].third.actual_reached | not),
   third_false_token_credit_at_target: n(.[$lane].third | (.target_reached | not) and .target_offset_token_match),
   third_actual_boundary_shifted: n(.[$lane].third | .actual_reached and .actual_offset != .target_offset),
   third_false_credit_at_target: n(.[$lane].third |
      (.target_reached | not) and .at_target_offset == .expected),
   third_false_credit_at_target_in_wrong_prefix: n(.[$lane].third |
      .actual_reached and (.target_reached | not) and .at_target_offset == .expected),
   third_real_wrong_prefix_same_offset: n(.[$lane].third |
       .actual_reached and (.target_reached | not) and .target_offset == .actual_offset),
   third_verified_release: n(.[$lane].third.verified_release),
   third_correct:n(.[$lane].third.correct),
   exact:n(.[$lane].exact),
   first_loss:histogram(.[$lane].first_causal_error | [.boundary,.problem,.offset]),
   opening_pair:paired($lane;"role_pair";"opening"),
   third_pair:paired($lane;"pair";"third")};

add | group_by([.arm,.cohort]) |
map({arm:.[0].arm, cohort:.[0].cohort, first:lane_summary("first"), returned:lane_summary("returned"),
     by_wording:(group_by(.wording) | map({wording:.[0].wording, returned:lane_summary("returned"), by_instruction:
       (group_by([.requested_order,.horizon]) | map({order:.[0].requested_order, horizon:.[0].horizon,
        opening_neighbors:histogram(.returned.opening.neighbors),
        third_neighbors:histogram(.returned.third.neighbors),
        opening_selected_distances:histogram(.returned.opening.match_distance),
        third_selected_distances:histogram(.returned.third.match_distance),
        first:lane_summary("first"), returned:lane_summary("returned")}))}))})
