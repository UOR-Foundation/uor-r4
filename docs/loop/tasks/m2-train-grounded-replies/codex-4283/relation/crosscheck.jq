# Compare the new raw-cost reductions to the independently sealed ordinary
# proposer cost & ranking witnesses. Raw tuples never enter ordinary capture.
def same($r; $p; $held):
  if $held then
    $r.proposal_count == $p.diagnostic.candidate_count and
    $p.diagnostic.source_candidates == 1 and
    $r.gold_ordered_third_aliases + (if $r.exchange_point_alias then 1 else 0 end) ==
      $p.diagnostic.wrong_feature_aliases and
    ($r.id == $p.id)
  else
    $r.proposal_count == $p.tuples and $r.gold == $p.gold
  end;
def outcome($a; $p; $held):
  if $held then
    $a.gold_cost == $p.diagnostic.gold_score and
    $a.unrestricted_winner.cost == $p.diagnostic.best_score and
    $a.gold_rank == $p.diagnostic.true_rank and
    $a.gold_ties == $p.diagnostic.gold_tie_count and
    ([ $a.exchange_cost, ($a.third.cost // $a.exchange_cost) ] | min) == $p.diagnostic.nearest_wrong_score
  else
    $a.gold_cost == $p.gold_cost and
    $a.unrestricted_winner.cost == $p.top_cost and
    $a.unrestricted_winner.ordinal == $p.first_minimum and
    $a.unrestricted_winner.count == $p.top_count and
    $a.gold_rank == $p.rank and
    $a.gold_ties == $p.gold_ties and
    ([ $a.exchange_cost, ($a.third.cost // $a.exchange_cost) ] | min) == $p.rival_cost
  end;
(if $held then [$b[] | select(.field == "scope")] else $b end) as $baseline |
(if $held then [$c[] | select(.field == "scope")] else $c end) as $candidate |
if ($rows|length) == ($baseline|length) and ($rows|length) == ($candidate|length) and
  all(range($rows|length); . as $i |
    $rows[$i] as $r | $baseline[$i] as $x | $candidate[$i] as $y |
    same($r; $x; $held) and same($r; $y; $held) and
    outcome($r.baseline; $x; $held) and outcome($r.candidate; $y; $held))
then {matched_rows:($rows|length), scope_cost_and_rank_parity:true}
else error("scope diagnostic differs from the sealed rank/census")
end
