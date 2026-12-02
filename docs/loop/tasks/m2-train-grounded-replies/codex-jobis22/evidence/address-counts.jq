def freq:group_by(.)|map({value:.[0],n:length});
def role($r;$a):
 if $a==null then "none"
 elif $a==$r.prompt_length+2 then "first assistant is"
 elif $a==$r.prompt_length+3 then "first assistant value"
 elif $a>=$r.prompt_length then "other generated"
 else "prompt" end;
group_by(.ending)|map(. as $rows|{ending:.[0].ending,passes:[
 ("native","successor","literal") as $a|(0,-1) as $p|
 {arm:$a,pass:(if $p==0 then "first" else "retained" end),
  guards:([$rows[]|.[$a][$p].boundary_status]|freq),
  addresses:([$rows[] as $r |$r[$a][$p] | select(.actual_is!=null)|
    [.value_cursor_role,role($r;.value.lookup_cursor),role($r;.value.source),.value.entry,.value.emitted==.expected_entry]]|freq),
  entry_failures:([$rows[]|.[$a][$p]|select(.actual_is!=null and (.value==null or .value.emitted!=.expected_entry))]|length),
  absolute_first_error:([$rows[]|.[$a][$p].first_wrong|select(.)|.index]|freq),
  target_relative_error:([$rows[]|.[$a][$p].first_wrong|select(.)|.relative_to_is]|freq)}]})
