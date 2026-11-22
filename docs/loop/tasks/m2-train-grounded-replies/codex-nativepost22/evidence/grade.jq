def check($ok;$msg): if $ok then . else error($msg) end;
def firstdiff($a;$b):first(range(0;([$a,$b]|map(length)|max)) as $i|select($a[$i]!=$b[$i])|$i)//null;
def query: if .==null then null else
  {forms,original_forms,history,ahead,state,empty_read,reads,outcome,winner,lookup_cursor,incoming_cursor,
   rows_searched:(.rows|length),rows_present:([.rows[]|select(.present)]|length)} end;
def grade($p;$g):
 . as $pass|.third_period as $third|($third.original_lookup.index // null) as $at|
 firstdiff(.reply;$g.gold) as $i|($p+.reply) as $tape|
 check(.reply==[.steps[].emitted] and all(.steps[];.source==null or (.source>=0 and .source<($p|length)+.index and $tape[.source]==.emitted));"step/tape")|
 check(if $third==null then true else (.job_copy.release.index+1)==$at and .job_copy.release.token==16 end;"release/boundary")|
 {exact:(.reply==$g.gold and .terminal=="eos"),terminal,reply,unresolved:[.miss_events[]|select(.resolution=="unresolved")|{index,form,entry}],
  first_wrong:(if $i==null then null else {offset:$i,expected:$g.gold[$i],emitted:.reply[$i],action:.steps[$i].action,source:.steps[$i].source} end),
  boundary:$at,release:.job_copy.release,action:.steps[$at//0].action,
  at_token:(if $at==null then null else .reply[$at] end),expected_at:(if $at==null then null else $g.gold[$at] end),
  policy:$third.policy,original:($third.original_lookup|query),selected:(($third.state_lookup//$third.original_lookup)|query),
  evidence:.direct_retry_evidence.policy,copy:.job_copy.mode,placements:($third.placements|length),
  before:(if $at==null then null else [.steps[:$at][]|[.raw,.source,.emitted]] end)};
($gold[0]|INDEX(.id)) as $by|
map(. as $r|$by[.id] as $g|check($g!=null;"missing gold")|
 .baseline.passes as $ps|check((($ps|length)==1 or ($ps|length)==2) and (.baseline.reply==$ps[-1].reply)
   and ($ps[0].unresolved_missed==(($ps|length)==2)) and ($ps[0].discarded==(($ps|length)==2)) and ($ps[-1].discarded==false);"actual retry")|
 {id,pair:$g.pair,ending:$g.ending,intent:$g.intent,wording:$g.wording,question:$g.question,
 passes:[$ps[]|grade($r.prompt;$g)]})
