def n(f):map(select(f))|length;
def hist:group_by(.)|map({value:.[0],n:length});
def summarize:
 {n:length,correct_opener:n(.opener_ok),complete_first:n(.first.authenticated),
  complete_two:n(.first.authenticated and .second.authenticated),exact:n(.exact),wrong:(map(.wrong)|map(select(.!=null))|hist)};
[.[]|{id,order,matched:.arms[if .order=="job_first" then "job" else "home" end][-1],
 crossed:.arms[if .order=="job_first" then "home" else "job" end][-1]}]|
 {matched:(map(.matched)|summarize),crossed:(map(.crossed)|summarize)}
