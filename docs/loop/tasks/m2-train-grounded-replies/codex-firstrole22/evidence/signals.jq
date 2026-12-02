def inside($s;$bounds):$s!=null and $s.token_start>=$bounds[0] and $s.token_end<=$bounds[1];
def hist:group_by(.)|map({value:.[0],n:length});
($ann[0]|INDEX(.id)) as $labels|
map(. as $row|$labels[.id] as $g|if $g==null or $g.order_pair!=.pair then error("opening annotation join") else . end|
 .arms.inferred[-1].receipt as $r|$g.instruction.token_range as $bounds|
 {id,wording,stratum,order,mention,decision:$r.inferred,requested:$g.requested_first_role,recognized:$r.recognition,
  signals:[$r.signals[]|{relation,first,inside:(inside(.subject;$bounds) and inside(.anchor;$bounds) and (.counterpart==null or inside(.counterpart;$bounds))),
   has_annotated_role:(([.subject,.counterpart]|map(select(.!=null)|[.token_start,.token_end])) as $ss|any($g.mentions[];.token_range as $m|any($ss[];.==$m)))}],
  text:$g.instruction.text,opener:.arms.inferred[-1].first_opener,first_wrong:.arms.inferred[-1].wrong})|
 {signals:([.[].signals[]|[.inside,.has_annotated_role]]|hist),
  groups:(group_by([.stratum,.wording,.order])|map({stratum:first.stratum,wording:first.wording,order:first.order,mention:first.mention,
    example:first.text,n:length,decisions:(map([.decision,.requested,.recognized,.opener])|hist),
    support:([.[].signals[]|[.relation,.inside,.has_annotated_role]]|hist)}))}
