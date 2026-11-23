def arm($relation;$target):
  (if $relation=="exactly" then "eq" else "ge" end)+($target|tostring);
def family($name;$streams):
  . as $r |
  if $name=="correct" then $streams[arm(.relation;.target)][.id]
  elif $name=="swapped" then $streams[arm((if .relation=="exactly" then "at_least" else "exactly" end);.target)][.id]
  else $streams[$name][.id] end;
def n(f): map(select(f))|length;
["baseline","native","eq1","eq2","eq3","ge1","ge2","ge3"] as $names |
. as $all | (reduce range(0;8) as $i ({}; .[$names[$i]]=($all[$i]|INDEX(.id)))) as $streams |
[$streams.native[] | select(.cohort=="bound")] | group_by(.pair) |
[.[] | sort_by(.relation)|reverse | . as $p |
 if map(.relation)!=["exactly","at_least"] or (map([.requested,.target,.position,.carrier])|unique|length)!=1
 then error("unaligned pair") else . end |
 ["baseline","native","correct","swapped"][] as $mode |
 ($p|map(family($mode;$streams))) as [$eq,$ge] |
 {mode:$mode,carrier:$p[0].carrier,target:$p[0].target,sign:$p[0].requested,
 flip:($eq.read!=$ge.read),right:($eq.read==$eq.want and $ge.read==$ge.want),
 true_then_false:($eq.tuple.applied==false and $ge.tuple.applied==true),
 both_exact:($eq.exact and $ge.exact)}] |
 group_by([.mode,.target,.carrier]) | map({mode:.[0].mode,target:.[0].target,carrier:.[0].carrier,
 pairs:length,flips:n(.flip),both_decisions:n(.right),verified_false_to_true:n(.true_then_false),both_exact:n(.both_exact)})
