# jq -es -f audit-source-offset.jq evidence/train-dev.jsonl
# Retrospective arithmetic on DEV margins. No model or test data needed.
[.[] | select(.event == "pair" and .split == "dev")]
| if length != 80 then error("expected 80 DEV pair rows") else . end
| group_by([.seed,.arm])
| map(
    . as $rows
    | group_by(.article)
    | if length != 4 or any(.[]; length != 2 or (map(.reversed)|sort) != [false,true])
      then error("incomplete source orders") else . end
    | if any(.[][]; .d_twice != (.m_a + .m_b) or ((.alignment_raw > 0) != (.d_twice > 0)))
      then error("unexpected margin sum or quantized/raw sign difference") else . end
    | {seed:$rows[0].seed, arm:$rows[0].arm, articles:length,
       strictly_positive_sum_both_orders:map(select(all(.[]; .d_twice > 0)))|length,
       strictly_positive_sum_orders:[$rows[]|select(.d_twice > 0)]|length,
       native_reciprocal_both_orders:map(select(all(.[]; .m_a > 0 and .m_b > 0)))|length})
