# Exact combinatorial bounds on a labeled tape. No fitted predictor or held data.
def need($ok;$message): if $ok then . else error($message) end;
def identity($mode):
  if $mode=="article_passage_question" then [.group_id,.version,.slot]
  elif $mode=="article_passage" then [.group_id,.version]
  elif $mode=="article_question" then [.group_id,.slot]
  elif $mode=="article" then [.group_id]
  elif $mode=="no_prompt_information" then []
  else error("unknown group key") end;
def majority:
  group_by(.key) |
  map(. as $set | ([.[].label]|group_by(.)|map(length)) as $votes |
  {count:length,correct:($votes|max),conflict:(($votes|length)>1)}) |
  {distinct_keys:length,conflicting_keys:map(select(.conflict))|length,
   events_under_conflicting_keys:map(select(.conflict)|.count)|add // 0,
   maximum_correct:map(.correct)|add,events:map(.count)|add};
def bound($rows;$mode):
  ([$rows[] | . as $r | identity($mode) as $id |
    range($r.target|length) as $i | {key:[$id,$r.target[:$i]],label:$r.target[$i]}]|majority) as $tokens |
  ([$rows[] | {key:identity($mode),label:.target}]|majority) as $replies |
  {retained_identity:$mode,teacher_forced_tokens:$tokens,free_running_exact_replies:$replies,
   minimum_wrong_token_events:($tokens.events-$tokens.maximum_correct)};
def branch($a;$b):
  if $a.target==$b.target then [] else
  first(range(0; ([($a.target|length),($b.target|length)]|min)) |
        select($a.target[.]!=$b.target[.])) as $k |
  [[$a.id,$k],[$b.id,$k]] end;
def branching($rows):
  [$rows|group_by(.group_id)[]|sort_by(.version,.slot) as $g|$g[0].edited_slot as $s|
   need(($s==0 or $s==1) and all($g[];.edited_slot==$s);"invalid edit side") |
   {question:(branch($g[0];$g[1])+branch($g[2];$g[3])),edit:branch($g[$s];$g[$s+2])}] as $groups |
  ([$groups[].question[]]|unique) as $q | ([$groups[].edit[]]|unique) as $e |
  (($q+$e)|unique) as $events |
  {question_events:($q|length),edit_events:($e|length),both_axes:(($q-($q-$e))|length),
   distinct_events:($events|length),
   marked_eos:([$events[]|. as [$row,$i]|select($rows[$row].target[$i]==1)]|length),
   per_group_marked:([$groups[]|(.question+.edit|unique|length)]|group_by(.)|
                    map({key:(.[0]|tostring),value:length})|from_entries)};
.rows as $rows |
need(.cohort=="train" and ($rows|length)==96 and
     ($rows|group_by(.group_id)|length)==24 and
     ($rows|group_by(.group_id)|all(.[];length==4 and (map([.version,.slot])|sort)==[[0,0],[0,1],[1,0],[1,1]])) and
 all(range(96);. as $i|$rows[$i].id==$i) and
 all($rows[];(.target|length)>1 and .target[-1]==1 and (.target[:-1]|all(.[];.>1 and .<4096)));
     "malformed TRAIN roster or target") |
{cohort:"TRAIN",kind:"in_sample_exact_label_consistency_bound",groups:24,
 first_contrasting_gold_boundaries:branching($rows),
 bounds:(["article_passage_question","article_passage","article_question","article","no_prompt_information"] |
 map(. as $mode|bound($rows;$mode)))}
