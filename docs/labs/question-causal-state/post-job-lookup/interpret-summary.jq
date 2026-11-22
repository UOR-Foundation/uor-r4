def counts:
  group_by(.) | map({count:length, detail:.[0]});
group_by(.wording) | map(
  .[0].wording as $wording |
  [.[].passes[-1]] as $retained |
  {wording:$wording,rows:length,
   retained_openings: ([$retained[].opening[] |
     {index, emitted_token, form:.winner.form, winning_entry:.winner.entry, tail,
      source_turn:.emitted_source.turn, witness_entry:.witness.entry, witness_slot:.witness.slot,
      witness_right:.witness.right, witness_wrong:.witness.wrong}] | counts),
   all_boundary: ([.[].passes[] | {pass_index,discarded} + (.boundary |
     {emitted_token, form:.winner.form, winning_entry:.winner.entry,
      source_turn:.emitted_source.turn, ladder_kind:.ladder.winner,
      ladder_order:.ladder.output_order, ladder_trust_order:.ladder.trust_order,
      ladder_copy_turn:.ladder.copy_source.turn, ladder_copy_token:.ladder.copy_token})
   ] | counts)}
)
