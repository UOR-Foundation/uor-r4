# Inputs are complete pairs. Each pair comes from a different opened article.
def ask($rows;$tags): [$rows[]|.[$tags][]]|unique;
def disjoint($a;$b): all($a[]; . as $x | $b|index($x)==null);
def safe($a;$b): all(["article","wording","stem","intervention","literal"][]; . as $k|disjoint(ask($a;$k);ask($b;$k)));
def subsets: reduce .[] as $x ([[]]; . + map(. + [$x]));
def check:
  if length!=19 or (map(.article[])|unique|length)!=19 or (map(.pair)|unique|length)!=19
     or any(.[]; (.article|length)!=1 or (.literal|length)!=2 or
        (.stem|length)==0 or (.wording|length)==0 or (.intervention|length)==0 or (.reader!="fit" and .reader!="internal"))
  then error("missing, duplicate or invalid pair metadata") else . end;
. | check as $all
| [$all[]|select(.reader=="fit")] as $fit
| [$all[]|select(.reader=="internal")]|subsets
| map(select(length>0)|. as $eval
    | [$fit[]|select(safe([.];$eval))] as $usable
    | {internal:($eval|map(.pair)|sort),fit:($usable|map(.pair)|sort),
       minimum:([($eval|length),($usable|length)]|min)})
| sort_by([-.minimum,-(.fit|length),-(.internal|length),.internal])
| .[0] as $best
| ($all|map(select(.pair as $p|$best.fit|index($p)!=null))) as $chosen_fit
| ($all|map(select(.pair as $p|$best.internal|index($p)!=null))) as $chosen_eval
| if ($best.minimum < 1 or (safe($chosen_fit;$chosen_eval)|not)) then error("no valid grouped split") else . end
| {fit:$best.fit,internal:$best.internal,excluded:([$all[].pair]-$best.fit-$best.internal|sort),
   fit_wording:ask($chosen_fit;"wording"),internal_wording:ask($chosen_eval;"wording"),
   fit_stems:ask($chosen_fit;"stem"),internal_stems:ask($chosen_eval;"stem"),
   fit_intervention:ask($chosen_fit;"intervention"),internal_intervention:ask($chosen_eval;"intervention"),
   alternatives_tested:length,minimum_pairs_per_side:$best.minimum}
