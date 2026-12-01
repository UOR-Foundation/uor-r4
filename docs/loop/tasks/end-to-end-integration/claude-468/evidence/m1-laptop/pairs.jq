# [claude] claude-468: classes each pair (k, k+1) of classes.jq's rows.
# input: classes.jq's output (order-classes.json)
[ range(0; length; 2) as $i | .[$i] as $a | .[$i+1] as $b
  | ([$a, $b] | map(select(.reply == "asked fact")) | length) as $right
  | if $right == 2 then "both right"
    elif $a.text == $b.text then (if $right == 1 then "same reply, one right" else "same reply, none right" end)
    elif $right == 1 then "different, one right"
    else "different, none right" end ]
| group_by(.) | map({class: .[0], pairs: length})
