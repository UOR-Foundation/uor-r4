import json, statistics, collections, sys
r=[json.loads(x) for x in open(sys.argv[1])]
assert len(r)==32 and len({p['id'] for p in r})==32
for c in ['fit','held']:
 s=[z for p in r if p['cohort']==c for z in p['sides']]
 assert len(s)==32 and all(z['parity'] for z in s)
 assert all(z['in_top_k']==(z['rank']<=8) for z in s)
 assert all(z['gold_support']==max(0,z['gold_score']-z['sparse_threshold']) if z['in_top_k'] else z['gold_support']==0 for z in s)
 print(json.dumps(dict(cohort=c,rank_median=statistics.median(z['rank'] for z in s),rank_min=min(z['rank'] for z in s),rank_max=max(z['rank'] for z in s),outside=sum(not z['in_top_k'] for z in s),inside_zero=sum(z['in_top_k'] and not z['gold_support'] for z in s),positive=sum(z['gold_support']>0 for z in s),positive_wrong=sum(z['gold_support']>0 and not z['opening_correct'] for z in s),best_common=sum(z['best_in_common_prefix'] for z in s),best_steps=collections.Counter(z['best_step'] for z in s).most_common(),best_tokens=collections.Counter(z['best_token'] for z in s).most_common(),median_gap=statistics.median(z['best_gap'] for z in s)),sort_keys=True))
