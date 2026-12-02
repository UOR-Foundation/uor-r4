def view: {exact,exact_physical,wrong,reply,terminal,first_two,opener_ok,branch_ok,retry,discarded,
           slots:(.slots|map({role,text,physical,start,end})),
           pending:(.pending|{bit,inference,opportunity,repeated_period,terminal,status,intervention,opening,reads,reader_inference})};
def setup: {order,owed,terminal_action,repeat_wording,variant,repeat_pair,wording_group,variant_pair};
. as [$primary,$independent] |
($primary|INDEX(.id)) as $by_id |
if ($primary|length)!=($by_id|length) or ($primary|length)!=($independent|length)
then error("primary case census") else . end |
[["native","reader","force_true","force_false","correct","swapped"][] as $arm |
 [$independent[] as $ours | $by_id[$ours.id] as $their |
  ($their.arms[$arm]|map(view)) as $theirs |
  ($ours.arms[$arm]|map(view)) as $verified |
  select(($their|setup)!=($ours|setup) or $theirs!=$verified) |
  {id:$ours.id,setup_diff:(($their|setup)!=($ours|setup)),
   fields:[range(0;([$theirs,$verified]|map(length)|max)) as $i |
     ((($theirs[$i] // {})+($verified[$i] // {}))|keys) as $keys |
     {phase:$i,fields:[$keys[]|select($theirs[$i][.]!=$verified[$i][.])]}]}
 ] as $diff |
 {arm:$arm,cases:($independent|length),mismatches:$diff}]
