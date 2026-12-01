# jq -s -f mention-order.jq cases/cases.jsonl
# The final two clauses each end in one of the two scope words.
map(. as $r | (.messages[-1].content | [scan("\\b(?:one|both)\\b";"i")|ascii_downcase] | .[-2:]) as $words
    | if ($words|sort)!=["both","one"] then error("missing opposed scope words") else
      {pair, condition, order:(if .affirmative_clause_first then "request_first" else "rejection_first" end),
       first_correct:(($words[0]=="one") == (.condition=="stop")),
       last_correct:(($words[1]=="one") == (.condition=="stop"))} end)
| group_by(.pair) | map(if length!=2 then error("incomplete pair") else
    {pair:.[0].pair,order:.[0].order,first:all(.[];.first_correct),last:all(.[];.last_correct)} end)
| {pairs:length,first_mention_both_correct:(map(select(.first))|length),
   last_mention_both_correct:(map(select(.last))|length),by_order:group_by(.order)
   |map({order:.[0].order,pairs:length,first:(map(select(.first))|length),last:(map(select(.last))|length)})}
