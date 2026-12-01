def need($ok; $reason): if $ok then . else error($reason) end;
$decision[0].accepted as $accepted |
need(($accepted|length)==2 and $decision[0].accepted_pairs==2; "wrong editorial surface") |
[$accepted[] as $accept |
  [$candidates[]|select(.group.id==$accept.pair_id)] as $match |
  need(($match|length)==1; "accepted pair does not join uniquely") |
  $match[0] as $cert | $cert.group as $g |
  [$source[0].data[]|select(.title==$g.article)] as $article |
  need(($article|length)==1; "wrong article join") |
  $article[0].paragraphs[$g.paragraph_index] as $p |
  need($p.context==$g.passage and ($g.questions|length)==2
    and ($cert.source_positions_in_original_prompt|length)==2
    and all($g.questions[]; . as $q | ([$p.qas[]|select(.id==$q.id and .question==$q.question and .is_impossible==false)]|length)==1);
    "certified passage or source question mismatch") |
  {pair_id:$accept.pair_id,passage:$g.passage,matched:$g.questions,
   certified_original_token_positions:$cert.source_positions_in_original_prompt,
   original_question_count:($p.qas|length),
   human_impossible:[$p.qas[]|select(.is_impossible==true)]}]
