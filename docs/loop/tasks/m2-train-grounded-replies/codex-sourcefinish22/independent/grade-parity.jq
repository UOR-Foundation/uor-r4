def require($ok;$why): if $ok then . else error($why) end;
def independent_pass:
  {reply,exact,terminal,prefix_exact,at:.actual_target,winner:.winner.form,release:.period,branch:.winner.token,
   wrong:(if .wrong==null then null else [.wrong.offset,.wrong.expected,.wrong.actual] end)};
def primary_pass: {reply,exact,terminal,prefix_exact,at,winner,release,branch,wrong};
($primary[0]|INDEX(.id)) as $rows |
require(length==($rows|length);"same grade row census") |
map(. as $r | $rows[$r.id] as $other |
   require($other!=null and [$r.stratum,$r.order,$r.wording,$r.ending,($r.fourth_role // "stop")]==
     [$other.stratum,$other.order,$other.wording,$other.ending,$other.fourth] and
     ($r.passes|map(independent_pass))==($other.passes|map(primary_pass));
     "grade disagrees with independently reduced token tape for "+$r.id)) |
{arm:.[0].arm,rows:length,passes:(map(.passes|length)|add),agree:true}
