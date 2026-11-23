def arm_names: ["baseline","native","eq1","eq2","eq3","ge1","ge2","ge3"];
def constant_names: arm_names[2:];
def new_arm($arm): $arm!="baseline";
def mode_name($arm):
  if $arm=="baseline" then "native"
  elif $arm=="native" then "opening_tuple"
  else "opening_"+$arm[:2]+"_"+$arm[2:] end;
def arm_tuple($arm):
  if (constant_names|index($arm))==null then null else
    {referent:"opening",relation:(if $arm[:2]=="eq" then "exactly" else "at_least" end),
     target:($arm[2:]|tonumber)}
  end;
def tuple_arm($relation;$target):
  (if $relation=="exactly" then "eq" else "ge" end)+($target|tostring);
def valid_partial($tuple):
  ($tuple.referent==null or $tuple.referent=="opening")
  and ([null,"exactly","at_least"]|index($tuple.relation))!=null
  and ([null,1,2,3]|index($tuple.target))!=null;
def tuple_test($tuple;$observed):
  if $tuple.referent!="opening" or $tuple.relation==null or $tuple.target==null then null
  elif $tuple.relation=="exactly" then $observed==$tuple.target
  elif $tuple.relation=="at_least" then $observed>=$tuple.target
  else error("invalid comparison: "+$tuple.relation) end;
def same_span($actual;$expected):
  if $expected==null then $actual==null
  elif $actual==null then false
  else [$actual.start-1,$actual.end-1]==$expected.byte_range and
    [$actual.token_start,$actual.token_end]==$expected.token_range and
    $actual.token_ids==$expected.ids and $actual.text==$expected.text end;
def opening_span($actual;$expected):
  if $actual==null or $expected==null then $actual==$expected
  else
    ($expected.text|ascii_downcase|match("\\bopening\\b")) as $word |
    [$actual.start-1,$actual.end-1]==
      [$expected.byte_range[0]+$word.offset,$expected.byte_range[0]+$word.offset+$word.length]
    and $actual.token_start>=$expected.token_range[0]
    and $actual.token_end<=$expected.token_range[1]
  end // false;
