# Lookup vocabulary is frozen to the predecessor's addressed policy.
def arm_names: ["baseline","unique","correct","wrong"];
def ownership_arm($arm): (arm_names|index($arm))!=null;
def supply_arm($arm): (["correct","wrong"]|index($arm))!=null;
def wrong_arm($arm): $arm=="wrong";
def mode_name($arm):
  if $arm=="unique" then "opening_owner_unique"
  elif supply_arm($arm) then "opening_owner_addressed"
  else "opening_owner" end;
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
