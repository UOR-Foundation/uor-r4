def require($test; $message): if $test then . else error($message) end;
def normalize: ascii_downcase | gsub("[^a-z0-9]"; "");
def disjoint($a; $b): (($a - $b) | length) == ($a | length);
def held_questions: [.known_questions[][], .fresh[].questions[][]];

($train_editor[0]) as $train
| ($editor[0]) as $new
| ($eval_truth[0].rows | map(select(.cohort == "held_known" or .cohort == "held_fresh"))) as $rows
| ([$train.questions[][]]) as $train_questions
| ([$held_4407[0].questions[][]] + ($held_4408[0] | held_questions)) as $prior_questions
| ($new | held_questions) as $questions
| ($train_questions + $prior_questions + $questions) as $all_questions
| ($all_questions | map(normalize)) as $normalized
| ([ $train.passages[],
     ($held_4408[0].fresh[] | .original, .swapped),
     ($new.fresh[] | .original, .swapped) ] | map(normalize)) as $contexts
| ($eval_projection[0].rows | map(.prefix)) as $projection
| ($rows | map(.id)) as $ids
| ($ids | map($projection[.])) as $prefixes
| ($eval_joins | map(select(.id as $id | $ids | index($id) != null) | .request)
   | map($eval_blind[.].prefix)) as $prefixes_through_answer
| (($train_blind | map(.prefix))
   + ($blind_4407 | map(.prefix)) + ($projection_4407[0].rows | map(.prefix))
   + ($blind_4408 | map(.prefix)) + ($projection_4408[0].rows | map(.prefix))
   | unique) as $earlier
| ($rows | group_by(.cohort,.passage,.family)) as $groups
| require(($train_questions|length)==12 and ($prior_questions|length)==24 and ($questions|length)==16
    and ($all_questions | all(.[]; test("^[ -~]+$")))
    and ($normalized|unique|length)==52;
    "question census or normalized wording overlap")
| require(($contexts|length)==10 and ($contexts|unique|length)==10;
    "normalized context census or overlap")
| require(($prefixes|length)==32 and ($prefixes | unique|length)==32
    and ($prefixes_through_answer|length)==144 and ($prefixes_through_answer | unique|length)==144
    and disjoint($prefixes; $earlier) and disjoint($prefixes_through_answer; $earlier);
    "tokenized ordinary or conditional request census or overlap")
| require(($groups|length)==8 and ($groups | all(.[];
    length == 4 and (map([.slot,.facts])|unique|length)==4
    and (map(.facts)|unique)==["original","swapped"]
    and (map(.slot)|unique|length)==2
    and (map(select(.facts=="original")|.target)|sort)==(map(select(.facts=="swapped")|.target)|sort)
    and (group_by(.slot) | all(.[]; .[0].target == .[1].opposite_target
      and .[1].target == .[0].opposite_target and .[0].target != .[1].target
      and all(.[]; .target[-1] == 1)))));
    "four-reply slot/assignment roster or complete answer mismatch")
| {train_questions:($train_questions|length), prior_held_questions:($prior_questions|length),
   new_held_questions:($questions|length), unique_normalized_questions:($normalized|unique|length),
   unique_normalized_context_versions:($contexts|unique|length),
   new_fresh_original_bytes:($new.fresh|map_values(.original|utf8bytelength)),
   new_ordinary_prefixes:($prefixes|length),
   new_complete_teacher_positions:($prefixes_through_answer|length),
   earlier_distinct_prefixes:($earlier|length), earlier_prefix_overlap:0,
   four_reply_groups:($groups|group_by(.[0].cohort)
     | map({key:.[0][0].cohort,value:length})|from_entries)}
