# Descriptive diagnosis of frozen scores and actual native steps.
def freqs: group_by(.)|map({value:.[0],n:length})|sort_by(-.n,.value);
($raw[0].rows|INDEX(.id)) as $trace|($ref[0].rows|INDEX(.id)) as $refs|
($v[0].model.vocab|to_entries|map({key:(.value|tostring),value:.key})|from_entries) as $vocab|
def token($id): if $id==null then null else $vocab[($id|tostring)] end;
def site($i;$n): if $i==null then "complete" elif $i<3 then "opening" elif $i<$n-2 then "value"
   elif $i==$n-2 then "source period" elif $i==$n-1 then "after period, expected EOS" else "extra" end;
[.[]|select(.reached)|. as $g|$trace[.id] as $r|$refs[.id] as $w|
 ($r.passes[-1]//{}) as $p|(.ret.wrong//{}) as $wrong|$p.steps[($wrong.i//-1)] as $bad|
 {id,pair,request,answerable,role,span,binding,first_failure,exact:.ret.exact,
 copied:.ret.copy_through_period,attempts:(.attempts|length),retained:$r.terminal,
 decision:(if .answerable|not then "missing fact" elif .abstain then "withheld at entry" else site($wrong.i;($w.expected|length)) end),
 i:$wrong.i,want:token($wrong.expected),got:token($wrong.emitted),first_read:.ret.address_error,
 matched_value_wrong_source:(.ret.address_error!=null and .ret.address_error.expected==.ret.address_error.emitted),
 form:(if $wrong.i!=null then $bad.form else null end), action:(if $wrong.i!=null then $bad.action else null end),
 source:(if $wrong.i!=null then $bad.source else null end),is_original:(if $bad.source==null then null else ($w.user_ranges|any(.[];.[0]<=$bad.source and .[1]>$bad.source)) end)}] as $g|
{score_eligible:($g|map(select(.answerable))|length),
 phases:($g|map(select(.answerable)|.decision)|freqs),
 first_token:($g|map(select(.answerable and .i!=null)|{offset:.i,want,got})|freqs),
 postperiod:($g|map(select(.answerable and .decision=="after period, expected EOS")|{form,action,got})|freqs),
 pair_role:(group_by(.pair)|map(select(all(.[];.reached))|map({request,role})|sort_by(.request)|map(.role))|freqs),
 equal_token_bad_address:($g|map(select(.matched_value_wrong_source))|length),
 examples:($g|group_by([.request,.first_failure,.decision,.got])|map(.[0]))}
