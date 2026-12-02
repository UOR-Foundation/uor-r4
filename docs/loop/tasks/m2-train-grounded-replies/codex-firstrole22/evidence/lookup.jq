def arms:"neutral","inferred","inverted","job","home";
def n(f):map(select(f))|length;
def hist:group_by(.)|map({value:.[0],n:length});
def summarize($a):
 {arm:$a,n:length,recognized:n(.arms[$a][-1].receipt.inferred!=null),
  inference_right:n(.arms[$a][-1].receipt.inferred==(if .order=="job_first" then "job" else "home" end)),
  consumed_requested:n(.arms[$a][-1].receipt.consumed==(if .order=="job_first" then "job" else "home" end)),
  statuses:(map(.arms[$a][-1].receipt.recognition)|hist),relations:([.[]|.arms[$a][-1].receipt.signals[].relation]|hist),
  chosen:(map([.arms[$a][-1].receipt.consumed,.arms[$a][-1].form,.arms[$a][-1].first_opener])|hist),
  value1:n(.arms[$a][-1].first.value_at_requested_address),value2:n(.arms[$a][-1].second.value_at_requested_address),
  correct_first_and_later_error:n(.arms[$a][-1].opener_ok and .arms[$a][-1].wrong!=null),
  inferred_abstained_and_exact:n(.arms[$a][-1].receipt.inferred==null and .arms[$a][-1].exact)};
def invariant:
 . as $r|.arms.neutral[0].receipt.lookup.placements as $placements|
 all(arms as $a|.arms[$a][]; . as $p|.receipt as $t|$t.consume_index==0 and
   .first_opener==$t.lookup.emitted_token and .first_opener==$t.lookup.state_lookup.winner.token and
   .form==$t.lookup.state_lookup.winner.form and
   (.receipt.lookup.placements|length)==2 and .receipt.lookup.placements==$placements and
   (.receipt.lookup.placements|map(.right)|unique|length)==1 and all(.receipt.lookup.placements[];.right>0 and .wrong==0));
{all_first_pass_placements_equal:n(invariant),overall:[arms as $a|summarize($a)],
 by_order:(group_by(.order)|map({order:first.order,inferred:summarize("inferred")})),
 by_wording:(group_by([.stratum,.wording,.mention])|map({stratum:first.stratum,wording:first.wording,mention:first.mention,inferred:summarize("inferred")}))}
