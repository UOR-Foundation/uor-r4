def hist:group_by(.)|map({value:.[0],n:length});
def sample: {exact,terminal,value_index,value_source_role,value,following,first_wrong,first_unresolved};
def grouped:
 [("native","assistant","user") as $a | (0,-1) as $p | {
   arm:$a, pass:(if $p==0 then "first" else "retained" end),
   joint:([.[]|.[$a][$p] as $t|
    {value_source:$t.value_source_role,target_entry:$t.value.entry,second_entry:$t.following.entry,
     second_role:(if $t.following==null then "no_step" elif $t.following.source==null then "none"
      elif $t.following.source==$t.expected_assistant_address+1 then "next_assistant_value"
      elif $t.following.source==$t.expected_user_address+1 then "next_user_value"
      elif $t.following.source<.prompt_length then "other_prompt" else "other_generated" end),
     second_inherits:($t.following!=null and $t.following.incoming_cursor==$t.value.source)}]|hist)}];
{address_chains:(group_by(.ending)|map({ending:.[0].ending,arms:grouped})),
 cross_source:(group_by(.ending)|map({ending:.[0].ending,rows:length,
   first_equal:(map(select(.assistant[0].reply==.user[0].reply))|length),
   retained_equal:(map(select(.assistant[-1].reply==.user[-1].reply))|length)})),
 witnesses:(sort_by(.pair,.intent) | group_by([.ending,([.native,.assistant,.user]|map([.[0].exact,.[-1].exact]))])|map(.[0]|
 {id,pair,intent,ending,prompt_length,native:(.native|map(sample)),assistant:(.assistant|map(sample)),user:(.user|map(sample))}))}
