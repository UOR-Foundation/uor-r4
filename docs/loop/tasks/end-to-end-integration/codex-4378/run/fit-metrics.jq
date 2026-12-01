# Positive EOS-minus-advance distance favors advance. Strict correctness excludes ties.
split("\n") | map(select(length > 0) | split("\t") | map(tonumber))
| group_by((.[0]+1)/2|floor)
| map(if length!=2 or .[0][0]%2!=1 or .[1][0]!=.[0][0]+1
      then error("score rows do not form a complete pair")
      else . end)
| map({
    pair: ((.[0][0]+1)/2),
    stop_margin: (.[0][1]-.[0][2]),
    continue_margin: (.[1][1]-.[1][2]),
    stop_action: .[0][3], continue_action: .[1][3]
  })
| . as $pairs
| {pairs:$pairs, strict_both: (map(select(.stop_action==0 and .continue_action==1))|length),
   strict_stop: (map(select(.stop_action==0))|length),
   strict_continue: (map(select(.continue_action==1))|length),
   within_pair_direction: (map(select(.continue_margin>.stop_margin))|length)}
