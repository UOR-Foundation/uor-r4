def site($s): if $s==null then null else $s|{offset,word,source,action,before,after,armed,pending} end;
def trace($s):
  if $s==null then null else $s |
  {wrong,source_miss,literal,physical,terminal,
   third_entry:site(.third_entry),third_period:site(.third_period),boundary:site(.boundary),
   native_proposal:((.diagnostic.ordinary.held_winner // .diagnostic.ordinary.ladder_winner) |
      if .==null then null else {token,source,ladder_winner,ladder_copy_source,form} end),
   selected:([.diagnostic.selected.form,.diagnostic.selected.token,.diagnostic.selected_row_origin]),
   fourth:{live:site(.fourth.live),in_token:site(.fourth.in_token),value:site(.fourth.entry),second:site(.fourth.second),
     period:site(.fourth.period),following:site(.fourth.after_period),all_words:.fourth.all_words,all_source:.fourth.all_source}}
  end;
($correct[0]|INDEX(.id)) as $c | ($swapped[0]|INDEX(.id)) as $s | ($ref[0].rows|INDEX(.id)) as $w |
[.[]|. as $n | {id,pair,action,wording,job,home,job_span,home_span,instruction:$w[.id].instruction,
  native:trace(.returned),correct:trace($c[.id].returned),swapped:trace($s[.id].returned)}] |
{first_pair:(sort_by([.pair,.action])|group_by(.pair)|first),
 by_correct_first_error:(group_by([.action,.correct.wrong.phase,.correct.wrong.needed,.correct.wrong.actual])|map(sort_by(.id)|first))}
