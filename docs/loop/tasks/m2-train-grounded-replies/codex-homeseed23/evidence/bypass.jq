def hist: group_by(.)|map({value:.[0],n:length});
def piece: if .==1 then "<EOS>" else $tokens[0][.]|implode end;
def witness: {id,passes:[.baseline.passes[]|{terminal,hand:.home_handoff.event,gate:.home_gate,entry:.home_entry,steps:
 [.steps[:13][]|{index,piece:(.emitted|piece),source,kind,action}]}]};
($truth[0]|INDEX(.id)) as $t |
map(select(.baseline.empty_read_retry)) |
{retried:length, facts:(map($t[.id].fact_id)|hist),
 first_entry_action:(map(.baseline.passes[0].home_entry.action)|hist),
 retry_entry_action:(map(.baseline.passes[-1].home_entry.action)|hist),
 retry_gate_opener_matched:(map(.baseline.passes[-1].home_gate.opener_matched)|hist),
 retry_entry_eligible:(map(.baseline.passes[-1].home_entry.eligible)|hist),
 retry_reads_foil:map(select(.baseline.passes[-1].home_entry.actual_source==$t[.id].foil_entry_start))|length,
 example:(.[0]|witness)}
