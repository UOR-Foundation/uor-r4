def freq(f):map(f)|group_by(.)|map({v:.[0],n:length});
def n(f):map(select(f))|length;
group_by(.intent)|map(
 {intent:.[0].intent,attempted:length,retained_arms:n(.passes[-1].was_armed),discarded_arms:n(.passes[0].discarded and .passes[0].was_armed),
 returned:freq([.passes[-1].relative_home,.passes[-1].wanted,.passes[-1].got]),
 first_pass_exact:n(.passes[0].exact),retained_exact:n(.exact),
 among_armed_first_passes:([.[].passes[0]|select(.was_armed)]|{n:length,exact:n(.exact),through_home:n(.through_home),
    discarded:n(.discarded),first_errors:freq([.relative_home,.wanted,.got]),source_value_run:freq(.source_value_run),third_prefix:freq(.third_prefix),
    first_unresolved:freq([.first_unresolved.relative_home,.first_unresolved.form,.first_unresolved.entry,.first_unresolved.dependency.failure]),
    next:freq([.first_successor.emitted_token,.first_successor.winner.form,.first_successor.outcome])})})
