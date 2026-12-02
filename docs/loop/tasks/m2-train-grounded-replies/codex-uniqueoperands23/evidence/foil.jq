($correct|INDEX(.id)) as $correct|($wrong|INDEX(.id)) as $wrong|
[.[]|. as $r|$correct[.id] as $a|$wrong[.id] as $b|select($a.referent!=null)|
 (.clauses[]|select(.activity=="primary")|.spans) as $p|(.clauses[]|select(.activity=="neutral")|.spans) as $q|
 def bounds:.token_range|{start:.[0],end:.[1]};
 if ($a.referent!=($p.referent_supply|bounds) or $a.relation!=($p.relation|bounds) or
     $b.referent!=($q.referent_supply|bounds) or $b.relation!=($q.relation|bounds)
     or $a.referent==$b.referent or $a.relation==$b.relation or $p.referent_supply.text!=$q.referent_supply.text
     or $p.relation.text!=$q.relation.text) then error("incorrect original offsets or literals: "+$r.id)
 else {id,condition,carrier,relation:$p.relation.text,opening:$p.referent_supply.text,
     identical_tokens:($p.relation.ids==$q.relation.ids and $p.referent_supply.ids==$q.referent_supply.ids),
     correct:$a,wrong:$b} end]|
{n:length,same_token_ids:map(select(.identical_tokens))|length,
 by_group:(group_by([.condition,.carrier])|map({k:[.[0].condition,.[0].carrier],n:length,
 same_ids:map(select(.identical_tokens))|length})),sample:(first(.[]|select(.condition=="bound" and .carrier=="held_a"
 and .relation=="no shorter than" and .identical_tokens))//null)}
