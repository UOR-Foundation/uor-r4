# The token after the original source period can match a literal with no physical source.
def count(f):map(select(f))|length;
def hist(f):map(f)|group_by(.)|map({value:.[0],n:length})|sort_by(-.n,.value);
($ref[0].rows|INDEX(.id)) as $gold | ($raw[0].rows|INDEX(.id)) as $t |
[.rows[] | . as $b | $gold[.id] as $w | $t[.id].passes[-1] as $p |
 (.returned.home_period_output+1) as $i | $p.steps[$i] as $s |
 {id,pair,action,wording,job,home,offset:$i,home_reached:.returned.two_copies,
  job_value:$w.sources.job.value,home_value:$w.sources.home.value,exact:.returned.exact,
  want:$w.expected[$i],token:$s.emitted,word:.returned.home_next_text,
  literal_layer:$s.raw[0],source:$s.source,after_source_period:$w.prompt[$w.sources.home.period+1],
  matches_adjacent:($s.emitted==$w.prompt[$w.sources.home.period+1]),first_wrong:.returned.wrong}] as $rows |
{rows:($rows|length),pairs:($rows|group_by(.pair)|length),
  same_token_in_both:($rows|group_by(.pair)|count(length==2 and all(.[];.home_reached) and .[0].token==.[1].token)),
  same_offset_in_both:($rows|group_by(.pair)|count(length==2 and .[0].offset==.[1].offset)),
  both_right_boundary:($rows|group_by(.pair)|count(length==2 and all(.[];.home_reached and .want==.token))),
  layer:($rows|hist(.literal_layer)), source_less:($rows|count(.source==null)),
  matched_adjacent_prompt_token:($rows|count(.home_reached and .matches_adjacent)),
  by_direction:($rows|group_by(.action)|map({action:.[0].action,
     wrong_offset:hist(.first_wrong.offset),boundary:hist([.word,.matches_adjacent])})),
  example_pair:($rows|group_by(.pair)|map(select(.[0].wording=="after-answering" and .[0].home_value=="brown elm cove"))|first)}
