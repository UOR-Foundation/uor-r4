def count(pred): map(select(pred))|length;
def freq(value): group_by(value)|map({key:(.[0]|value|tostring),value:length})|from_entries;
def role($name): (.first_id_rivals[$name] // 0);
def rivals($name): {
  nonempty_rows:count(role($name)>0), total:(map(role($name))|add),
  min:(map(role($name))|min), max:(map(role($name))|max)
};
def candidate_summary: map(.candidate_occurrences)|{min:min,max:max,total:add};
if length!=178 or map(.id)!=[range(1;179)]
  or any(group_by(.pair)[]; length!=2 or (map(.side)|sort)!=["A","B"])
then error("invalid 178-side paired inventory") else . end |
{
  schema:"uor-r4.4382-original-address-inventory/1",
  rows:length, pairs:(group_by(.pair)|length),
  candidate_occurrences:candidate_summary,
  representation_classes:freq(.class),
  authorized_passage_turn_whole_cover:count(.whole_cover_authorized_turn),
  current_window_whole_cover:count(.whole_cover_current_window),
  direct_copy_current_window:count(.direct_copy_current_window),
  direct_copy_window_disagrees_with_byte_cover:
    count(.class=="direct" and .direct_copy_current_window!=.whole_cover_current_window),
  authorized_candidate_occurrences:(map(.authorized_candidate_occurrences)|{min:min,max:max,total:add}),
  no_authorized_candidate_rows:count(.authorized_candidate_occurrences==0),
  current_window_pairs_both_whole:(group_by(.pair)|count(all(.[];.whole_cover_current_window))),
  direct_pairs_both:(group_by(.pair)|count(all(.[];.class=="direct"))),
  distinct_final_question_pairs:(group_by(.pair)|count(.[0].final_question_sha256!=.[1].final_question_sha256)),
  same_first_user_content_pairs:(group_by(.pair)|count(.[0].first_user_sha256==.[1].first_user_sha256)),
  identical_prior_roles_pairs:(group_by(.pair)|count(.[0].prior_roles_sha256==.[1].prior_roles_sha256)),
  same_history_distinct_question_any_rows:
    (group_by(.prior_roles_sha256)|count(([.[].final_question_sha256]|unique|length)>1)),
  rows_with_no_same_first_id_rival:count((role("same_turn")+role("earlier_user")+role("earlier_assistant")+role("final_question"))==0),
  same_first_id_rivals:({
    same_passage_bearing_turn:rivals("same_turn"),
    earlier_user:rivals("earlier_user"), earlier_assistant:rivals("earlier_assistant"),
    final_question:rivals("final_question"), current_window:rivals("current_window"),
    same_reply_ids_other_address:rivals("same_reply_ids_other_address"),
    different_continuation:rivals("different_continuation")
  })
}
