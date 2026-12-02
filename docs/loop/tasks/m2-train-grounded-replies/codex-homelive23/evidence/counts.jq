def n(f):map(select(f))|length;
def count:
  {n:length,exact:n(.p.physical),tokens_exact:n(.p.exact),retries:n(.retry),opened:n(.p.opened),live:n(.p.live),
   addressed_live:n(.p.assistant_live),in_word:n(.p.in_word),home_entry:n(.p.entered),home_period:n(.p.copied),
   gain:n(.p.physical and (.b.physical|not)),loss:n(.b.physical and (.p.physical|not)),
   later:n(.b.wrong!=null and .p.wrong!=null and .p.wrong[0]>.b.wrong[0]),
   earlier:n(.b.wrong!=null and .p.wrong!=null and .p.wrong[0]<.b.wrong[0]),
   changed_at_same:n(.b.wrong!=null and .p.wrong!=null and .p.wrong[0]==.b.wrong[0] and .p.wrong!=.b.wrong),
   first_errors:(map(select(.p.wrong!=null))|group_by(.p.wrong[1:])|map({tokens:.[0].p.wrong[1:],n:length,offsets:map(.p.wrong[0])|unique}))};
(.[0]|INDEX(.id)) as $bs|
map(. as $rows | {arm:.[0].arm,ordinary_count:n(.ordinary_exact), phases:([0,-1]|map(. as $i |
  [$rows[] | . as $r | . + {p:.passes[$i],b:$bs[.id].passes[$i]}] |
  {phase:(if $i==0 then "initial" else "returned" end),all:count,
   stop:(map(select(.stop=="stop"))|count),home:(map(select(.stop=="home"))|count),
   baseline_missing_live:(map(select(.b.opened and .b.wrong!=null and .b.wrong[0]==.b.gate+1 and .b.wrong[1]==2097 and .b.wrong[2]==null))|count),
   baseline_exact:(map(select(.b.physical))|count)}))})
