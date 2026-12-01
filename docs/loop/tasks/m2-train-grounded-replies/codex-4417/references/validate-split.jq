def ids($side): [$pairs[0][] | select(.pair as $p|$side|index($p)!=null)];
def overlap($left;$right;$field):
  [$right[]|.[$field][]] as $right_keys
  | [$left[]|.[$field][]|select(. as $k|$right_keys|index($k)!=null)]|unique;
. as $split | ids(.fit) as $fit | ids(.internal) as $eval
| if ($fit|length)!=($split.fit|length) or ($eval|length)!=($split.internal|length)
     or ($fit|length)<1 or ($eval|length)<1
     or any($fit[];.reader!="fit") or any($eval[];.reader!="internal")
     or ([$split.fit[],$split.internal[],$split.excluded[]]|sort)!=([$pairs[0][].pair]|sort)
  then error("missing, duplicate or crossed membership") else . end
| reduce ["article","wording","stem","intervention","literal"][] as $k
    (.; if any(($fit+$eval)[];(.[$k]|type)!="array" or (.[$k]|length)==0)
           or (overlap($fit;$eval;$k)|length)>0 then error("crossing or missing "+$k) else . end)
| {verified:true,fit_pairs:($fit|length),internal_pairs:($eval|length),excluded_pairs:(.excluded|length)}
