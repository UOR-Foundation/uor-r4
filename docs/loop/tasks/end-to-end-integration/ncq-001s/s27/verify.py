#!/usr/bin/env python3
"""Independent integer reconstruction of S27 archived registration, optimizer, DEV selection, TEST.
Does not use the Rust executable, model runtime, actor-name embeddings, or network.
"""
from pathlib import Path
import json, hashlib, sys
ROOT=Path(__file__).resolve().parent
S26=ROOT.parent/'s26/evidence/native56.jsonl'
ARCHIVE_SHA='e435196d057944ce5c390cdfa42116f4d11c2717ecb8769d61e9cd365489cce6'
MASK=(1<<64)-1
SEEDS=(11,23,37)
STEPS=(1,4,16)
EPOCHS=(0,1,2,4,8,16,32)
D=64
IDENTITY=256
MARGIN=1024
def sha(b):return hashlib.sha256(b).hexdigest()
def mix(x):
    x=(x+0x9e3779b97f4a7c15)&MASK
    x=((x^(x>>30))*0xbf58476d1ce4e5b9)&MASK
    x=((x^(x>>27))*0x94d049bb133111eb)&MASK
    return x^(x>>31)
def truncdiv(x,y):
    assert y>0
    return (abs(x)//y)*(-1 if x<0 else 1)
def vectors(row,mode):
    source_key='writer' if mode=='writer' else 'source_actor_end'
    writers=[w[source_key]['n'] for w in row['writers']]
    q=row['question_assistant_end']['n']
    side=row['side']
    assert len(q)==len(writers[0])==len(writers[1])==64
    return [truncdiv(q[i]*(writers[side][i]-writers[1-side][i]),32768) for i in range(D)]
def score(f,g):return sum(a*b for a,b in zip(f,g))>>8
def examples(rows,mode):
    return [(r['article'],r['reversed'],r['swapped_assignment'],r['side'],vectors(r,mode)) for r in rows]
def grade(examples,g):
    z=sorted(examples,key=lambda e:e[:4])
    assert len(z)%8==0
    passes=0;pair_count=0;correct=0;lowest=2**63-1;total=0
    for start in range(0,len(z),8):
        full=True
        for pair in range(start,start+8,2):
            assert [z[pair][3],z[pair+1][3]]==[0,1]
            m=[score(z[i][4],g) for i in (pair,pair+1)]
            correct+=sum(x>0 for x in m)
            lowest=min(lowest,*m)
            total+=sum(m)
            full=full and all(x>0 for x in m)
            pair_count+=int(all(x>0 for x in m))
        passes+=int(full)
    return {'articles':len(z)//8,'conditions':len(z)//2,'questions':len(z),'article_pass':passes,
            'reciprocal':pair_count,'correct':correct,'min_margin':lowest,
            'mean_margin':total/len(z)}
def optimize(examples,seed,step,epochs,exchanged):
    g=[IDENTITY]*D
    for epoch in range(1,epochs+1):
        ix=list(range(len(examples)))
        state=(seed^((epoch*0x9e3779b97f4a7c15)&MASK))&MASK
        for j in range(len(ix)-1,0,-1):
            state=mix(state)
            ix[j],ix[state%(j+1)]=ix[state%(j+1)],ix[j]
        direction=-1 if exchanged else 1
        for j in ix:
            f=examples[j][4]
            if score(f,g)*direction>=MARGIN:continue
            for d in range(D):
                x=f[d]*direction
                g[d]=max(-1024,min(1024,g[d]+(step if x>0 else -step if x<0 else 0)))
        g=[x+1 if x<IDENTITY else x-1 if x>IDENTITY else x for x in g]
    return g
def weight_hash(g):
    return sha(b''.join(int(x).to_bytes(4,'little',signed=True) for x in g))
def is_better(c,b):
    dc,db=c['dev'],b['dev']
    for name in ('article_pass','reciprocal','correct','min_margin'):
        if dc[name]!=db[name]:return dc[name]>db[name]
    lc=sum(abs(x-IDENTITY) for x in c['weights'])
    lb=sum(abs(x-IDENTITY) for x in b['weights'])
    if lc!=lb:return lc<lb
    for name in ('epoch','step','seed'):
        if c[name]!=b[name]:return c[name]<b[name]
    return False
def main():
    assert len(sys.argv)==2,'Usage: verify.py EVIDENCE_DIR'
    evidence=Path(sys.argv[1])
    raw=S26.read_bytes()
    assert sha(raw)==ARCHIVE_SHA
    rows=[json.loads(line) for line in raw.splitlines() if line]
    assert len(rows)==56
    expected={(i,r,s,t) for i in range(7) for r in (False,True) for s in (False,True) for t in (0,1)}
    assert {(x['article'],x['reversed'],x['swapped_assignment'],x['side']) for x in rows}==expected
    lock_raw=(evidence/'SELECTION-LOCK.json').read_bytes()
    test_raw=(evidence/'TEST-OPENED.jsonl').read_bytes()
    lock=json.loads(lock_raw);test=json.loads(test_raw)
    assert lock['schema']=='ncq001s27/1' and lock['archive_sha']==ARCHIVE_SHA and lock['test_opened']==False
    assert lock['source_code_sha']==sha((ROOT/'src/main.rs').read_bytes())
    assert lock['registered_order_sha']==sha((ROOT.parent/'S27-ORDER.md').read_bytes())
    assert lock['method_sha']==sha((ROOT.parent/'S27-METHOD-LOCK.md').read_bytes())
    assert test['schema']=='ncq001s27test/1' and test['locked_sha']==sha(lock_raw)
    assert test['posthoc_test'] and not test['original_S21_test_opened']
    assert len(lock['selections'])==len(test['results'])==6
    results=[]
    for mode in ('writer','actor_oracle'):
        feats=examples(rows,mode)
        train_ex=[e for e in feats if e[0]<4]
        dev_ex=[e for e in feats if e[0]==4]
        test_ex=[e for e in feats if e[0]>=5]
        assert (len(train_ex),len(dev_ex),len(test_ex))==(32,8,16)
        for arm in ('aligned','exchanged','frozen'):
            best=None
            for seed in SEEDS:
                for step in STEPS:
                    for epoch in EPOCHS:
                        g=optimize(train_ex,seed,step,epoch,arm=='exchanged') if arm!='frozen' else [IDENTITY]*D
                        c={'mode':mode,'arm':arm,'seed':seed,'step':step,'epoch':epoch,'weights':g,
                           'weights_sha':weight_hash(g),'dev':grade(dev_ex,g),'train':grade(train_ex,g)}
                        if best is None or is_better(c,best):best=c
            reference=next(x for x in lock['selections'] if x['mode']==mode and x['arm']==arm)
            assert best==reference, f'S27 frozen DEV selection mismatch: {mode}/{arm}'
            tst=next(x for x in test['results'] if x['mode']==mode and x['arm']==arm)
            for field in ('seed','step','epoch','weights_sha','train','dev'):
                assert tst[field]==best[field],f'{mode}/{arm} {field}'
            calc=grade(test_ex,best['weights'])
            assert tst['test']==calc, f'{mode}/{arm} TEST invalid'
            results.append({'mode':mode,'arm':arm,'train':best['train'],
                'dev':best['dev'],'test':calc,'weights_sha':best['weights_sha'],
                'chosen_seed':best['seed'],'chosen_step':best['step'],'chosen_epoch':best['epoch']})
    receipt={'schema':'ncq001s27/validated','archive_sha':sha(raw),'lock_sha':sha(lock_raw),
       'test_sha':sha(test_raw),'registered':True,'num_actor_pairs':7,'train_actor_pairs':4,
       'dev_actor_pairs':1,'posthoc_transfer_pairs':2,'independent_reproduction':True,
       'original_S21_TEST_unopened':True,'results':results}
    print(json.dumps(receipt,sort_keys=True,indent=2))
if __name__=='__main__':main()
