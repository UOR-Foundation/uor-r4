#!/usr/bin/env python3
"""Read-only decomposition of Codex S58 same-passage actor-pair receipts.
Usage: python3 -I decompose.py native-once.jsonl
For each pair: d0 = s(actor0,first)-s(actor0,second) (gold = first), d1 = s(actor1,first)-s(actor1,second) (gold = second).
P = (d0+d1)/2 position prior; B = (d0-d1)/2 binding contrast. Election is correct for actor0 iff d0>c and for actor1 iff d1<c.
c=0 is the model as-is; c=median(P) is the best single global offset; c=P (per pair) is the best any per-passage debias can do (correct iff B>0)."""
import json,sys,statistics as st,collections
rows=[json.loads(l) for l in open(sys.argv[1])]
by=collections.defaultdict(list)
for r in rows:
    if r.get('stage')=='query_pair': by[(r['arm'],r['panel'])].append(r)
print('arm,panel,n,medP,med|B|,P/|B|,raw,global_offset,per_pair_debias_ceiling')
for (arm,panel),rs in sorted(by.items()):
    d0=[r['actor0_first_score']-r['actor0_second_score'] for r in rs]
    d1=[r['actor1_first_score']-r['actor1_second_score'] for r in rs]
    P=[(a+b)/2 for a,b in zip(d0,d1)]; B=[(a-b)/2 for a,b in zip(d0,d1)]
    c=st.median(P)
    raw=sum(a>0 for a in d0)+sum(b<0 for b in d1)
    glob=sum(a>c for a in d0)+sum(b<c for b in d1)
    ceil=sum(b>0 for b in B)*2
    print(f"{arm},{panel},{len(rs)},{c:.0f},{st.median(map(abs,B)):.0f},{c/st.median(map(abs,B)):.1f},{raw}/{2*len(rs)},{glob}/{2*len(rs)},{ceil}/{2*len(rs)}")
