# Raw target mass for each member's true next ID and its partner's next ID
# under the same prefix. Values are integer Q48; both fields are <= 2^48.
[.[] | .pair_id as $pair | [.a,.b] | to_entries[] | .key as $side | .value.native as $n |
  if ($n.own.target_mass_q48|type) != "number" or ($n.other.target_mass_q48|type) != "number"
  then error("missing target score") else {
    pair:$pair, condition:(if $side==0 then "stop" else "continue" end),
    elected:$n.first.greedy_token, correct_id:$n.own.token, opposed_id:$n.other.token,
    correct_mass_q48:$n.own.target_mass_q48, opposed_mass_q48:$n.other.target_mass_q48,
    gap_q48:($n.own.target_mass_q48-$n.other.target_mass_q48),
    target_cell:$n.own.cell, elected_cell:$n.first.greedy_coarse, own_fine_rank:$n.own.diagnostic_within_cell_rank
  } end]
