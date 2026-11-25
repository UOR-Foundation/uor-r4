def movement($before;$after):
  if $before.exact then
    if $after.exact then "kept_exact" else "lost_exact" end
  elif $after.exact then "became_exact"
  elif $after.wrong.offset>$before.wrong.offset then "later"
  elif $after.wrong.offset<$before.wrong.offset then "earlier"
  elif [$before.wrong.actual,$before.wrong.expected]==[$after.wrong.actual,$after.wrong.expected]
    then "same_error"
  else "same_offset_new_id" end;
def roll($changes;$pass): [$changes[]|.[$pass]]|group_by(.)|map({result:.[0],n:length});
def compact($p): {exact:.[$p].exact,wrong:.[$p].wrong,decision:(.[$p].decision|
  if .==null then null else {offset,expected,actual,prior_exact,physical_home,correct} end)};
def endpoint: {id,completion,order,wording,first:compact("first"),returned:compact("returned"),retry};
([.[]|select(.arm=="native")]|INDEX(.id)) as $native |
if any(.[];. as $c|$native[.id] as $b |$b==null or .earlier!=$b.earlier or .earlier_stop!=$b.earlier_stop
     or .expected_text!=$b.expected_text) then error("matched arm changed case, expected target or generated first turn") else . end |
{movement:(group_by(.arm)|map(. as $rows|[.[]|. as $c | $native[.id] as $b |
     {first:movement($b.first;$c.first),returned:movement($b.returned;$c.returned)}] as $changes|
     {arm:.[0].arm,issued:length,first:roll($changes;"first"),returned:roll($changes;"returned")})),
 pairs:(map(select(.completion!=null))|group_by(.pair)|map(. as $rows|{pair:.[0].pair,order:.[0].order,
    fact:.[0].fact,wording:.[0].wording,arms:(group_by(.arm)|map({
       key:.[0].arm,value:{members:map(endpoint),
          first:(length==2 and (map(.completion)|sort)==["continue","stop"] and all(.[];.first.exact)),
          returned:(length==2 and (map(.completion)|sort)==["continue","stop"] and all(.[];.returned.exact))}})|from_entries)}))}
