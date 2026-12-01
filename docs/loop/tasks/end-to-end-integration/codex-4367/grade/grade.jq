def require($ok; $message): if $ok then . else error($message) end;
def sha: type == "string" and test("^[0-9a-f]{64}$");
def scores: length == 64 and all(.[]; type == "number" and floor == . and . >= -4194304 and . <= 4194304);
def key: [.pair,.passage,.history];
def sort_rows: sort_by(key);
def no_labels:
  all(paths; all(.[] | strings; test("gold|expected|reference";"i") | not));
def target($scores; $ranking; $id; $group; $third):
  {id:$id, group:$group, score_q15:$scores[$group], rank:($ranking | index($group) + 1),
   minus_third_q15:($scores[$group] - $scores[$third])};
def check_row($prompt; $audit; $perm):
  . as $row |
  require(key == ($prompt|key) and key == ($audit|key); "factorial cell mismatch") |
  require(.prefix_u16le_sha256 == $audit.prefix_u16le_sha256 and
    .prefix_tokens == $audit.length and .prefix_tokens == ($prompt.prefix|length); "prefix digest or length mismatch") |
  require(.blind_sham_match == true and .native_transition_match == true and
    .elected_diagnostic_transition_match == true and (.native_transition_sha256|sha);
    "physical transition evidence missing") |
  require((.raw_coarse_q15|scores) and (.raw_elected_fine_q15|scores); "invalid physical score vectors") |
  .raw_coarse_q15 as $coarse |
  .raw_elected_fine_q15 as $fine |
  ($perm[$prompt.a_id]/64|floor) as $a | ($perm[$prompt.b_id]/64|floor) as $b |
  require($a != $b; "source openings occupy the same coarse group") |
  ([range(64)] | sort_by(-$coarse[.], .)) as $ranking |
  $ranking[0] as $winner |
  ($ranking | map(select(. != $a and . != $b))) as $others |
  $others[0] as $third |
  ([$ranking[] | select($coarse[.] == $coarse[$winner])] | sort) as $ties |
  ([$others[] | select($coarse[.] == $coarse[$third])] | sort) as $third_ties |
  ([range(64) | select($winner * 64 + . != $perm[0])] |
    sort_by(-$fine[.], .) | first) as $fine_winner |
  require(.elected_coarse_cell == $winner and .coarse_tied_maxima == $ties and
    .elected_fine_slot == $fine_winner and .actual_opening_id != 0 and
    $perm[.actual_opening_id] == ($winner * 64 + $fine_winner);
    "stable coarse or fine election mismatch") |
  require(.a_opening == {token:$prompt.a_id,group:$a,score_q15:$coarse[$a]} and
    .b_opening == {token:$prompt.b_id,group:$b,score_q15:$coarse[$b]} and
    .strongest_third == {group:$third,score_q15:$coarse[$third],tied_groups:$third_ties} and
    .a_minus_b_q15 == ($coarse[$a] - $coarse[$b]); "target or third-group scores disagree") |
  require(no_labels; "unexpected gold or reference annotation") |
  {pair,passage,history,prefix_tokens,prefix_u16le_sha256,native_transition_sha256,
   actual_opening_id,elected_coarse_cell,elected_fine_slot,coarse_tied_maxima,
   strongest_third,a_minus_b_q15,
   a_opening:target($coarse;$ranking;$prompt.a_id;$a;$third),
   b_opening:target($coarse;$ranking;$prompt.b_id;$b;$third)} |
  if .passage == .history then
    (if .passage == "A" then $prompt.a_id else $prompt.b_id end) as $id |
    . + {reference_id:$id, reference_won:(.actual_opening_id == $id)}
  else . end;
def response:
  {a_minus_b:.a_minus_b_q15,a_minus_third:.a_opening.minus_third_q15,
   b_minus_third:.b_opening.minus_third_q15};
def difference($left; $right):
  $left | with_entries(.value -= $right[.key]);
def contrasts:
  .[0] as $aa | .[1] as $ab | .[2] as $ba | .[3] as $bb |
  difference(($aa|response);($ba|response)) as $p_a |
  difference(($ab|response);($bb|response)) as $p_b |
  difference(($aa|response);($ab|response)) as $h_a |
  difference(($ba|response);($bb|response)) as $h_b |
  {pair:$aa.pair, passage_A_minus_B_at_history:{A:$p_a,B:$p_b},
   history_A_minus_B_at_passage:{A:$h_a,B:$h_b},
   cross_difference:difference($p_a;$p_b)};
def analyze($prompts; $audit; $perm; $tape):
  sort_rows as $rows | ($prompts|sort_rows) as $p | ($audit|sort_rows) as $a |
  [([33,120][] | . as $pair | ["A","B"][] | . as $passage | ["A","B"][] |
    [$pair,$passage,.])] as $cells |
  require(($rows|map(key)) == $cells and ($p|map(key)) == $cells and
    ($a|map(key)) == $cells and ($perm|sort) == [range(4096)]; "factorial roster or permutation mismatch") |
  require(($a | map(.prefix_u16le_sha256) | unique | length) == 8 and
    all($a[]; (.prefix_u16le_sha256|sha) and (.article_sha256|sha) and
      (.first_question_sha256|sha) and (.final_question_sha256|sha)); "invalid intake digests") |
  require(all(($a|group_by(.pair))[];
    (map(.final_question_sha256)|unique|length) == 1 and
    (map(.article_sha256)|unique|length) == 2 and
    all(group_by(.passage)[]; (map(.article_sha256)|unique|length) == 1) and
    all(group_by(.history)[]; (map(.first_question_sha256)|unique|length) == 1)); "blocked article, history or final question changed") |
  require(($tape|map(.id)) == [1,2,3,4] and all(range(8);
    . as $i | (($i / 4 | floor) * 2) as $base |
    ($p[$i].a_id == $tape[$base].expected[0] and $p[$i].b_id == $tape[$base+1].expected[0]) and
    ($p[$i].a_id > 0 and $p[$i].a_id < 4096 and $p[$i].b_id > 0 and $p[$i].b_id < 4096) and
    ($p[$i].passage != $p[$i].history or $p[$i].prefix ==
      $tape[$base + (if $p[$i].passage == "A" then 0 else 1 end)].prefix));
    "original labels or diagonal prefixes disagree with authentic tape") |
  ([range(8) | . as $i | $rows[$i] | check_row($p[$i];$a[$i];$perm)]) as $graded |
  {rows:$graded, contrasts:[$graded|group_by(.pair)[]|contrasts]};
($intake | first) as $audit |
($provenance | first) as $receipt |
require($receipt.checkpoint_step == 3334 and $receipt.gpu == "NVIDIA GeForce RTX 4090" and
  $receipt.prompts == 8 and $receipt.native_transition_matches == 8 and
  $receipt.blind_sham_matches == 8 and $receipt.elected_diagnostic_transition_matches == 8 and
  all(.[]; .checkpoint_step == 3334 and .checkpoint_sha256 == $receipt.artifact_sha256);
  "checkpoint or physical provenance mismatch") |
analyze($prompts;$audit.rows;$perm;$tape) |
. + {input_sha256:$receipt.input_sha256, rows_sha256:$receipt.rows_sha256,
     checkpoint_sha256:$receipt.artifact_sha256}
