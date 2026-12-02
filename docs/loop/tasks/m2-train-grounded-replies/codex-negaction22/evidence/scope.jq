def hist:group_by(.)|map({value:.[0],n:length});
def n(f):map(select(f))|length;
def ballot($p):[$p.vote.written,$p.vote.used,$p.vote.winner,$p.at_token,$p.exact];
($labels[0]|INDEX(.id)) as $ann|
map(. as $r|$ann[.id] as $label|
 if $label==null or $label.pair_id!=.pair or $label.intent!=.intent then error("annotation id or pair") else . end|
 {id,pair,wording,intent,ending,label:$label,arms:(.arms|with_entries(.value|=last))})|
group_by([.wording,.intent])|
map(.[0] as $sample|{wording:$sample.wording,intent:$sample.intent,family:$sample.label.family,
  clause:$sample.label.clause.text,negator:$sample.label.negator,authored_action:$sample.label.action,
  governs:$sample.label.governs_action,n:length,
  arms:[("clause","unsigned","global","bound") as $a|
    {arm:$a,ballots:(map(ballot(.arms[$a]))|hist),errors:([.[]|.arms[$a]|select(.first_wrong)|.first_wrong.offset-.boundary]|hist),
     disposition:(map(.arms[$a].vote.interpretation.disposition)|hist)}],
  example:{id:$sample.id,pair:$sample.pair,ending:$sample.ending,history:$sample.label.history_tokens,
   label:$sample.label,baseline:($sample.arms.clause|{boundary,first_wrong,ballot:ballot(.)}),
   bound:($sample.arms.bound|{boundary,first_wrong,ballot:ballot(.),interpretation:.vote.interpretation})}})
