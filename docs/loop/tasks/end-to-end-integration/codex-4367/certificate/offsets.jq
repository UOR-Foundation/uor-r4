# Pass the verified BOS slot as --argjson bos SLOT (or use --arg mode finite).
def require($ok; $message): if $ok then . else error($message) end;
def groups: range(64);
def zeros: [groups | 0];
def threshold($rule; $gold; $rival):
  if $rule == "strict" or $gold > $rival then 1 else 0 end;
def edges($rule; $rows):
  [$rows[] as $row | groups as $rival | select($rival != $row.gold) |
    {from:$rival, to:$row.gold,
     gap:($row.scores[$rival] - $row.scores[$row.gold] + threshold($rule; $row.gold; $rival))}];
def relax($edges; $offsets):
  reduce $edges[] as $edge ($offsets;
    .[$edge.to] |= ([., $offsets[$edge.from] + $edge.gap] | max));
def winners($rule; $rows; $offsets):
  [$rows[] as $row |
    ([groups | {slot:., score:($row.scores[.] + $offsets[.])}] |
      sort_by(-.score, .slot) |
      select(.[0].slot == $row.gold and ($rule == "stable" or .[0].score > .[1].score))) |
    $row.id];
def witness($rule; $rows):
  edges($rule; $rows) as $edges |
  # Every simple improving path has at most as many edges as distinct gold groups.
  (reduce range($rows|length) as $step (zeros; relax($edges; .))) as $offsets |
  if relax($edges; $offsets) != $offsets then null
  else require(winners($rule; $rows; $offsets) == [$rows[].id]; "invalid witness") |
    [$offsets | to_entries[] | select(.value != 0) | {group:.key, offset:.value}]
  end;
def subsets: reduce .[] as $row ([[]]; . + map(. + [$row]));
def pair($rule; $rows):
  $rows[0] as $a | $rows[1] as $b |
  ($a.scores[$b.gold] - $a.scores[$a.gold] + threshold($rule; $a.gold; $b.gold)) as $lower |
  ($b.scores[$b.gold] - $b.scores[$a.gold] - threshold($rule; $b.gold; $a.gold)) as $upper |
  {ids:[$a.id,$b.id], groups:[$a.gold,$b.gold], lower:$lower, upper:$upper,
   candidates:([0, $upper - $lower + 1] | max),
   strongest_third:[$rows[] as $row |
     [groups | select(. != $a.gold and . != $b.gold) |
      {group:., score:$row.scores[.]}] | sort_by(-.score, .group) | first |
     {group, gold_minus_score:($row.scores[$row.gold] - .score)}],
   witness:witness($rule; $rows)};
def evaluate($rule; $rows):
  [$rows | subsets[] as $subset | witness($rule; $subset) as $witness |
     select($witness != null) | {ids:[$subset[].id], offsets:$witness}] as $feasible |
  ($feasible | map(.ids|length) | max) as $ceiling |
  [$rows[] | select(.fine_gap > 0 or
    ($rule == "stable" and .fine_gap == 0 and .fine_elected)) | .id] as $fine_wins |
  {rule:$rule, coarse_ceiling:$ceiling,
   maximizing_subsets:[$feasible[] | select((.ids|length) == $ceiling)],
   pairs:[pair($rule; $rows[0:2]), pair($rule; $rows[2:4])],
   cross_pairs:[$rows | subsets[] | select(length == 2 and .[0].id <= 2 and .[1].id >= 3) |
     pair($rule; .) | {ids, lower, upper}],
   unchanged_fine_wins:$fine_wins,
   first_id_ceiling:($feasible | map([.ids[] | select(. as $id | $fine_wins | index($id) != null)] | length) | max)};
def shape:
  require(length == 4 and map(.id) == [1,2,3,4] and
    (map(.gold)|unique|length) == 4; "invalid roster");
def raw_row:
  require((.raw_coarse_q15|length) == 64 and (.raw_gold_fine_q15|length) == 64;
    "invalid native score rows") |
  . as $row |
  $ARGS.named.bos as $bos |
  require(($bos|type) == "number" and $bos >= 0 and $bos < 4096; "invalid BOS slot") |
  ([groups | select(($bos / 64 | floor) != $row.coarse.gold_slot or . != ($bos % 64)) |
    {slot:., score:$row.raw_gold_fine_q15[.]}] | sort_by(-.score, .slot)) as $fine |
  .fine_gold_cell.gold_slot as $gold |
  (if $fine[0].slot == $gold then $fine[1] else $fine[0] end) as $fine_rival |
  require(($fine | any(.slot == $gold)) and
    $fine_rival.slot == .fine_gold_cell.rival_slot and
    (.raw_gold_fine_q15[$gold] - $fine_rival.score) == .fine_gold_cell.gold_minus_rival_q15 and
    ($fine[0].slot == $gold) == .fine_gold_cell.gold_elected; "conditional fine rank disagrees") |
  {id, gold:.coarse.gold_slot, scores:.raw_coarse_q15,
   fine_gap:.fine_gold_cell.gold_minus_rival_q15,
   fine_elected:.fine_gold_cell.gold_elected} |
  require((.gold >= 0 and .gold < 64) and
    all(.scores[]; type == "number" and floor == .); "invalid integer score");
def planted($a; $b):
  [{id:1,gold:0,scores:([-1, -1] + [range(62)| -10])},
   {id:2,gold:1,scores:([-1, -1] + [range(62)| -10])}] |
  .[0].scores[0] = $a | .[1].scores[1] = $b;
def finite:
  (planted(0;0)) as $pass | (planted(-2;-1)) as $fail |
  (planted(-1;-1)) as $both_tie | (planted(0;-1)) as $one_tie |
  require(witness("strict"; $pass) == []; "planted strict pass") |
  require(witness("strict"; $fail) == null and witness("stable"; $fail) == null; "planted negative cycle") |
  require(witness("strict"; $both_tie) == null and witness("stable"; $both_tie) == null; "planted dual tie") |
  require(witness("strict"; $one_tie) == null and witness("stable"; $one_tie) == [{group:1,offset:1}]; "planted stable-only win") |
  require(witness("strict"; $pass | .[0].scores[63] = 30) ==
    [{group:0,offset:31},{group:1,offset:31}]; "planted group 63 rival") |
  {strict_pass:true, negative_cycle:true, dual_tie:true, stable_only_win:true, group_63_rival:true};
if $ARGS.named.mode == "finite" then finite
else
  require(length == 12 and (map(.arm)|unique) == ["active","frozen","sham"]; "invalid arms") |
  group_by(.arm) |
  {method:"additive post-score integer offsets, ordinary hierarchy, all 64 coarse groups",
   bos_slot:$ARGS.named.bos,
   arms:map(.[0].arm as $arm | map(raw_row) | sort_by(.id) | shape |
     . as $rows |
     {arm:$arm, fine_gaps_q15:map(.fine_gap), elections:[evaluate("strict"; $rows), evaluate("stable"; $rows)]})}
end
