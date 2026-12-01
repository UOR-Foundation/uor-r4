# Each input row contains an article id, edition, question slot, reference IDs
# including EOS, and ordinary emitted IDs. There is no decoding or model call.
def require($condition; $message): if $condition then . else error($message) end;
def content: .target_ids[0:-1];
def good: content as $want | .generated_ids[0:($want | length)] == $want;
def exact: .generated_ids == .target_ids;
def cell($e; $q):
  map(select(.edition == $e and .question_slot == $q)) |
  require(length == 1; "missing or repeated article cell") | .[0];
def direction($q):
  cell(0; $q) as $original | cell($q + 1; $q) as $affected |
  cell(0; 1 - $q) as $invariant_original | cell($q + 1; 1 - $q) as $invariant |
  require(($original|content) != ($affected|content); "relevant edit did not change answer") |
  require(($invariant_original|content) == ($invariant|content); "irrelevant edit changed answer") |
  (($original|good) and ($affected|good)) as $changes |
  (($invariant_original|good) and ($invariant|good)) as $retains |
  {changed_answer_pair:$changes, retained_answer_pair:$retains, both:($changes and $retains)};
def positives($field): map(select(.[$field]))|length;
def article:
  require(length == 6; "article must have six cells") |
  [direction(0),direction(1)] as $pairs |
  {correct_contents:(map(select(good))|length),
   exact_replies:(map(select(exact))|length),
   changed_content_pairs:($pairs|positives("changed_answer_pair")),
   retained_content_pairs:($pairs|positives("retained_answer_pair")),
   edits_correct_for_both_questions:($pairs|positives("both"))};
require(length == 12 and (map(.id)|unique|length) == 12; "expected 12 unique histories") |
require(all(.[]; (.target_ids|length) >= 2 and .target_ids[-1] == 1 and
                 (.target_ids[0:-1]|index(1)) == null and
                 (.generated_ids|type) == "array"); "bad reference EOS or original ID stream") |
group_by(.pair_id) | require(length == 2; "expected two articles") | map(article) as $a |
{correct_contents:($a|map(.correct_contents)|add),
 exact_replies:($a|map(.exact_replies)|add),
 changed_content_pairs:($a|map(.changed_content_pairs)|add),
 retained_content_pairs:($a|map(.retained_content_pairs)|add),
 edits_correct_for_both_questions:($a|map(.edits_correct_for_both_questions)|add),
 all_six_contents_correct:($a|map(select(.correct_contents == 6))|length)}
