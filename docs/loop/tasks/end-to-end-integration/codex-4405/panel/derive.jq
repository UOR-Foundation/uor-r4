def require($ok; $label):
  if $ok then . else error($label) end;

def equal_ids($rows; $n):
  ($rows | map(.id)) == [range($n)];

def answer_valid($answer):
  ($answer | length) >= 2 and $answer[-1] == 1
  and all($answer[:-1][]; . > 1 and . <= 65535 and floor == .);

($projection[0].rows) as $prompts |
($truth[0].rows) as $answers |
($probes[0].rows) as $sites |
require(equal_ids($prompts; 16) and equal_ids($answers; 16)
  and equal_ids($sites; 32) and equal_ids($boundaries; 32); "sealed roster") |
range(8) as $id |
(2 * $id) as $a |
($a + 1) as $b |
$prompts[$a].prefix as $left |
$prompts[$b].prefix as $right |
($left | length) as $prompt_len |
$answers[$a].original as $left_answer |
$answers[$b].original as $right_answer |
require($prompt_len == ($right | length)
  and all(($left + $right)[]; . >= 0 and . <= 65535 and floor == .)
  and answer_valid($left_answer) and answer_valid($right_answer)
  and $answers[$a].exchanged == $right_answer and $answers[$b].exchanged == $left_answer;
  "prompt alignment or reciprocal target identity at pair \($id)") |
[range($prompt_len) | select($left[.] != $right[.])] as $changed |
[range([($left_answer | length), ($right_answer | length)] | min)
 | select($left_answer[.] != $right_answer[.])] as $divergences |
require(($changed | length) > 0 and ($divergences | length) > 0; "collapsed edit at pair \($id)") |
$changed[0] as $sham_after |
($changed[-1] + 1) as $splice_after |
$divergences[0] as $offset |
($left_answer[:$offset]) as $opening |
require($sham_after > 0 and $splice_after < $prompt_len
  and $left[:$sham_after] == $right[:$sham_after]
  and $left[$splice_after:] == $right[$splice_after:]; "splice boundaries at pair \($id)") |
require(all([$a, $b][]; . as $side |
  (2 * $id + 1 - ($side - 2 * $id)) as $partner |
  $answers[$side].pair == $id and $answers[$side].partner_id == $partner
  and all(range(2); . as $site |
    (2 * $side + $site) as $key |
    $sites[$key] as $probe |
    (if $site == 0 then 0 else $offset end) as $at |
    $probe.history_id == $side and $probe.pair == $id and $probe.partner_id == $partner
    and $probe.cohort == "crossover" and $probe.domain == "edited_year"
    and $probe.site == (if $site == 0 then "opening" else "divergence" end)
    and $probe.offset == $at and $probe.own == $answers[$side].original[$at]
    and $probe.rival == $answers[$partner].original[$at]
    and $boundaries[$key].prefix == ($prompts[$side].prefix + $opening[:$at])
  )); "sealed probe alignment at pair \($id)") |
{
  request: {id: $id, recipient_prefix: ($left + $opening), donor_prefix: ($right + $opening),
    splice_after: $splice_after, sham_after: $sham_after, prompt_len: $prompt_len},
  truth: {id: $id, recipient_history_id: $a, donor_history_id: $b, offset: $offset,
    recipient_target: $left_answer[$offset], donor_target: $right_answer[$offset],
    recipient_answer: $left_answer, donor_answer: $right_answer}
}
