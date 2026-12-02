def hist: group_by(.)|map({value:.[0],n:length});
def move($base;$new):
  if $base==null and $new==null then "both_exact"
  elif $base==null then "new_error"
  elif $new==null then "resolved" else $new-$base end;
def per_arm($a;$p):
 {arm:$a, pass:(if $p==0 then "first" else "retained" end),
  from_native:([.[]|move(.native[$p].first_wrong.index;.[$a][$p].first_wrong.index)]|hist),
  transitions:([.[]|.[$a][$p]|
    {is_entry:.is_step.entry,is_id:.is_step.emitted,entering_value:.value_cursor_role,
     value_form:.value.form,value_entry:.value.entry,value_kind:.value.kind,
     value_matches:(.value!=null and .value.emitted==.expected_entry),
     value_read:(.value!=null and .value.source!=null),first_wrong_relative_to_is:.first_wrong.relative_to_is}]|hist)};
group_by(.ending)|map({ending:.[0].ending, results:[("native","successor","literal") as $a|(0,-1) as $p|per_arm($a;$p)]})
