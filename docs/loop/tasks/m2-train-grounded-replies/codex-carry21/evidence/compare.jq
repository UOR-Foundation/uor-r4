def freq(f):map(f)|group_by(.)|map({v:.[0],n:length});
def comparisons($k):
 group_by(.wording)|map({wording:.[0].wording,n:length,reach:freq(.[$k].reached),form_route_equal:freq(.[$k].form_route_equal),
  matched:(map(select(.[$k].release!=null))|{n:length,keys:freq(.[$k].release.keys_equal),keys_without_tail:freq(.[$k].release.keys_equal_without_tail),
    history:freq(.[$k].release.histories_equal),forms:freq(.[$k].release.forms_equal),source_ahead:freq(.[$k].release.ahead),
    action:freq(.[$k].release.baseline_next),prefix_equal:freq(.[$k].release.prefix_equal)})});
($manifest[0]|INDEX(.id)) as $m | {triplets:length,near:comparisons("near"),away:comparisons("away"),move:comparisons("near_vs_away"),
 old_dictionary:[$transfer[0][]|. as $d|{dimension,results:([.rows[]|{placement:$m[.id].intent,verdict,label}]|freq([.placement,.verdict,.label]))}]}
