# Aggregate two independent answers without exposing source questions or references.
def need($ok; $reason): if $ok then . else error($reason) end;
def index7:
  need(length==7 and all(.[]; (.pair_id|test("^[a-f0-9]{64}$"))) and
    ([.[].pair_id]|unique|length)==7;"invalid pair roster") | INDEX(.pair_id);
def ballot:
  need(length==1;"expected one ballot") | .[0] | index7 |
  need(all(.[]; (.versions|length)==3 and all(.versions[];
    (.answers|type)=="array" and (.answers|length)==2 and all(.answers[];type=="string")
    and (.determinate|type)=="boolean" and (.note|type)=="string")); "invalid answer or decision");
($oracle|index7) as $o | ($a|ballot) as $aa | ($b|ballot) as $bb |
need(($o|keys)==($aa|keys) and ($o|keys)==($bb|keys);"ballots must cover oracle") |
($candidates | group_by(.group.questions|map(.id)|sort) | map(sort_by(.group.id))) as $pairs |
need(($pairs|length)==7 and all($pairs[];length==2 and (map(.group.edited_slot)|sort)==[0,1]) and
     ([$pairs[][0].group.id]|sort)==($o|keys);"bad edit-direction roster") |
[$pairs[] as $pair | $pair[0].group.id as $id |
 [$o[$id].answers | .passage_original,.passage_a,.passage_b | [.question_a,.question_b]] as $target |
 need(all($target[];length==2 and all(.[];type=="string" and length>0));"bad reference") |
 [$aa[$id],$bb[$id]] as $votes |
 {id:$id,answer_matches:[$votes[]|([.versions[].answers]==$target)],
  determinate:[$votes[]|all(.versions[];.determinate)],
  agrees:([$votes[0].versions[].answers]==[$votes[1].versions[].answers]),
  article:$pair[0].group.article, passage:$pair[0].group.passage,
  source_questions:[$pair[0].group.questions[].id],
  overlaps:$pair[0].released_overlap, prefix:$pair[0].original_ids_per_prompt,
  beyond_suffix:[$pair[0] | .original_ids_per_prompt as $n |
    .source_positions_in_original_prompt[] | max < $n-64],
  widths:($pair[0].source_positions_in_original_prompt|map(length)),
  gap:($pair[0].source_positions_in_original_prompt|.[1][0]-.[0][0]),
  answer_ids:$pair[0].target_ids_including_eos}] as $seen |
[$seen[]|select(.answer_matches==[true,true] and .determinate==[true,true])] as $keep |
{cohort:"4411 opened TRAIN articles only",candidate_pairs:($seen|length),
 both_readers_exact_on_all_six_answers:([$seen[]|select(.answer_matches==[true,true])]|length),
 reader_answer_agreement_on_all_six:([$seen[]|select(.agrees)]|length),
 all_three_versions_determinate_by_reader:[range(2) as $j|[$seen[]|select(.determinate[$j])]|length],
 accepted_pairs:($keep|length),accepted_edit_directions:(2*($keep|length)),
 distinct_accepted_articles:([$keep[].article]|unique|length),
 distinct_accepted_passages:([$keep[].passage]|unique|length),
 distinct_accepted_questions:([$keep[].source_questions[]]|unique|length),
 accepted:[$keep[]|{pair_id:.id,original_ids_per_prompt:.prefix,source_widths:.widths,
   source_start_gap:.gap,answer_ids_including_eos:.answer_ids,span_entirely_before_final_64:.beyond_suffix,
   overlap_with_4411_train_prompts:.overlaps}]}
