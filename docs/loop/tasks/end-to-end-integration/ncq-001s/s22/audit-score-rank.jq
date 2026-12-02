# Check rank of the unrounded 2 x 2 query/key score tables using archived rounded scores.
[.[] | select(.event == "grade" and (.split == "train" or .split == "dev"))]
| group_by([.split,.arm,.seed,.article,.reversed])
| map(
    sort_by(.side)
    | if map(.side) != [0,1] then error("expected both sides") else . end
    | [.[0].own_score, .[0].partner_score, .[1].partner_score, .[1].own_score] as $s
    | if any($s[]; floor != . or fabs > 33554432) then error("unsafe integer product in jq") else . end
    | ($s[0]*$s[3] - $s[1]*$s[2]) as $det
    | (([$s[] | fabs]|add) + 1) as $twice_error_bound
    | {split:.[0].split, arm:.[0].arm, seed:.[0].seed, article:.[0].article, reversed:.[0].reversed,
       determinant:$det, twice_error_bound:$twice_error_bound,
       nonsingular:((2*($det|fabs)) > $twice_error_bound),
       bound_ratio:((2*($det|fabs))/$twice_error_bound)})
| if length != 160 then error("expected 160 observations") else . end
| {by_split:(group_by(.split)|map({split:.[0].split,count:length,certified:(map(select(.nonsingular))|length)})),
   closest_to_bound:min_by(.bound_ratio)}
