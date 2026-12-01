# Run after device compare, ordinary/device joins, and data grade for one cohort.
# jq -en --slurpfile truth "$data/truth.jsonl" --slurpfile grade "$out/$split.grade.json" \
#   --slurpfile matched "$out/aligned.$split.sites.jsonl" \
#   --slurpfile exchanged "$out/exchanged.$split.sites.jsonl" -f pairs.jq
# The caller pins these inputs and this filter. The grade includes the stock outcomes.

def count(predicate): map(select(predicate)) | length;
def keyed($ids; $label):
  if (map(.id) | sort) != $ids then error("missing, duplicate or unexpected IDs in " + $label)
  else INDEX(.id | tostring)
  end;
def histogram(key):
  group_by(key) | map({key: (.[0] | key), count: length});
def moves:
  {later: count(. == "later"), same: count(. == "same"), earlier: count(. == "earlier")};
def direction($rank; $stock):
  if $rank > $stock then "later" elif $rank < $stock then "earlier" else "same" end;
def eligibility($gold; $span):
  $gold.candidate_lengths_valid and $span.source_tokens != null and $span.reason == null;
def first_wrong:
  if . == null then null
  else {position: (.offset + 1), expected, actual}
  end;
# Rank a complete reply strictly after every error, including an extra token
# at position length(gold)+1. Both EOS and missing tokens remain grade outcomes.
def rank: [. == null, .position];
def arm_row($name; $obs; $stock; $gold; $site):
  ($obs.first_original_error | first_wrong) as $wrong |
  ($stock.first_original_error | first_wrong) as $stock_wrong |
  ($gold.aligned.source_tokens) as $expected |
  ($gold.swapped.source_tokens) as $partner |
  ($site.start != null) as $entered |
  (if $entered then {start: $site.start, end: $site.end} else null end) as $interval |
  if $obs.pair != $gold.pair or $obs.squad != ($gold.domain == "squad")
     or $obs.original_exact_eos != ($wrong == null)
     or $obs.entered != $entered
     or ($entered and ($gold.source_absolute == null or $site.start < 0 or $site.end <= $site.start
         or ($gold.source_absolute.start + $site.end) > $gold.source_absolute.end
         or $obs.source_address != ($gold.source_absolute.start + $site.start)))
     or (($entered | not) and ($site.end != null or $obs.source_address != null))
     or ($name != "stock" and ($site | has("start") and has("end") | not))
     or ($name != "stock" and $obs.stock_reply_changed == null)
  then error("grade and selected physical site disagree for " + $name + " row " + ($gold.id|tostring))
  else {
    selected_source: $interval,
    exact_original_start: ($entered and $expected != null and $interval.start == $expected.start),
    exact_original_span: ($entered and $interval == $expected),
    exact_partner_start: ($entered and $partner != null and $interval.start == $partner.start),
    exact_partner_span: ($entered and $interval == $partner),
    exact_original_eos: $obs.original_exact_eos,
    first_wrong: $wrong,
    error_move_vs_stock: direction(($wrong | rank); ($stock_wrong | rank)),
    terminal: $obs.terminal,
    changed_writer_proposal: $obs.any_changed_proposal,
    stock_opening_changed: ($obs.stock_opening_changed // false),
    stock_reply_changed: ($obs.stock_reply_changed // false)
  }
  end;
def summarize($rows; $pairs; $donor; $name):
  [$rows[] | .arms[$name]] as $sides |
  [$pairs[] | [.sides[].arms[$name]]] as $paired |
  [$donor[] | .arms[$name]] as $open |
  ($sides | map(.first_wrong | select(. != null))) as $wrong |
  {
    grounded: {
      sides: ($sides | length),
      pairs: ($paired | length),
      selected_sources: ($sides | count(.selected_source != null)),
      exact_original_start: ($sides | count(.exact_original_start)),
      both_exact_original_start: ($paired | count(all(.[]; .exact_original_start))),
      exact_original_span: ($sides | count(.exact_original_span)),
      both_exact_original_span: ($paired | count(all(.[]; .exact_original_span))),
      exact_partner_start: ($sides | count(.exact_partner_start)),
      both_exact_partner_start: ($paired | count(all(.[]; .exact_partner_start))),
      exact_partner_span: ($sides | count(.exact_partner_span)),
      both_exact_partner_span: ($paired | count(all(.[]; .exact_partner_span))),
      exact_original_eos: ($sides | count(.exact_original_eos)),
      both_exact_original_eos: ($paired | count(all(.[]; .exact_original_eos))),
      first_wrong_position: ($wrong | histogram(.position)),
      first_wrong_expected_actual: ($wrong | histogram({expected, actual})),
      side_moves_vs_stock: ($sides | map(.error_move_vs_stock) | moves),
      pair_moves_vs_stock: ($paired | histogram(map(.error_move_vs_stock) | sort))
    },
    d87: {
      rows: ($open | length),
      source_enters: ($open | count(.selected_source != null)),
      changed_writer_proposals: ($open | count(.changed_writer_proposal)),
      stock_opening_changes: ($open | count(.stock_opening_changed)),
      stock_reply_changes: ($open | count(.stock_reply_changed))
    }
  };

(if ($grade | length) != 1 or $grade[0].schema != "uor-r4.4403-ordinary-grade/1"
then error("expected one ordinary grade")
else $grade[0]
end) as $report |
(if $report.cohort == "fit" then "fit"
 elif $report.cohort == "development" then "held"
 else error("unexpected grade cohort")
 end) as $split |
["stock", "matched", "matched_eos", "exchanged", "exchanged_eos"] as $names |
($truth | map(select(.cohort == $split)) | sort_by(.id)) as $gold |
($gold | map(.id)) as $ids |
($gold | map(select(.domain == "squad"))) as $squad |
($gold | map(select(.domain == "d87"))) as $d87 |
if ($ids | unique | length) != 64 or ($ids | length) != 64
   or ($squad | length) != 32 or ($d87 | length) != 32
   or ($report.arms | keys) != ($names | sort)
then error("unexpected grade arms or truth roster")
else . end |
($matched | keyed($ids; "matched physical sites")) as $m |
($exchanged | keyed($ids; "exchanged physical sites")) as $x |
(reduce $names[] as $name ({}; .[$name] = ($report.arms[$name].rows | keyed($ids; $name)))) as $observed |
($gold | map(
  . as $g | (.id | tostring) as $id |
  {
    id, pair, partner_id,
    original_source: .aligned.source_tokens,
    partner_source: .swapped.source_tokens,
    oracle_original: eligibility($g; .aligned),
    oracle_partner: eligibility($g; .swapped),
    oracle_original_lexical_ids: (eligibility($g; .aligned) and .aligned.lexical_ids_match),
    oracle_partner_lexical_ids: (eligibility($g; .swapped) and .swapped.lexical_ids_match),
    original_source_limitation: .aligned.reason,
    partner_source_limitation: .swapped.reason,
    candidate_lengths_valid,
    paired_supervision,
    whole_fit_skip: ($split == "fit" and .domain == "squad" and (.paired_supervision | not)),
    arms: (reduce $names[] as $name ({};
      .[$name] = arm_row($name; $observed[$name][$id]; $observed.stock[$id]; $g;
        if $name == "stock" then null
        elif $name | startswith("matched") then $m[$id]
        else $x[$id] end)))
  }
)) as $rows |
($squad | map(.id)) as $grounded_ids |
($rows | map(select(.id as $id | $grounded_ids | index($id) != null))) as $grounded |
($rows | map(select(.id as $id | $grounded_ids | index($id) == null))) as $donor |
($grounded | group_by(.pair) |
 map(if length != 2 or .[0].partner_id != .[1].id or .[1].partner_id != .[0].id
        or .[0].paired_supervision != .[1].paired_supervision
        or .[0].paired_supervision != all(.[]; .oracle_original and .oracle_partner)
     then error("invalid grounded pair or supervision")
     else {pair: .[0].pair, sides: .}
     end)) as $pairs |
{
  schema: "uor-r4.4403-pairs/1",
  cohort: $report.cohort,
  checkpoint_sha256: $report.checkpoint_sha256,
  oracle: {
    original_eligible_sides: ($grounded | count(.oracle_original)),
    both_original_eligible_pairs: ($pairs | count(all(.sides[]; .oracle_original))),
    original_lexical_ids_eligible_sides: ($grounded | count(.oracle_original_lexical_ids)),
    both_original_lexical_ids_eligible_pairs: ($pairs | count(all(.sides[]; .oracle_original_lexical_ids))),
    partner_eligible_sides: ($grounded | count(.oracle_partner)),
    both_partner_eligible_pairs: ($pairs | count(all(.sides[]; .oracle_partner))),
    both_assignments_eligible_pairs: ($pairs | count(all(.sides[]; .paired_supervision))),
    whole_fit_skipped_sides: (if $split == "fit" then ($grounded | count(.whole_fit_skip)) else null end),
    whole_fit_skipped_pairs: (if $split == "fit" then ($pairs | count(all(.sides[]; .whole_fit_skip))) else null end)
  },
  arms: (reduce $names[] as $name ({}; .[$name] = summarize($grounded; $pairs; $donor; $name))),
  grounded_pairs: $pairs,
  d87_rows: $donor
}
