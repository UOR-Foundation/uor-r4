# Post-hoc stratification by the ordinary period ID, excluding sham continuations.
# Run jq -n --slurpfile provenance VERIFIED_PROVENANCE -f terminal-id.jq SEALED_ROWS.
($provenance | INDEX(.id|tostring)) as $index |
[inputs | . as $row | $index[.pair_id|tostring] as $p |
 if $p==null or $row.a.row.prefix[-1]!=$row.b.row.prefix[-1] then error("bad provenance join") else . end |
 select($p.control.natural_continuation_eligible) |
 {period_id:(.a.row.prefix[-1]==16),terminal:.a.native.first.greedy_token,interior:.b.native.first.greedy_token,
  correct_interior:.b.row.expected[0]}] |
if length!=164 then error("bad genuine pair denominator") else
 group_by(.period_id)|map({last_id_is_16:.[0].period_id,placements:length,
 terminal_eos:map(select(.terminal==1))|length,interior_eos:map(select(.interior==1))|length,
 different_ids:map(select(.terminal!=.interior))|length,correct_interior_id:map(select(.interior==.correct_interior))|length}) end
