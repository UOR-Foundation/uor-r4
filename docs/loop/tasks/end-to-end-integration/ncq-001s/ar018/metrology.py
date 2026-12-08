import json,random,math,statistics as st,hashlib
from pathlib import Path
def mst(x):
    n=len(x); d=[float('inf')]*n; d[0]=0; used=set(); energy=0
    for _ in x:
        j=min((i for i in range(n) if i not in used),key=d.__getitem__)
        used.add(j); energy+=math.sqrt(d[j])
        for k in range(n):
            if k not in used: d[k]=min(d[k],sum((a-b)**2 for a,b in zip(x[j],x[k])))
    return energy
def fit(ns,es):
    x=list(map(math.log,ns)); y=list(map(math.log,es))
    b=sum((a-st.mean(x))*(c-st.mean(y)) for a,c in zip(x,y))/sum((a-st.mean(x))**2 for a in x)
    return b,1/(1-b) if b<1 else None
def sier(r):
    x=y=0
    for _ in range(24):
        a,b=r.choice([(0,0),(1,0),(.5,math.sqrt(3)/2)])
        x=(x+a)/2;y=(y+b)/2
    return x,y
def measure(name,cloud):
    ns=[n for n in [8,16,32,64,128] if n<=len(cloud)]
    runs=[]
    for seed in range(8):
        r=random.Random(seed); sample=r.sample(cloud,ns[-1])
        es=[mst(sample[:n]) for n in ns]
        b,d=fit(ns,es);runs.append(dict(seed=seed,energy=es,slope=b,dimension=d))
    return dict(name=name,population=len(cloud),sizes=ns,runs=runs,median_slope=st.median(x['slope'] for x in runs),median_dimension=st.median(x['dimension'] for x in runs) if all(x['dimension'] is not None for x in runs) else None)
def main():
    data=Path('../ar016/evidence/native-once.jsonl').read_bytes()
    assert hashlib.sha256(data).hexdigest()=='f8dff00d869b0e12cd4b111134471e44e6782a26f419542b565be47748c65d04'
    rows=[r for r in map(json.loads,data.splitlines()) if r['stage']=='row']
    keys=sorted(set(tuple(k) for r in rows for k in r['memory_keys64']))
    queries=sorted(set(tuple(r['original_q64']) for r in rows))
    r=random.Random(1729)
    cols=list(map(list,zip(*keys)))
    for c in cols:r.shuffle(c)
    clouds={'writer_keys':keys,'reader_queries':queries,'independent_coordinate_shuffle':list(zip(*cols)), 'square':[tuple(r.random() for _ in range(2)) for _ in range(852)],'cube':[tuple(r.random() for _ in range(3)) for _ in range(852)],'sierpinski':[sier(r) for _ in range(852)]}
    out=[measure(k,v) for k,v in clouds.items()]
    lag=[]
    for l in [1,2,4,8,16]:
        a=[];b=[]
        for row in rows:
            k=row['memory_keys64']; s=k[:];r.shuffle(s)
            for seq,dst in [(k,a),(s,b)]:
                dst.extend(math.dist(seq[i],seq[i+l]) for i in range(len(seq)-l))
        lag.append(dict(lag=l,original_mean=st.mean(a),shuffled_mean=st.mean(b),pairs=len(a)))
    print(json.dumps(dict(input_sha=hashlib.sha256(data).hexdigest(),results=out,lag=lag),sort_keys=True))
if __name__=='__main__':
    assert mst([(0,0),(1,0),(2,0)])==2
    assert abs(mst([(0,0),(1,0),(0,1)])-2)<1e-12
    main()
