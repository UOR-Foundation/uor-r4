#!/usr/bin/env python3
"""Saved-only real native HELDOUT readout Q64/K64 alignment after original next-BPE training.
Only for posthoc grading. Never fed into native training or source selection.
"""
import collections,hashlib,json,math,statistics,sys
from pathlib import Path
def score(q,k):
    assert len(q)==len(k)==64
    return max(-(1<<31),min((1<<31)-1,(sum(int(a)*int(b) for a,b in zip(q,k))+(1<<17))>>18))
def dot(a,b):return sum(int(x)*int(y) for x,y in zip(a,b))
def cos(a,b):
    norms=dot(a,a)*dot(b,b)
    return dot(a,b)/math.sqrt(norms) if norms else None
def require(x,m):
    if not x:raise AssertionError(m)
def audit(path,topology):
    raw=Path(path).read_bytes()
    rows=[json.loads(x) for x in raw.splitlines()]
    groups=collections.defaultdict(dict)
    for r in rows:
        if r['stage']!='readout':continue
        key=(r['arm'],r['article'],r['reverse'],r['swap'])
        require(r['side'] not in groups[key],'unique actor readout')
        require(r['article'] in (1,4,5),'original strictly gradient-heldout only')
        q,k0,k1=r['q64'],r['physical_actor0_k64'],r['physical_actor1_k64']
        require(score(q,k0)==r['physical_score_actor0'] and
                score(q,k1)==r['physical_score_actor1'],'exact native integer Q/K scores')
        require(r['physical_margin_actor0_minus_actor1']==score(q,k0)-score(q,k1),'native margin')
        groups[key][r['side']]=r
    assert len(groups)==9*12 and all(set(g)=={0,1} for g in groups.values())
    byarm=collections.defaultdict(list)
    for key,group in groups.items():
        a,b=group[0],group[1]
        require(a['physical_actor0_k64']==b['physical_actor0_k64'] and
                a['physical_actor1_k64']==b['physical_actor1_k64'],'exact native physical writer identity')
        qdelta=[int(x)-int(y) for x,y in zip(a['q64'],b['q64'])]
        kdelta=[int(x)-int(y) for x,y in zip(a['physical_actor0_k64'],a['physical_actor1_k64'])]
        m0=a['physical_margin_actor0_minus_actor1']
        m1=b['physical_margin_actor0_minus_actor1']
        require((m0>0 and m1<0)==(m0-m1>abs(m0+m1)),'exact reciprocal sign')
        byarm[key[0]].append({'article':key[1],'reverse':key[2],'swap':key[3],
          'actor_query_difference_norm':math.sqrt(dot(qdelta,qdelta)),
          'actor_key_difference_norm':math.sqrt(dot(kdelta,kdelta)),
          'query_key_difference_cosine':cos(qdelta,kdelta),
          'query_similarity':cos(a['q64'],b['q64']),
          'key_similarity':cos(a['physical_actor0_k64'],a['physical_actor1_k64']),
          'common_margin_abs':abs(m0+m1)/2,
          'discrimination_margin_abs':abs(m0-m1)/2,
          'physical_reciprocal':m0>0 and m1<0,
          'correct_query_direction':m0>m1,
          'generated_pair':a['correct'] and b['correct']})
    result={}
    for arm,items in byarm.items():
        assert len(items)==12
        metrics={}
        for field in ('query_key_difference_cosine','query_similarity','key_similarity','actor_query_difference_norm','actor_key_difference_norm','common_margin_abs','discrimination_margin_abs'):
            vals=[r[field] for r in items if r[field] is not None]
            metrics['median_'+field]=statistics.median(vals) if vals else None
        metrics['reciprocal_count']=sum(x['physical_reciprocal'] for x in items)
        metrics['generated_pair_count']=sum(x['generated_pair'] for x in items)
        metrics['correct_query_direction_count']=sum(x['correct_query_direction'] for x in items)
        result[arm]={'metrics':metrics,'pairs':sorted(items,key=lambda x:(x['article'],x['reverse'],x['swap']))}
    return {'topology':topology,'sha256':hashlib.sha256(raw).hexdigest(),
      'arm_geometry':dict(sorted(result.items()))}
if __name__=='__main__':
    assert len(sys.argv)==3
    runs=[audit(sys.argv[1],'ring1'),audit(sys.argv[2],'ring7')]
    print(json.dumps({'schema':'ar027m/heldout-full-vector-geometry-posthoc/1','status':'PASS',
      'scope':'recomputation from native saved strict Q64/K64 readouts; independent score/causality verification; no training oracle',
      'runs':runs},sort_keys=True,indent=2))
