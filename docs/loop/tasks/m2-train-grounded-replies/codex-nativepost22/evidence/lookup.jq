def hist:group_by(.)|map({v:.[0],n:length});
($gold[0]|INDEX(.id)) as $gs|
map(. as $row|($gs[$row.id] // error("missing gold")) as $g|.baseline.passes[0] as $p|$p.third_period as $t|$t.native_read as $n|
 {id,pair:$g.pair,wording:$g.wording,intent:$g.intent,ending:$g.ending,
  reached:($t!=null),expected:$g.gold[$t.original_lookup.index//0],token:$t.actual_token,
  promoted:$n.promoted_forms,ordinary:$n.ordinary_forms,effective:$n.effective_forms,
  ladder:($n.ladder|if .==null then null else {winner,rows,token,order:.output_order,copy_token} end),
  window:$n.ladder.window,lexical:($n|del(.promoted_forms,.ordinary_forms,.effective_forms,.inventory,.ladder,.proposal_source,.proposal_source_witness,.proposal_token)),
  selected:$t.original_lookup.winner,present:([$t.original_lookup.rows[]?|select(.present)]|length),
  downstream:$p.fourth_home.gate.status,home_source:$p.fourth_home.span.start,
  exact:($p.terminal=="eos" and $p.reply==$g.gold),terminal:$p.terminal} )
