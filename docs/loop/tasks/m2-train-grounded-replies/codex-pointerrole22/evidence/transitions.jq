def hist: group_by(.)|map({value:.[0],n:length});
def event:
 if .==null then null else {index,expected,actual,source:.step.source,entry:.step.entry,stock:.step.stock_token,form:.step.form} end;
def grouped($arm):
 group_by([.ending,.intent]) | map({ending:.[0].ending,intent:.[0].intent,rows:length,
   moved:([.[]|.native.returned.first_wrong.index as $n|.[$arm].returned.first_wrong.index as $t|
    if $n==null and $t==null then "kept_exact" elif $n!=null and $t==null then "resolved" elif $n==null then "new_error"
    else $t-$n end]|hist),
   actual_winner:([.[]|.[$arm].returned.target|{winner,token:.realized.emitted,source_role}]|hist),
   first_wrong_relative_to_target:([.[]|.[$arm].returned as $p|select($p.first_wrong!=null)|{
     delta:($p.first_wrong.index-$p.target.index),expected:$p.first_wrong.expected,actual:$p.first_wrong.actual,
     entry:$p.first_wrong.step.entry,form:$p.first_wrong.step.form}]|hist)});
{native:grouped("native"),block:grouped("block"),assistant:grouped("assistant"),
 same_block_and_control_reply:([.[]|select(.block.returned.reply==.assistant.returned.reply)]|length),
 same_block_and_control_error:([.[]|select((.block.returned.first_wrong|event)==(.assistant.returned.first_wrong|event))]|length),
 block_and_control_terminal:([.[]|{ending,block:.block.returned.terminal,assistant:.assistant.returned.terminal}]|hist)}
