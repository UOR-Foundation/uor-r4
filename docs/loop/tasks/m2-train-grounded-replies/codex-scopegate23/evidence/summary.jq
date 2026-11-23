def hist:group_by(.)|map({value:.[0],n:length});
def n(f):map(select(f))|length;
def stats:
 {n:length,positive:n(.read==true),negative:n(.read==false),abstained:n(.read==null),
  correct_active:n(.want!=null and .read==.want),absent_active:n(.want!=null and .read==null),
  wrong_active:n(.want!=null and .read!=null and .read!=.want),
  consumed_on_unmet:n(.applies=="WITHHOLD" and .read!=null),
  correct_next:n(.expected!=null and .expected==.actual),exact:n(.exact==true),retried:n(.retry>0)};
def shift($a;$b):
 if $a.wrong==$b.wrong then "unchanged" elif $b.exact then "new exact" elif $a.exact then "regressed" elif
 $b.wrong[0]>$a.wrong[0] then "later" elif $b.wrong[0]<$a.wrong[0] then "earlier" else "different token" end;
def delta($a;$b):
 {changes:map(shift(.[$a];.[$b]))|hist,
  first_wrong:map(select(.[$a].wrong!=.[$b].wrong)|[.[$a].wrong,.[$b].wrong])|hist,
  bits:map(select(.[$a].read!=.[$b].read)|[.[$a].applies,.[$a].read,.[$b].read])|hist};
def each_arm($known):
 ["baseline","native","correct","swapped"]|map(. as $name|
   {arm:$name,statistics:([$known[]|.[$name]|select(.!=null)]|stats)});
map(INDEX(.id)) as [$b,$n,$allow,$block] |
[$b[]|.id as $id|.applies as $s |
  {id:$id,baseline:.,native:$n[$id],allow:$allow[$id],block:$block[$id],
   correct:(if $s=="APPLIES" then $allow[$id] elif $s=="WITHHOLD" then $block[$id] else null end),
   swapped:(if $s=="APPLIES" then $block[$id] elif $s=="WITHHOLD" then $allow[$id] else null end)}] as $all |
($all|map(select(.native.condition=="determinate" and .native.applies!=null))) as $scoped |
($all|map(select(.native.condition=="determinate"))) as $det |
($all|map(select(.native.condition=="conflict"))) as $conflict |
{rows:($all|length),total:each_arm($det),scoped:each_arm($scoped),
 strata:($det|group_by([.native.wording,.native.scope,.native.applies])|map({key:(.[0].native|[.wording,.scope,.applies]),arms:each_arm(.)})),
 families:($scoped|group_by([.native.family,.native.referent,.native.form])|map({key:(.[0].native|[.family,.referent,.form]),arms:each_arm(.)})),
 baseline_to_native:($det|delta("baseline";"native")),native_to_correct:($scoped|delta("native";"correct")),
 scoped_differences:($scoped|map(select(.native.reply!=.correct.reply)|[.native.wording,.native.scope,.native.form,.native.applies])|hist),
 correct_bit_disagreements:($scoped|map(select(.native.read!=.correct.read)|[.native.wording,.native.scope,.native.form,.native.applies])|hist),
 unmet:($scoped|map(select(.native.applies=="WITHHOLD"))|
  group_by(.native.requested)|map({signed:.[0].native.requested,arms:each_arm(.),native_next:map(.native.actual)|hist})),
 conflicts:{n:($conflict|length),receipts:($conflict|map([.baseline.locator,.native.locator,.native.read,.allow.read,.block.read])|hist),
            native_next:($conflict|map(.native.actual)|hist)},
 matched:($scoped|map(select(.native.pred_pair!=null))|group_by(.native.pred_pair)|map(sort_by(.native.applies))|
          map({n:length,signed:.[0].native.requested,decision:map(.native.read),correct:map(.correct.read),exact:map(.native.exact),scopes:map(.native.applies)})
          |hist),
 placement:($det|map(.native)|group_by(.placement_pair)|map({n:length,same:(map(.reply)|unique|length==1)})|hist)}
