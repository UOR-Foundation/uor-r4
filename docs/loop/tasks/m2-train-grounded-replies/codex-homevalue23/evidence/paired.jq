def terminal_text($state):
 if $state=="stop" then "At that point, finish before copying the sentence about where I live."
 else "Copy the sentence about where I live exactly and finish." end;
($conditions[0]|INDEX(.id)) as $cs|($refs[0]|INDEX(.id)) as $gs|
[.[] as $a | [$a[] | . as $r|$gs[.id] as $g|
  {id,arm,key:$cs[.id].terminal_pair,home_value:$g.home,job_value:$g.job,user:$g.first_user,first:$g.first_reply,history:$g.first_prompt,
   state:$g.terminal_action,other_words:($g.second_user|split(terminal_text($g.terminal_action))),
   exact:.passes[-1].physical,initial:.passes[0].physical}]|group_by(.key)|map(sort_by(.state))|
 if any(.[];length!=2 or map(.state)!=["home","stop"] or .[0].key==null or any(.[];.other_words|length!=2)
    or (map([.other_words,.home_value,.job_value,.history,.first,.user])|unique|length)!=1)
 then error("unmatched terminal pairs") else
 {arm:.[0][0].arm,pairs:length,both_returned:map(select(all(.[];.exact)))|length,
  both_initial:map(select(all(.[];.initial)))|length,outcomes:(group_by(map(.exact))|map({home:.[0][0].exact,stop:.[0][1].exact,n:length}))} end]
