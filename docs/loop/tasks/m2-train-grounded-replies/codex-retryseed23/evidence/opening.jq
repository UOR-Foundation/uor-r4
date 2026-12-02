def decode: [.[]|$vocab[0][.]|implode]|join("");
map(select(.baseline.empty_read_retry) | . as $r|.baseline.passes[0].steps[2] as $s|
 ($s.source) as $a | ($r.prompt[$a:$r.home_locator.current_user[1]]|decode) as $tail |
 {id,index:$s.index,form:$s.form,source:$a,piece:($vocab[0][$s.emitted]|implode),tail:$tail}) |
{rows:length,final_question_source_tails:(group_by([.form,.piece,.tail])|map({form:.[0].form,piece:.[0].piece,tail:.[0].tail,rows:length})),example:.[0]}
