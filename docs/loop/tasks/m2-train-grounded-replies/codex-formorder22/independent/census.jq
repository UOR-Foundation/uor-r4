def need($p;$s): if $p then . else error($s) end;
def freq: group_by(.)|map({values:.[0],count:length});
def n(f): map(select(f))|length;
def summary($arm;$pass):
 map(. + {seen:.[$arm][$pass]}) |
 {rows:length,exact:n(.seen.exact),stop_exact:n(.intent=="stop" and .seen.exact),
  continue_exact:n(.intent=="continue" and .seen.exact),
  pair_exact:(group_by(.pair)|n(length==2 and all(.[];.seen.exact))),
  release:n(.seen.released),handoff:n(.seen.handoff.status=="latched"),
  next:n(any(.seen.assistant_next[]?;.realized_next)),
  retry:n(.[$arm].retry),target:n(.seen.choice!=null),swapped:n(.seen.choice.swapped==1),
  windows:([.[]|.seen.choice.winner|select(.!=null)|
    [.slot,.original_slot,.entry,.token,.relative_to_question_end,.final_question_token,
     .pointer_candidate.token]]|freq),
  terminal:[.[]|.seen.terminal]|freq};
def reports: . as $r |
  [("native","reversed") as $a | ("first","returned") as $p |
    {arm:$a,pass:$p} + ($r|summary($a;$p))];
def errors($arm;$pass):
 [ .[] | .[$arm][$pass].wrong | select(.!=null) |
   [.phase,.i,.need,.got,.step.action,.step.form,.step.entry,.exhaustion.index]] | freq;
([.[0][]|select(.intent=="stop")] + [.[1][]|select(.intent=="continue")]) |
need(length==384 and ([.[].id]|unique|length)==384 and
  ([.[]|[.ending,.wording,.assignment,.value_pair,.intent]]|unique|length)==384 and
  ([.[].ending]|unique)==["job","now","present"] and
  ([.[].wording]|unique)==["w0","w1","w2","w3"] and
  ([.[].assignment]|unique)==[0,1] and ([.[].value_pair]|unique)==[range(0;8)] and
  (group_by(.pair)|length)==192 and
  all(group_by(.matched_group)[]; length==6 and all(group_by(.ending)[];
    (map(.intent)|sort)==["continue","stop"])); "incomplete matched factorial") |
{all:reports, by_ending:(group_by(.ending)|map({ending:.[0].ending,report:reports,
  first_delta:([.[].first_delta]|freq),returned_delta:([.[].returned_delta]|freq),
  native_first_errors:errors("native";"first"),native_returned_errors:errors("native";"returned"),
  reversed_first_errors:errors("reversed";"first"),reversed_returned_errors:errors("reversed";"returned")}))}
