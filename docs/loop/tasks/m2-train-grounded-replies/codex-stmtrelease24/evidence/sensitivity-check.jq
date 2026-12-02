def n(f):map(select(f))|length;
($s[0].rows|INDEX(.id)) as $x|($normal[0].rows|INDEX(.id)) as $n|
($weakgrade[0]|INDEX(.id)) as $w|($fullgrade[0]|INDEX(.id)) as $f|
[.rows[]|select(.reached)|.id as $id|$x[$id] as $weak|$n[$id] as $full|
 if $weak.role!=$full.role or $weak.reader.evidence.question!=$full.reader.evidence.question or
    ($weak.span==$full.span and ($weak.reply!=$full.reply or $weak.passes!=$full.passes)) then
  error("changed fixed role/writer "+$id) else . end|
 {id:$id,role:.role,group:.conditions.family,present:.answerable,normal:$f[$id].original,weak:$w[$id].original,
    normal_exact:$f[$id].ret.exact,weak_exact:$w[$id].ret.exact,matched_same:($weak.span==$full.span)}]|
 {reached:length,role_evidence_equal:length,writer_equal_when_same_operand:n(.matched_same),
  roles:(map(select(.present))|group_by([.role,.group])|map({role:.[0].role,family:.[0].group,n:length,
   full_span:n(.normal),masked_span:n(.weak),full_exact:n(.normal_exact),masked_exact:n(.weak_exact),
   new_spans:n((.normal|not) and .weak),lost_spans:n(.normal and (.weak|not))}))}
