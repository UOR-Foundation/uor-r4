# Select only from the sealed predecessor, before running any current panel row.
($packet[0].cases|INDEX(.id)) as $rows |
[.[] | . as $raw | $rows[.id] as $row |
 .baseline.passes[-1] as $pass |
 $pass.role_handoff.pending_action as $pending |
 $pending.reader_inference as $reader |
 $pending.opportunity as $gate |
 (first($reader.locator.candidates[]|select(.span==$reader.locator.selected_span)).scope_gate.opening_tuple // null) as $tuple |
 ($pass.steps[$gate.index // 0]) as $at |
 {id,condition:$row.condition,carrier:$row.carrier,terminal:$row.terminal_action,
  native_truth:$tuple.native_result,applied_truth:$tuple.applied_result,truth:$row.truth,
  known_reference:($row.gold!=null), read:$reader.consumption.consumed_bit,
  crossing:($gate!=null and $at.form==123 and $at.entry==[3,0,0,0,0] and
    $at.incoming_cursor==$gate.second_period.source and $at.lookup_cursor==$gate.second_period.source and
    $at.stock_source==$gate.second_period.source+1),
  foil:($row.prompt[$row.bounds.job[0]]==$row.prompt[$row.bounds.home[0]]),
  reached:($gate!=null),retry:(.baseline.passes|length==2),
  exact:($row.gold!=null and $pass.reply==$row.gold and $pass.terminal=="eos")}] as $w |
[
  ($w|map(select(.condition=="bound" and .truth==false and .applied_truth==false and .native_truth==null and .read==null
     and (.carrier=="held_a" or .carrier=="held_b"))) |
     group_by([.carrier,.terminal]) | map(sort_by(.crossing|not)|first+{fixture:"held_verified_false"}))[],
  ($w|map(select(.read==true and .crossing and .foil))|sort_by(.id)|.[0:2]|map(.+{fixture:"active_repeat_foil"}))[],
  ($w|map(select(.read==false and .exact))|group_by(.terminal)|map(first+{fixture:"legitimate_retained"}))[],
  ($w|map(select(.read==null and .applied_truth==null and .reached and (.known_reference|not)))|
     group_by(.crossing)|map(first+{fixture:"unresolved"}))[],
  ($w|map(select(.retry and (.known_reference|not)))|.[0:1]|map(.+{fixture:"before_gate_retry"}))[]
] |
if ([.[]|select(.fixture=="held_verified_false")|[.carrier,.terminal]]|sort)==
  [["held_a","home"],["held_a","stop"],["held_b","home"],["held_b","stop"]]
  and ([.[]|select(.fixture=="active_repeat_foil")]|length)==2
  and any(.[];.fixture=="legitimate_retained")
  and any(.[];.fixture=="unresolved" and .crossing)
then . else error("Historical finite controls cannot exercise both held verified-false families and true foil") end
