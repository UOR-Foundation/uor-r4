def hist:group_by(.)|map({value:.[0],n:length});
def compare($raw;$a;$b):
 [($raw[0]|keys[]) as $id|$raw[$a][$id].attempts as $x|$raw[$b][$id].attempts as $y|
 {same_start:($x[0].first==$y[0].first),same_ends:($x[-1].first==$y[-1].first),
  same_intake:($x[0].pending==$y[0].pending and $x[-1].pending==$y[-1].pending),
  same_path:($x==$y)}]|
 {from:$a,to:$b,counts:map([.same_start,.same_ends,.same_intake,.same_path])|hist};
. as $raw|[compare($raw;0;1),compare($raw;0;2),compare($raw;0;3),compare($raw;1;2),compare($raw;1;3),compare($raw;2;3)]
