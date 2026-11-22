def ensure($ok; $message): if $ok then . else error($message) end;
def emitted($pass; $lookup):
  $pass.steps[$lookup.decision.index] as $step |
  [$lookup.emitted_token, $lookup.emitted_source] == [$step.emitted, $step.source];
def readback($prompt; $pass; $lookup):
  $lookup.decision.index as $index |
  ($prompt + $pass.reply[:$index])[$lookup.emitted_source] == $lookup.emitted_token;
def candidate($entry):
  first(.[] | select(.entry == $entry));
def lookup_index($pass): $pass.form_order.event.decision.index;
[2,7,0,0,0] as $pointer |
[1,0,0,0,1541] as $literal |
($block[0]|INDEX(.id)) as $blocks |
($assistant[0]|INDEX(.id)) as $controls |
($question[0]|INDEX(.id)) as $questions |
ensure(length==384 and ($blocks|length)==384 and ($controls|length)==384 and
       ($questions|length)==384; "historical rows") |
[.[] as $row | $row.id as $id |
 $blocks[$id] as $br | $controls[$id] as $ar |
 ensure($row.prompt==$br.prompt and $row.prompt==$ar.prompt; "prompt diff: "+$id) |
 ensure(($row.baseline.passes|length)==($br.baseline.passes|length) and
        ($row.baseline.passes|length)==($ar.baseline.passes|length); "pass count: "+$id) |
 range(0; ($row.baseline.passes|length)) as $ordinal |
 $row.baseline.passes[$ordinal] as $n |
 $br.baseline.passes[$ordinal] as $b |
 $ar.baseline.passes[$ordinal] as $a |
 lookup_index($n) as $index |
 $n.form_order.event as $ne | $b.form_order.event as $be | $a.form_order.event as $ae |
 ensure($index!=null and $index==lookup_index($b) and $index==lookup_index($a); "lookup index: "+$id) |
 ensure($n.steps[:$index]==$b.steps[:$index] and $n.steps[:$index]==$a.steps[:$index]; "prefix changed: "+$id) |
 $questions[$id] as $q |
 ensure($ne.user_span==[$q.question_start,$q.question_end] and
        $ne.user_span==$be.user_span and $ne.user_span==$ae.user_span and
        $row.prompt[$q.question_start:$q.question_end]==$q.question_token_ids; "question span: "+$id) |
 $ne.rows[$ne.winner.row] as $native_row |
 $be.rows[$be.winner.row] as $blocked_row |
 $ae.rows[$ae.winner.row] as $assistant_row |
 ($native_row.prior|candidate($pointer)) as $p |
 ($native_row.prior|candidate($literal)) as $l |
 ($assistant_row.effective|candidate($pointer)) as $m |
 ($assistant_row.effective|candidate($literal)) as $kept |
 ensure($native_row.prior==$blocked_row.prior and $native_row.prior==$assistant_row.prior; "prior row changed: "+$id) |
 ensure($ne.winner.entry==$pointer and $ne.emitted_source==($row.prompt|length)-8 and
        $ne.emitted_source >= $ne.user_span[0] and $ne.emitted_source < $ne.user_span[1] and
        emitted($n;$ne) and readback($row.prompt;$n;$ne); "native pointer read: "+$id) |
 ensure(($blocked_row.blocked_slots|index($p.slot))!=null and
        all($blocked_row.effective[]; .slot != $p.slot or (.entry[0]==0 and .token==null and .source==null)) and
        $be.winner.entry==$literal and
        $be.emitted_token==$l.token and $be.emitted_source==null and emitted($b;$be);
        "selection or same-token provenance survived the block: "+$id) |
 ensure($ae.winner.entry==$pointer and $assistant_row.bound_slot==$p.slot and
        [$p.slot,$p.entry,$p.rank,$p.right,$p.wrong]==[$m.slot,$m.entry,$m.rank,$m.right,$m.wrong] and
        $l==$kept and [$p.right,$p.wrong]==[$l.right,$l.wrong]; "control candidate evidence: "+$id) |
 ensure($ae.assistant_sentence[0]==($row.prompt|length) and $ae.assistant_address==($row.prompt|length)+1 and
        $ae.assistant_address<$ae.assistant_sentence[1] and
        $a.reply[($ae.assistant_sentence[1]-($row.prompt|length)-1)]==16 and
        $ae.assistant_back==($row.prompt|length)+$index-$ae.assistant_address-1 and
        $ae.emitted_source==$ae.assistant_address and $ae.emitted_token==$l.token and
        $ae.assistant_in_trained_family==($ae.assistant_back<16) and
        $ae.assistant_native_addressable==false and
        emitted($a;$ae) and readback($row.prompt;$a;$ae); "control physical read: "+$id) |
 {retry:$n.empty_read, pointer_id:$p.token, same_token:($p.token==$l.token),
  assistant_back:$ae.assistant_back, assistant_in_trained_family:$ae.assistant_in_trained_family}
] | ensure(length==640; "historical passes") |
{passes:length, retry:([.[]|select(.retry)]|length), native_same_token:([.[]|select(.same_token)]|length),
 native_terminal_id_counts:(group_by(.pointer_id)|map({id:.[0].pointer_id,passes:length})),
 assistant_back_distances:(map(.assistant_back)|unique), assistant_native_family:([.[]|select(.assistant_in_trained_family)]|length)}
