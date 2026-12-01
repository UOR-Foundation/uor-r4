# Consume cold captures whose full equality to the physical path the scorer verified.
def common($a;$b):
  ([range(0;([($a|length),($b|length)]|min)) as $i | select($a[$i]!=$b[$i]) | $i][0]
   // ([($a|length),($b|length)]|min));
def wrong($row;$target):
  common($row.emitted;$target) as $n
  | if $n==($target|length) and $row.emitted==$target and $row.stop=="eos" then null
    else {offset:$n,expected:$target[$n],emitted:$row.emitted[$n],stop:$row.stop} end;
def counts: group_by(.) | map({key:(.[0]|tostring),value:length}) | from_entries;
def load($arm;$capture):
  ($capture.rows|INDEX(.id|tostring)) as $rows
  | [$roster[0].pairs[] as $p
     | ($rows[$p.a.id|tostring]) as $a | ($rows[$p.b.id|tostring]) as $b
     | if $a==null or $b==null then error("missing selected cold row") else . end
     | {pair:$p.pair, shared_reply_prefix:common($a.emitted;$b.emitted),
        identical_reply:($a.emitted==$b.emitted and $a.stop==$b.stop),
        rows: [[$p.a,$p.b,$a],[$p.b,$p.a,$b]]|map(
          {id:.[0].id, own:wrong(.[2];.[0].expected),partner:wrong(.[2];.[1].expected)})}]
  | . as $pairs
  | {arm:$arm,pairs:$pairs,shared_reply_prefix_histogram:([$pairs[].shared_reply_prefix]|counts),
     identical_pair_replies:([$pairs[]|select(.identical_reply)]|length),
     first_expected_distinct_pairs:([$roster[0].pairs[]|select(.a.expected[0]!=.b.expected[0])]|length),
     own_first_wrong:([$pairs[].rows[].own|if .==null then "exact" else (.offset|tostring) end]|counts)};
if $grade[0].ordinary_physical_agreement_rows != 48 then error("grade must verify 48 cold rows") else . end
| [load("frozen";$frozen[0]),load("true";$truth[0]),load("exchanged";$exchanged[0])]
| map(. as $r | if ([.own_first_wrong|to_entries[]|select(.key!="exact")]|from_entries)
                     == $grade[0].arms[$r.arm].own.first_wrong_offsets
                  and (.own_first_wrong.exact // 0) == $grade[0].arms[$r.arm].own.exact
                  then . else error("independent row offsets disagree with grade") end)
