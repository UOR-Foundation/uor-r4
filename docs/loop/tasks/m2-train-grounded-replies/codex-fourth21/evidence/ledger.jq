def read:
 .passes[-1] as $p |
 {first:$p.grade.first,wanted:$p.grade.wanted,got:$p.grade.got,wanted_id:$p.grade.expected,got_id:$p.grade.actual,
  exact:$p.grade.exact,opened:$p.opened,terminal:$p.grade.terminal,first_pass_discarded:.passes[0].grade.discarded,
  copy_complete:$p.correct_addresses,ids_to_period:$p.correct_values,
  fourth_addresses:[$p.fourth_span[].actual.source],fourth_ids:[$p.fourth_span[].actual.token],
  observer:$p.fourth_observer,fourth_release:$p.fourth_release,after_expected_period:$p.after_period,period_index:($p.fourth_span[-1].offset//null)};
(.entry|INDEX(.id)) as $en|(.eos|INDEX(.id)) as $eo|(.both|INDEX(.id)) as $both|
[.base[]|. as $r|$r.id as $id|{id:$id,pair,wording,intent,job,home,third_boundary,job_span,home_span,
 second_home_addresses:.passes[-1].second_addresses,third_job_addresses:.passes[-1].third_job_addresses,expected_sources,expected_ids,
 arms:{base:($r|read),entry:($en[$id]|read),eos:($eo[$id]|read),both:($both[$id]|read)}}]
