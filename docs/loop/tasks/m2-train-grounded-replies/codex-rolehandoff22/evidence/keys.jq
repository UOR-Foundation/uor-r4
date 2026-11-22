def n(f):map(select(f))|length;
def hist:group_by(.)|map({value:.[0],n:length});
def analyze($a):
 map(.arms[$a][-1] as $p|$p.handoff as $h|$h.key_recovery as $k|$h.release as $l|
 {order,wording,status:$k.status,identity:$k.identity,origin:$k.origin.winner,reread:$k.reread.winner,index:$k.index,
  physical_home:($p.first.authenticated and .order=="home_first"),physical_second:($p.second.authenticated and .order=="home_first"),
  exact:$p.exact,terminal:$p.terminal,
  release:$l.index,live:$l.lookup.winner,emitted:$l.emitted_token,step:$p.first_release_step.emitted,
  consumed:$k.consumed_token})|
 {arm:$a,n:length,original_handles:n(.identity!=null and .origin.form==.identity.form),
  by_handle:map([.identity.form,.origin.token,.status])|hist,
  reached_release:n(.release!=null),native_opened:n(.live.form==1223 and .live.token==2997),
  tried_key:n(.index!=null),rereads:n(.reread!=null),accepted:n(.status=="consumed"),
  confirmed_emission:n(.index!=null and .index==.release and .origin.form==1223 and .identity.form==1223 and
      .reread.form==1223 and .reread.token==.origin.token and .origin.token==2997 and
      .consumed==2997 and .emitted==2997 and .step==2997),
  rejected_reciprocal:n(.status=="pending_role_mismatch" and .identity.form==1553 and .reread==null and .consumed==null),
  authentic_two:n(.physical_home and .physical_second),exact_after_release:n(.release!=null and .exact)};
{overall:[("key","badkey") as $a|analyze($a)],wording:[group_by(.wording)[]|{wording:.[0].wording,results:[("key","badkey") as $a|analyze($a)]}]}
