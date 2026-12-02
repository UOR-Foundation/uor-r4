#!/usr/bin/env python3
"""Independent S31 quaternion Q15 and original KV streaming reproduction.

No Rust research binary or native model invoked: original native per-token states
were frozen in S29. Verifies ALL selected gate vectors/thresholds and every
TRAIN/DEV/posthoc transfer decision in four-byte integer arithmetic.
"""
from pathlib import Path
from importlib.util import module_from_spec,spec_from_file_location
import json,hashlib,math,sys
BASE=Path(__file__).resolve().parent
S29=BASE.parent/'s29'
S30=BASE.parent/'s30'
sp=spec_from_file_location('s29_independent_s31',S29/'verify.py')
v=module_from_spec(sp);sp.loader.exec_module(v)
TRACE_SHA='08d56080fd3827fc2dc10a6a007255f40ad264f79e918e6f12a74eaad39e8c06'
ABS_SHA='020519769e9a8e24220e54917d45aa3c0995586affd12ea7c6198d60ada4e1ed'
DELTA_SHA='803baf43e4bec1eb86d6f40da61320005d99d0f7b2464d242471fa18bbe1206a'
Q15=1<<15
ACT_CLAMP=1<<22
MODES=('right','left','wrong_lag','absolute_locked','delta_locked','symbolic','wrong_timing','blind','no_latch','original_v4_pairwise')
def qround(x):
    return max(-ACT_CLAMP,min(ACT_CLAMP,(x+16384)>>15))
def normq(vals):
    assert len(vals)==4
    nn=math.isqrt(sum(x*x for x in vals))
    if nn==0:return [Q15,0,0,0]
    # nearest integer, symmetric sign; clamp to Q15_ONE.
    return [max(-Q15,min(Q15, (abs(x)*Q15+nn//2)//nn * (1 if x>=0 else -1))) for x in vals]
def mul(a,b):
    assert len(a)==len(b)==4
    a0,a1,a2,a3=a
    b0,b1,b2,b3=b
    return [
        qround(a0*b0-a1*b1-a2*b2-a3*b3),
        qround(a0*b1+a1*b0+a2*b3-a3*b2),
        qround(a0*b2-a1*b3+a2*b0+a3*b1),
        qround(a0*b3+a1*b2-a2*b1+a3*b0)
    ]
def conj(a):return [a[0],-a[1],-a[2],-a[3]]
def feature(cur,prev,prev2,mode):
    assert len(cur)==64
    if mode=='absolute_locked':return cur.copy()
    if mode=='delta_locked':
        p=prev if prev is not None else [0]*64
        return [max(-(1<<31),min((1<<31)-1,a-b)) for a,b in zip(cur,p)]
    assert mode in ('right','left','wrong_lag')
    older=prev2 if mode=='wrong_lag' else prev
    out=[]
    for lane in range(16):
        pos=lane*4
        q=normq(cur[pos:pos+4])
        older_q=normq(older[pos:pos+4]) if older is not None else [Q15,0,0,0]
        rel=mul(conj(older_q),q) if mode=='left' else mul(q,conj(older_q))
        out.extend(rel)
    assert len(out)==64
    return out
def examples(row,mode):
    for t,cur in enumerate(row['n']):
        prev=row['n'][t-1] if t>=1 else None
        prev2=row['n'][t-2] if t>=2 else None
        n=feature(cur,prev,prev2,mode)
        token=row['ids'][t]
        truth=v.IDS.index(token) if token in v.IDS else None
        yield t,n,truth
def train_gate(train,dev,k,mode):
    pos=[0]*64;neg=[0]*64;np=nn=0
    for row in train:
        for _,n,truth in examples(row,mode):
            if truth==k:total=pos;np+=1
            else:total=neg;nn+=1
            for j in range(64):total[j]+=n[j]
    assert np and nn
    weights=[v.towardzero(pos[j],np)-v.towardzero(neg[j],nn) for j in range(64)]
    samples=[(sum(w*x for w,x in zip(weights,n)),label) for row in dev for _,n,label in examples(row,mode)]
    thresholds=sorted({score for score,_ in samples})
    thresholds.append(thresholds[-1]+1)
    best=None
    for threshold in thresholds:
        tp=sum(s>=threshold and label==k for s,label in samples)
        fp=sum(s>=threshold and label!=k for s,label in samples)
        fn=sum(s<threshold and label==k for s,label in samples)
        rank=(1000*tp-5000*fp-1000*fn,-fp,tp,threshold)
        g={'class':v.CLASSES[k],'weights':weights,'threshold':threshold,
           'train_positive':np,'train_negative':nn,'dev_tp':tp,'dev_fp':fp,'dev_fn':fn}
        if best is None or rank>best[0]:best=(rank,g)
    return best[1]
def stream(row,mode,gates):
    stored=[]
    last=None
    last2=None
    pending=None
    value_next=False
    query=None
    cues=[[],[],[]]
    conflicts=0
    for t,(token,cur) in enumerate(zip(row['ids'],row['n'])):
        if value_next:
            if pending is None:conflicts+=1
            else:stored.append((pending,token));pending=None
            value_next=False
        x=feature(cur,last,last2,mode)
        hits=[v.gate(g,x) for g in gates]
        if sum(hits)>1:conflicts+=1
        if hits[0]:
            cues[0].append(t)
            if last is None:conflicts+=1
            else:pending=last.copy()
        if hits[1]:
            cues[1].append(t)
            if pending is not None and not value_next:value_next=True
            else:conflicts+=1
        if hits[2]:
            cues[2].append(t)
            if len(stored)>=2:
                if last is None:conflicts+=1
                else:query=last.copy()
            else:conflicts+=1
        last2=last
        last=cur
    event_exact=cues==[row['source_relation_cues'],row['article_cues'],row['query_cues']]
    ready=(conflicts==0 and not value_next and pending is None and len(stored)==2
           and query is not None and [len(c) for c in cues]==[2,2,1])
    predicted=None;margin=None;correct=False
    if ready:
        scores=[v.native_score(query,key) for key,_ in stored]
        winner=0 if scores[0]>scores[1] else 1 if scores[1]>scores[0] else None
        if winner is not None:
            predicted=stored[winner][1]
            correct=predicted==row['gold_value_token_id']
        gold=[idx for idx,(_,value) in enumerate(stored) if value==row['gold_value_token_id']]
        if len(gold)==1:
            g=gold[0]
            margin=scores[g]-scores[1-g]
            correct=correct and margin>0
    return {
      'article':row['article'],'reversed':row['reversed'],
      'swapped_assignment':row['swapped_assignment'],'side':row['side'],
      'mode':mode,'cue_source':cues[0],'cue_article':cues[1],'cue_query':cues[2],
      'conflicts':conflicts,'stored':len(stored),'value_ids':[z[1] for z in stored],
      'query_found':query is not None,'events_exact':event_exact,
      'predicted':predicted,'margin':margin,'correct':correct,
      'original_baseline_correct':row['original_pair_correct']
    }
def run(row,mode,right,left,wrong,absolute,delta):
    family={'right':right,'left':left,'wrong_lag':wrong,
            'absolute_locked':absolute,'delta_locked':delta}
    if mode in family:return stream(row,mode,family[mode])
    return v.run(row,mode,absolute)
def main():
    assert len(sys.argv)==2,'Usage verify.py EVIDENCE_DIR'
    evidence=Path(sys.argv[1])
    raw=(S29/'evidence/native56.jsonl').read_bytes()
    assert v.sha(raw)==TRACE_SHA
    rows=[json.loads(x) for x in raw.splitlines()]
    assert len(rows)==56
    expected={(a,r,s,t) for a in range(7) for r in (False,True) for s in (False,True) for t in (0,1)}
    assert {(r['article'],r['reversed'],r['swapped_assignment'],r['side']) for r in rows}==expected
    abs_bytes=(S29/'evidence/DEV-LOCK.json').read_bytes()
    delta_bytes=(S30/'evidence/DEV-LOCK.json').read_bytes()
    assert v.sha(abs_bytes)==ABS_SHA and v.sha(delta_bytes)==DELTA_SHA
    abs_gates=json.loads(abs_bytes)['gates']
    delta_gates=json.loads(delta_bytes)['delta_gates']
    locked_raw=(evidence/'DEV-LOCK.json').read_bytes()
    test_raw=(evidence/'TRANSFER-ONCE.jsonl').read_bytes()
    lock=json.loads(locked_raw);test=json.loads(test_raw)
    assert lock['schema']=='ncq001s31/1'
    assert lock['trace_sha']==TRACE_SHA
    assert lock['source_sha']==v.sha((BASE/'src/main.rs').read_bytes())
    assert lock['order_sha']==v.sha((BASE.parent/'S31-ORDER.md').read_bytes())
    assert lock['prior_abs_lock_sha']==ABS_SHA
    assert lock['prior_delta_lock_sha']==DELTA_SHA
    assert not lock['transfer_opened']
    assert test['schema']=='ncq001s31-transfer/1'
    assert test['locked_sha']==v.sha(locked_raw)
    assert test['posthoc_already_exposed'] and test['original_S21_TEST_unopened']
    train=[r for r in rows if r['article']<4]
    dev=[r for r in rows if r['article']==4]
    post=[r for r in rows if r['article']>=5]
    assert (len(train),len(dev),len(post))==(32,8,16)
    new={}
    for mode,lock_key in [('right','right_gates'),('left','left_gates'),('wrong_lag','wrong_lag_gates')]:
        new[mode]=[train_gate(train,dev,k,mode) for k in range(3)]
        assert new[mode]==lock[lock_key], f'independent native Q15 {mode} centroid/threshold failure'
    results={}
    for mode in MODES:
        detail={}
        for split,pop in [('train',train),('dev',dev),('posthoc_transfer',post)]:
            records=[run(r,mode,new['right'],new['left'],new['wrong_lag'],abs_gates,delta_gates) for r in pop]
            grade=v.grade(records)
            if split=='train':assert grade==lock['train_scores'][mode],f'TRAIN {mode}'
            elif split=='dev':assert grade==lock['dev_scores'][mode],f'DEV {mode}'
            else:
                assert grade==test['results'][mode]['grade'],f'TEST aggregate {mode}'
                assert records==test['results'][mode]['details'],f'TEST row {mode}'
            detail[split]=grade
        results[mode]=detail
    # Exact quaternion invariant for a noncommutative pair; no strings, no floats.
    qi=[0,Q15,0,0];qj=[0,0,Q15,0]
    assert mul(qi,qj)!=mul(qj,qi)
    report={'schema':'ncq001s31-independent/1',
      'native_integer_quaternion_and_unit_normalization_independent':True,
      'native_integer_event_gates_independent':True,
      'native_integer_memory_read_independent':True,
      'original_v4_states_unmodified':True,'original_S21_TEST_unopened':True,
      'historically_exposed_actor_and_value_population':True,
      'trace_sha':TRACE_SHA,'prior_absolute_sha':ABS_SHA,'prior_delta_sha':DELTA_SHA,
      'dev_lock_sha':v.sha(locked_raw),'transfer_once_sha':v.sha(test_raw),
      'gate_dev':{
         mode:{g['class']:{'tp':g['dev_tp'],'fp':g['dev_fp'],'fn':g['dev_fn']} for g in new[mode]}
         for mode in ('right','left','wrong_lag')
      },
      'results':results}
    print(json.dumps(report,indent=2,sort_keys=True))
if __name__=='__main__':main()
