($raw[0].rows|INDEX(.id)) as $tr|($m[0]|INDEX(.id)) as $m|
def hist:group_by(.)|map({value:.[0],n:length})|sort_by(-.n,.value);
[.[]|select(.reached)|. as $g|$tr[.id] as $r|$r.reader.evidence as $e|
 {id,request,role,span,binding,answerable,status,first_failure,correct:(.role_grade=="correct"),
    source_decision:(if .role==null then null else $e[(.role+"_status")] end),
    decl: .conditions.declaration_family,rival:.conditions.rival,order:.conditions.order,
    emitted:(($r.reply|length)>0),first:($r.reply[0]),facts:$m[.id].context,question:$m[.id].question}] as $rows|
{by_presence:($rows|group_by(.answerable)|map({present:.[0].answerable,n:length,
 source:(map({binding,source_decision})|hist), by_role:(group_by(.request)|map({request:.[0].request,source:(map(.binding)|hist)}))})),
 wrong_missing:($rows|map(select((.answerable|not) and .emitted))|group_by([.rival,.binding])|
 map({rival:.[0].rival,binding:.[0].binding,n:length,example:.[0]})),
 missing_but_present:($rows|map(select(.answerable and .binding=="missing_span")|.source_decision)|hist),
 examples:($rows|map(select(.first_failure=="span"))|group_by([.request,.binding,.source_decision])|map(.[0]))}
