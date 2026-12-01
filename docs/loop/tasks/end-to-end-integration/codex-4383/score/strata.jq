def check(condition; reason): if condition then . else error(reason) end;
def digest: type == "string" and test("^[0-9a-f]{64}$");
def whole: type == "number" and floor == .;
def keys_unique(field): (map(field) | unique | length) == length;
def count(test): map(select(test)) | length;
def histogram(field): group_by(field) | map({value:(.[0] | field),count:length});
def site_region($site; $passage):
  $site.original_bytes as $bytes
  | if $bytes.start == $bytes.end then "empty_original_span"
    elif $bytes.start >= $passage.start and $bytes.end <= $passage.end then "passage"
    elif $bytes.start < $passage.end and $bytes.end > $passage.start then "passage_boundary"
    else "outside_passage"
    end;

def grade_choice($x; $y; $scheduled):
  . as $p
  | $x[$p.case_id] as $input
  | $y[$p.case_id] as $gold
  | $gold.source as $source
  | check($input.partition == "fit" and $input.case_id == $gold.case_id and
          ($p.prefix_u16le_sha256 | digest) and
          $p.prefix_u16le_sha256 == $input.prefix_u16le_sha256 and
          $p.prefix_u16le_sha256 == $gold.prefix_u16le_sha256 and
          $p.query_prefix_index == ($input.prefix | length - 1) and
          $p.candidate_count == ($input.candidates | length); "prediction prompt identity differs")
  | check($source != null and ($source.copy_tokens.start | whole) and ($source.copy_tokens.end | whole) and
          $source.copy_tokens.start >= 0 and $source.copy_tokens.end > $source.copy_tokens.start and
          $input.prefix[$source.copy_tokens.start:$source.copy_tokens.end] == $source.response_ids and
          $source.response_ids[0] == $source.first_id and
          any($input.candidates[]; .absolute == $source.copy_tokens.start and .id == $source.first_id);
          "graded original interval differs")
  | check($p.selected.kind == "source" and ($p.pick | whole) and
          1 <= $p.pick and $p.pick <= ($input.candidates | length); "invalid source pick")
  | $input.candidates[$p.pick - 1] as $site
  | check(($site.absolute | whole) and 0 <= $site.absolute and
          $site.absolute == $p.selected.prefix_index and $site.id == $p.selected.token_id and
          $site.role == $p.selected.role and $site.role == "user" and
          $input.prefix[$site.absolute] == $site.id and ($site.turn | whole) and
          ($site.original_bytes.start | whole) and ($site.original_bytes.end | whole) and
          0 <= $site.original_bytes.start and $site.original_bytes.start <= $site.original_bytes.end and
          ($input.passage_bytes.start | whole) and ($input.passage_bytes.end | whole) and
          0 <= $input.passage_bytes.start and $input.passage_bytes.start < $input.passage_bytes.end;
          "source identity or original role/range differs")
  | {case_id, scheduled:($scheduled[$p.case_id] == true), pick,
     occurrence:($site | {absolute,id,role,turn,original_bytes}),
     gold_start:$source.copy_tokens.start,
     correct:($site.absolute == $source.copy_tokens.start),
     right_id_wrong_address:($site.id == $source.first_id and $site.absolute != $source.copy_tokens.start),
     region:site_region($site; $input.passage_bytes),
     relative_to_gold:
       (if $site.absolute < $source.copy_tokens.start then "before_gold"
        elif $site.absolute == $source.copy_tokens.start then "gold_start"
        elif $site.absolute < $source.copy_tokens.end then "after_start_inside_gold"
        else "at_or_after_gold_end" end)};

def case_summary:
  {questions:length, correct_original_start:count(.correct),
   right_id_wrong_address:count(.right_id_wrong_address),
   selected_role_and_range:histogram({role:.occurrence.role,region}),
   selected_relative_to_gold:histogram(.relative_to_gold),
   most_selected_ordinal:(histogram(.pick) | sort_by([-.count,.value]) | first // null)};

def pair_summary:
  {pairs:length, components:(map(.component) | unique | length),
   passages:(map(.passage_sha256) | unique | length),
   both_own:count(.both_own), both_partner:count(.both_partner),
   fixed_original_occurrence:count(.fixed_original_occurrence),
   changed_original_occurrence:count(.fixed_original_occurrence | not),
   fixed_prefix_index:count(.fixed_prefix_index),
   both_picks_inside_passage:count(.both_picks_inside_passage),
   fixed_passage_occurrence:count(.both_picks_inside_passage and .fixed_original_occurrence)};

def arm_result($arm; $pred; $wanted; $x; $y; $scheduled; $matching):
  check(($pred | map(.case_id) | sort) == $wanted and all($pred[]; .arm == $arm) and
        ($pred | map(.read_sha256) | unique | length) == 1 and
        all($pred[]; (.read_sha256 | digest) and (.model_sha256 | digest));
        "incomplete, duplicate, unexpected or mixed-head arm")
  | ($pred | map(grade_choice($x; $y; $scheduled))) as $cases
  | ($cases | INDEX(.case_id)) as $c
  | ($accepted | map(
      . as $p | .case_ids as [$a, $b]
      | $c[$a] as $left | $c[$b] as $right
      | check(.component == $x[$a].component and .component == $x[$b].component and
              .passage_sha256 == $x[$a].passage_sha256 and .passage_sha256 == $x[$b].passage_sha256 and
              $left.gold_start != $right.gold_start and
              .same_opening_id == ($y[$a].source.first_id == $y[$b].source.first_id);
              "invalid same-passage intervention")
      | {pair_id,component,passage_sha256,
         matched:($matching[$p.pair_id] == true),
         scheduled_sides:([$left.scheduled,$right.scheduled] | count(.)),
         same_opening_id,
         both_own:($left.correct and $right.correct),
         both_partner:($left.occurrence.absolute == $right.gold_start and
                       $left.occurrence.id == $y[$b].source.first_id and
                       $right.occurrence.absolute == $left.gold_start and
                       $right.occurrence.id == $y[$a].source.first_id),
         both_picks_inside_passage:($left.region == "passage" and $right.region == "passage"),
         fixed_original_occurrence:($left.occurrence == $right.occurrence),
         fixed_prefix_index:($left.occurrence.absolute == $right.occurrence.absolute)})) as $rows
  | {arm:$arm, model_sha256:$pred[0].model_sha256, read_sha256:$pred[0].read_sha256,
     cases:{all:($cases | case_summary),
            scheduled:($cases | map(select(.scheduled)) | case_summary),
            unscheduled:($cases | map(select(.scheduled | not)) | case_summary)},
     pairs:{all:($rows | pair_summary),
            scheduled_matching:($rows | map(select(.matched)) | pair_summary),
            both_questions_scheduled:($rows | map(select(.scheduled_sides == 2)) | pair_summary),
            one_question_scheduled:($rows | map(select(.scheduled_sides == 1)) | pair_summary),
            neither_question_scheduled:($rows | map(select(.scheduled_sides == 0)) | pair_summary),
            same_first_id:($rows | map(select(.same_opening_id)) | pair_summary),
            same_first_id_scheduled_matching:
              ($rows | map(select(.same_opening_id and .matched)) | pair_summary),
            different_first_id:($rows | map(select(.same_opening_id | not)) | pair_summary)},
     pair_rows:$rows};

check(($pairs | keys_unique(.pair_id)) and ($accepted | keys_unique(.pair_id)) and
      ($accepted | length) > 0 and
      (($pairs | map(select(.accepted == true)) | sort_by(.pair_id)) == ($accepted | sort_by(.pair_id))) and
      all($accepted[]; (.case_ids | length) == 2 and .case_ids[0] < .case_ids[1]);
      "accepted TRAIN pair census differs")
| check(($inputs | keys_unique(.case_id)) and ($truth | keys_unique(.case_id)) and
        (($inputs | map(.case_id) | sort) == ($truth | map(.case_id) | sort)) and
        all($inputs[]; .partition == "fit"); "TRAIN map or question-grade census differs")
| ($inputs | INDEX(.case_id)) as $x
| ($truth | INDEX(.case_id)) as $y
| ([$accepted[].case_ids[]] | unique) as $wanted
| ([$schedule[] | .a.case_id,.b.case_id] | unique) as $scheduled_ids
| ($scheduled_ids | map({key:.,value:true}) | from_entries) as $scheduled
| ([$schedule[] | {key:.pair_id,value:true}] | from_entries) as $matching
| check(($schedule | length) * 2 == ($scheduled_ids | length) and
        ($scheduled_ids - $wanted | length) == 0; "scheduled cohort is invalid")
| check(([$frozen[], $aligned[], $exchanged[]] | map(.model_sha256) | unique | length) == 1;
        "frozen model identities disagree")
| [arm_result("frozen";$frozen;$wanted;$x;$y;$scheduled;$matching),
   arm_result("aligned";$aligned;$wanted;$x;$y;$scheduled;$matching),
   arm_result("exchanged";$exchanged;$wanted;$x;$y;$scheduled;$matching)] as $arms
| ($arms[0].pair_rows | INDEX(.pair_id)) as $f
| ($arms[2].pair_rows | INDEX(.pair_id)) as $e
| ($arms[1].pair_rows | map(select(.both_own and
    ($f[.pair_id].both_own | not) and ($e[.pair_id].both_own | not)))) as $wins
| {schema:"codex-4383-train-score-strata/v1",
   roster:{graded_train_pairs:($pairs | length), accepted_train_pairs:($accepted | length),
           accepted_unique_questions:($wanted | length), matched_train_pairs:($schedule | length),
           scheduled_questions:($scheduled_ids | length),
           unscheduled_questions:(($wanted - $scheduled_ids) | length)},
   arms:($arms | map(del(.pair_rows))),
   aligned_strict_wins_over_both_controls:
     {all:($wins | length), same_first_id:($wins | count(.same_opening_id)),
      same_first_id_scheduled_matching:($wins | count(.same_opening_id and .matched))}}
