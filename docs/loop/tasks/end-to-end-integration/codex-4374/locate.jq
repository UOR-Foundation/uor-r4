# Describe the already captured unrestricted election at the first free token.
# The target's coarse-cell win precedes the within-cell token election.
def location:
  .native as $n
  | if $n.first.greedy_token == $n.own.token then "correct"
    elif $n.first.greedy_coarse != $n.own.cell then "coarse_cell"
    else "within_cell" end;
def tally: group_by(.) | map({key:.[0],value:length}) | from_entries;
if length != 8 then error("expected eight matched pairs") else . end
| {
    stop: map(.a | location) | tally,
    continue: map(.b | location) | tally,
    hidden_differs: (map(select(.a.native.first.hidden_q15 != .b.native.first.hidden_q15)) | length),
    pkm_slots_differ: (map(select(.a.native.first.pkm_slots != .b.native.first.pkm_slots)) | length),
    pairs: map({
      pair: .pair_id,
      stop: (.a | location),
      continue: (.b | location),
      stop_winning_cell: .a.native.first.greedy_coarse,
      stop_target_cell: .a.native.own.cell,
      continue_winning_cell: .b.native.first.greedy_coarse,
      continue_target_cell: .b.native.own.cell
    })
  }
