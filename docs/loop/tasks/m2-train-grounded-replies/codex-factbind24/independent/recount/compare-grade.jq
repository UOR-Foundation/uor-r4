# Cross-check the independent raw reconstruction against the final production aggregates.
.all as $a|$grade[0].overall as $g |
[[$a.attempted,$g.attempted],[$a.reached,$g.reached],[$a.asked_present,$g.present],[$a.asked_missing,$g.missing],
 [$a.literal,$g.literal],[$a.original_source_eos,$g.exact],[$a.alternate_source_eos,$g.exact_opposite],
 [$a.initial_source_eos,$g.first_pass_exact],[$a.both_original_pairs,$g.both_present_pairs.exact],
 [$a.returned_eos,$g.eos],[$a.retries,$g.retries],[$a.emitted_steps_all_attempts,$g.steps],
 [$a.correct_role,$g.correct_role],[$a.wrong_role,$g.wrong_role],[$a.no_role,$g.no_role],
 [$a.correct_binding_on_present,$g.correct_role_span],[$a.correct_binding_writer_failed,$g.exact_role_span_writer_wrong],
 [$a.abstained,$g.abstained],[$a.answerable_abstain,$g.answerable_abstentions],
 [$a.missing_abstain,$g.missing_withheld],[$a.missing_abstain_confirmed,$g.missing_withheld_correct_role],
 [$a.missing_emitted,$g.missing_answered]] |
if all(.[];.[0]==.[1]) then {matched:length} else error("disagreement: "+(map(select(.[0]!=.[1]))|tojson)) end
