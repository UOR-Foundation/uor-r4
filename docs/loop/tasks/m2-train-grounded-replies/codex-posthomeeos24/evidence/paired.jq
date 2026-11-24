def count(f): map(select(f)) | length;
def hist(f): map(f) | group_by(.) | map({value:.[0], n:length}) | sort_by(-.n, .value);
def token($p): $p.wrong | if .==null then "exact token sequence" else .got_text//"missing next token" end;
def delta:
  {n:length, gained:count(.after.exact and (.before.exact|not)),lost:count(.before.exact and (.after.exact|not)),
   first_wrong_moved:count([.before.wrong.offset,.before.wrong.expected,.before.wrong.got]!=[.after.wrong.offset,.after.wrong.expected,.after.wrong.got]),
   next_at_home:hist([.before.home_next_text,.after.home_next_text]),
   first_wrong_transitions:hist([.before.wrong.phase,token(.before),.after.wrong.phase,token(.after)]),
   examples:(group_by([.before.wrong.phase,token(.before),.after.wrong.phase,token(.after)])|
     map(sort_by(.id)|.[0]|{id,pair,job,home,home_period_output:.after.home_period_output,
       before:.before.wrong,after:.after.wrong,before_exact:.before.exact,after_exact:.after.exact}))};
($previous[0].rows|INDEX(.id)) as $n |
if ([.rows[].id]|sort)!=($n|keys) then error("invalid arm match") else . end |
[.rows[]|{id,pair,action,job,home,before:$n[.id].returned,after:.returned}] as $rows |
{actions:($rows|group_by(.action)|map({action:.[0].action,delta:delta})),all:($rows|delta)}
