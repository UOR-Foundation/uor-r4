def n(f):map(select(f))|length;
def hist(f):group_by(f)|map({value:(.[0]|f),n:length});
def count:
 {n:length,admitted:n(.admitted),retried:n(.retry),literal_exact:n(.p.exact),physical_exact:n(.p.physical),opened:n(.p.opened),home_entry:n(.p.entered),home_period:n(.p.copied),
 gain:n(.p.physical and (.b.physical|not)),loss:n(.b.physical and (.p.physical|not)),
 later:n(.p.wrong!=null and .b.wrong!=null and .p.wrong[0]>.b.wrong[0]),
 earlier:n(.p.wrong!=null and .b.wrong!=null and .p.wrong[0]<.b.wrong[0]),
 literal_errors:(map(select(.p.wrong!=null))|hist(.p.wrong)),
 source_errors:(map(select(.p.physical_wrong!=null))|hist([.p.physical_wrong[0],.p.physical_wrong[1],.p.physical_wrong[2]])),
 no_output_first_due:(map(select(.admitted|not))|hist(.first_expected_token))};
(.[0]|INDEX(.id)) as $bs |
map(. as $arm|{arm:.[0].arm,ordinary_exact:n(.ordinary_exact),source:hist(.home),phases:[0,-1]|map(. as $i|[$arm[]|. as $r|.+{p:.passes[$i],b:$bs[.id].passes[$i]}]|
 {phase:(if $i==0 then "initial" else "returned" end),all:count,home:(map(select(.stop=="home"))|count),stop:(map(select(.stop=="stop"))|count)})})
