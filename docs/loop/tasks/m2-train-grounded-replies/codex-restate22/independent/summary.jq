def n($rows;filter): [$rows[]|select(filter)]|length;
def summarize($rows;$a;$phase):
  [$rows[]|.arms[$a][$phase]] as $p |
  {cases:($p|length),opening_correct:n($p;.opener_ok),two_physical:n($p;.first_two),
   gate:n($p;.pending.opportunity!=null),recognition:n($p;.pending.bit!=null),
   abstention:n($p;.pending.bit==null),right_branch:n($p;.branch_ok),eos:n($p;.terminal=="eos"),
   exact:n($p;.exact),exact_physical:n($p;.exact_physical),retry:n($p;.retry),
   missing_at_first_divergence:n($p;.wrong!=null and .wrong[2]==null)};
def arms: ["native","force_true","force_false","correct","swapped"];
def comparisons($rows;$phase):
  ($rows|group_by(.repeat_pair)) as $pairs |
  ($rows|group_by(.wording_group)) as $sets |
  [arms[] as $a |
   {arm:$a,repeat_pairs_all:n($pairs;all(.[];.arms[$a][$phase].exact_physical)),
    wording_quartets_all:n($sets;all(.[];.arms[$a][$phase].exact_physical)),
    new_exacts:n($rows;.arms.native[$phase].exact_physical==false and .arms[$a][$phase].exact_physical),
    native_exact_losses:n($rows;.arms.native[$phase].exact_physical and .arms[$a][$phase].exact_physical==false)}];
. as $rows |
{cases:length,
 phases:([0,-1]|map(. as $i|
   {phase:(if $i==0 then "initial" else "returned" end),
    overall:[arms[] as $a|{arm:$a}+summarize($rows;$a;$i)],
    matched:comparisons($rows;$i),
    cells:($rows|group_by([.repeat_wording,.order,.owed,.terminal_action])|
      map(. as $g | {cell:(.[0]|{repeat_wording,order,owed,terminal_action}),
        arms:[arms[] as $a|{arm:$a}+summarize($g;$a;$i)]})),
    wording:($rows|group_by(.repeat_wording)|map(. as $g|{
      wording:.[0].repeat_wording,arms:[arms[] as $a|{arm:$a}+summarize($g;$a;$i)]})),
    native_inference:($rows|group_by([.repeat_wording,.owed,.arms.native[$i].pending.bit,.arms.native[$i].pending.inference.status])|
      map({wording:first.repeat_wording,owed:first.owed,bit:first.arms.native[$i].pending.bit,
           status:first.arms.native[$i].pending.inference.status,n:length})),
    movement:($rows|group_by([.arms.native[$i].wrong,.arms.correct[$i].wrong])|
      map({native:first.arms.native[$i].wrong,correct:first.arms.correct[$i].wrong,n:length}))
   }))}
