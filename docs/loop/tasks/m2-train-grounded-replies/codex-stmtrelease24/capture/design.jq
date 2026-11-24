def succeeds($check; $message): if $check then . else error($message) end;
(.[0].cohort) as $cohort
| succeeds(all(.[]; .cohort==$cohort and .turns[0]=="Hello."); "invalid cohort or greeting")
| succeeds(([.[].id]|unique|length)==length; "repeated prompt")
| group_by(.pair)
| succeeds(if $cohort=="release" then length==32 and all(.[];
    length==2 and ([.[].pending]|sort)==["home","stop"] and
    ([.[]|{role,job,home,context,question}]|unique|length)==1 and
    all(.[]; .role=="job" and .job!=null and .home!=null and .turns[1]==(.context+" "+.instruction+" "+.question)))
  else length==80 and all(.[]; ([.[]|[.role,.question,.conditions.order]]|unique|length)==1 and
    (if .[0].conditions.family=="familiar" then
      length==2 and ([.[].conditions.target_status]|sort)==["asserted","missing"]
     else
      length==3 and ([.[].conditions.stance]|sort)==["affirmative","interrogative","negated"] and
      ([.[].focal.value]|unique|length)==1
     end))
  end; "unpaired design")
| {cohort:$cohort, groups:length, attempted:(map(length)|add),
   statuses:([.[][]]|group_by(.conditions.target_status)|map({status:.[0].conditions.target_status,n:length}))}
