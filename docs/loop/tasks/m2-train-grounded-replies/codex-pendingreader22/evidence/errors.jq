def hist:group_by(.)|map({value:.[0],n:length});
def wrong($p):if $p.wrong==null then {kind:"exact"}
 else {offset:$p.wrong[0],relative_to_second_read:(if $p.pending.opportunity.index==null then null else $p.wrong[0]-$p.pending.opportunity.index end),
 expected:$p.wrong[1],observed:$p.wrong[2]} end;
. as $rows|{by_arm:[("native","reader","correct","swapped") as $a|
 [ $rows[]|.arms[$a][-1] as $p|{error:wrong($p),cause:$p.pending.inference.status} ]|
 {arm:$a,by_position:map(.error)|hist,
  by_token_and_distance:map([.error.relative_to_second_read,.error.expected,.error.observed])|hist}],
 native_to_reader:[$rows[]|.arms.native[-1] as $x|.arms.reader[-1] as $y|
 {from:wrong($x),to:wrong($y),family:.repeat_wording,order,owed,terminal_action}]|
 group_by([.from.expected,.from.observed,.to.expected,.to.observed])|map({
 source:first.from|[.expected,.observed],dest:first.to|[.expected,.observed],n:length,
 affected:map([.family,.order,.owed,.terminal_action])|hist,offsets:map([.from.offset,.to.offset])|hist})}
