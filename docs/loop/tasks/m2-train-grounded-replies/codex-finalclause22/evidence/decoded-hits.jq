def per_family:
 map(select(.negated_home_stop)|{wording,
   hits:[.hits[]|{vote,location,overlaps_negation:.on_negator,ids,
       bytes:(.ids|map($pieces[0][.])|add)}|.+{text:(.bytes|implode)}]})|
 group_by(.wording)|map({wording:first.wording,patterns:(group_by(.hits)|map({rows:length,hits:first.hits}))});
{whole:(.[0]|per_family),clause:(.[1]|per_family)}
