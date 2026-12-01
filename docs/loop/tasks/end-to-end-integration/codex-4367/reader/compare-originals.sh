#!/usr/bin/env bash
set -euo pipefail
[[ $# == 2 ]] || { echo 'usage: compare-originals.sh FACTORIAL_ROWS.jsonl PRIOR_4366_ROWS.jsonl' >&2; exit 2; }

# Match by complete prefix identity. The legacy job numbered these two pairs 1
# and 2 independently of their reserved pair IDs 33 and 120.
jq -ne --slurpfile new "$1" --slurpfile old "$2" '
  def check($row; $prior):
    $row.raw_coarse_q15 == $prior.raw_coarse_q15
    and ($row.raw_coarse_q15 | length) == 64
    and $row.raw_elected_fine_q15 == $prior.raw_elected_fine_q15
    and ($row.raw_elected_fine_q15 | length) == 64
    and $row.actual_opening_id == $prior.actual_opening_id
    and $row.elected_coarse_cell == $prior.elected_coarse_cell
    and $row.elected_fine_slot == $prior.elected_fine.winner
    and $row.checkpoint_sha256 == $prior.checkpoint_sha256
    and $row.checkpoint_step == $prior.checkpoint_step and $row.checkpoint_step == 3334
    and $row.native_transition_match == true
    and $row.blind_sham_match == true
    and $row.elected_diagnostic_transition_match == true
    and ($row | if .passage == "A" then .a_opening else .b_opening end)
        == {token:$prior.gold_opening_id, group:$prior.coarse.gold_slot, score_q15:$prior.coarse.gold_score_q15}
    and ($row | if .passage == "A" then .b_opening.token else .a_opening.token end)
        == $prior.partner_opening_id;

  if ($new | length) != 8 then error("expected eight factorial rows") else . end
  | [$new[] | select(.passage == .history)] as $originals
  | [$old[] | select(.arm == "active")] as $prior
  | if ($prior | length) != 4 or ($originals | length) != 4
     or ($originals | map([.pair,.passage]) | sort) != [[33,"A"],[33,"B"],[120,"A"],[120,"B"]]
     or ($originals | map(.prefix_u16le_sha256) | unique | length) != 4
    then error("expected four unique original endpoints and four prior active rows") else . end
  | [$originals[] as $row
     | [$prior[] | select(.prefix_u16le_sha256 == $row.prefix_u16le_sha256)] as $matches
     | if ($matches | length) != 1 or (check($row; $matches[0]) | not)
       then error("original endpoint mismatch: \($row.pair) \($row.passage)")
       else {pair:$row.pair, side:$row.passage, prior_row_id:$matches[0].id,
             prefix_u16le_sha256:$row.prefix_u16le_sha256, coarse_words_matched:64,
             elected_fine_words_matched:64, elected_coarse_cell:$row.elected_coarse_cell,
             elected_fine_slot:$row.elected_fine_slot, actual_opening_id:$row.actual_opening_id}
       end] as $matched
  | {originals_matched: ($matched | length), originals: $matched}
'
