($s[0].rows|INDEX(.id)) as $raw|($ref[0].rows|INDEX(.id)) as $ref|
($b[0].rows|INDEX(.id)) as $b|($m[0]|INDEX(.id)) as $m|
($v[0].model.vocab|to_entries|map({key:(.value|tostring),value:.key})|from_entries) as $tok|
[.[]|select(.answerable and .reached and .ret.wrong_token.i==1)|
 . as $g|$ref[.id] as $w|$raw[.id].passes[-1].steps[1] as $step|$b[.id].prompt as $p|
 {id,request,question:$m[.id].question,form:$step.form,action:$step.action,source:$step.source,
    last_user:$w.user_ranges[-1],expected:$tok[($w.expected[1]|tostring)],emitted:$tok[($step.emitted|tostring)],
    expected_id:$w.expected[1],emitted_id:$step.emitted,following:$tok[($p[$step.source+1]|tostring)],
    at_final_question_word:($step.source!=null and $step.source==$w.user_ranges[-1][1]-2 and $tok[($p[$step.source+1]|tostring)]=="?"),
    environment:($p[$step.source-2:$step.source+3]|map($tok[tostring]))}] as $rows|
{rows:$rows,groups:($rows|group_by([.request,.question,.form,.action,.expected,.emitted,.at_final_question_word])|
 map({n:length,example:.[0]}))}
