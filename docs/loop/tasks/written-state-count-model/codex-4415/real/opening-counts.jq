def ensure($ok;$msg): if $ok then . else error($msg) end;
def vote($slots;$words):
 [range(4) as $j| $slots[$j] as $s| if $s==255 or $s==null then 0 else $words[64*$j+$s] end];
def npos: map(select(.>0))|length;
def nneg: map(select(.<0))|length;
($words[0]) as $w | ($fit[0].event_slots_canonical_train_position_order) as $slots |
ensure(($w|length)==256 and ($slots|length)==72 and ($truth|length)==12;"bad fitted packet") |
[range(256) as $i | [ $slots[] | select(.[($i/64|floor)] == ($i%64)) ] | length*8] as $recount |
ensure($recount==$w;"published counters differ from charged device events") |
[range(12) as $i | $truth[$i] as $row |
 ensure($row.target_ids[0]==223;"opening changed") |
 ([ $device[]|select(.id==$row.id and .arm=="frequency-count-first") ] |
     ensure(length==1;"count capture join")|.[0].steps[0]) as $s |
 $s.frequency as $f | vote($slots[6*$i];$w) as $gold | vote($f.addresses;$w) as $rival |
 ensure($rival == $f.frequencies and ($rival|add)==$f.count_sum and ($rival|add)>=($gold|add);"raw counter verification failed") |
 {row:$i,elected_id:$s.id,gold:$gold,elected:$rival,delta:[range(4) as $b|$gold[$b]-$rival[$b]],
  gold_sum:($gold|add),elected_sum:($rival|add)}] as $obs |
{rows:$obs,margin_type:"gold minus elected in learned count units",bounds:{min:([$obs[]|.elected_sum-.gold_sum]|min),max:([$obs[]|.elected_sum-.gold_sum]|max)},
 strict_gold_losses:([$obs[]|select(.gold_sum<.elected_sum)]|length),
 equal_count_ties:([$obs[]|select(.gold_sum==.elected_sum)]|length),
 short_banks_for_gold:([$obs[]|.delta[0]+.delta[1]]|npos),
 short_banks_for_elected:([$obs[]|.delta[0]+.delta[1]]|nneg),
 long_banks_for_gold:([$obs[]|.delta[2]+.delta[3]]|npos),
 long_banks_for_elected:([$obs[]|.delta[2]+.delta[3]]|nneg)}
