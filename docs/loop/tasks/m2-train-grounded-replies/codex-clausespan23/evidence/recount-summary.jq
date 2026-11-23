def hist: group_by(.)|map({value:.[0],n:length});
def profile:
  {rows:length,correct:map(select(.read==.owed))|length,miss:map(select(.read==null))|length,
   wrong_bit:map(select(.read!=null and .read!=.owed))|length,
   right_branch:map(select(.actual==.expected))|length,exact:map(select(.exact))|length,
   retries:map(.retries)|add};
def movement($a;$b):
  if $a.wrong==$b.wrong then "unchanged" elif $b.exact then "exact gained"
  elif $a.exact then "exact lost" elif $a.wrong[0]<$b.wrong[0] then "later"
  elif $a.wrong[0]>$b.wrong[0] then "earlier" else "same offset, different token" end;
def compare($x;$y):
  map(.[$x] as $a | .[$y] as $b | {location:$a.location,owed:$a.owed,
    family:$a.family,scope:$a.scope,job:$a.job,prior:$a.read,next:$b.read,from:$a.wrong,to:$b.wrong,
    move:movement($a;$b)}) |
  {bit_flips:map(select(.prior!=.next)|[.location,.owed,.prior,.next])|hist,
   recovered:map(select(.prior==null and .next==.owed)|[.family,.scope,.job,.owed])|hist,
   movement:map(.move)|hist,errors:map(select(.move!="unchanged")|[.from,.to])|hist};
. as [$native,$correct,$neutral] | [$native,$correct,$neutral]|map(INDEX(.id)) as $arms |
[$native[]|.id as $id | [$arms[]|.[$id]]] as $joined |
if any($joined[];any(.[]; .==null)) then error("missing arm") else
{profiles:[$native,$correct,$neutral]|map({total:profile,
  locations:group_by(.location)|map({location:.[0].location,metrics:profile}),
  pairs_both_exact:group_by(.pair)|map(select(length==2 and all(.[];.exact)))|length}),
 native_to_correct:($joined|compare(0;1)),native_to_neutral:($joined|compare(0;2)),
 correct_failures:($correct|map(select(.wrong!=null)|[.wrong[1:],.order,.terminal_action])|hist),
 correct_unbound:($correct|map(select(.read==null)|[.location,.scope,.job,.family,.status])|hist)}
end
