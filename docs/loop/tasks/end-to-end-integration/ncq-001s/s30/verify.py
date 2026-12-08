#!/usr/bin/env python3
"""Independent S30 integer current/relative event-gate and streaming audit.
Never invokes Rust; native n vectors are immutable S29 original V4 CPU traces.
"""
from pathlib import Path
from importlib.util import module_from_spec,spec_from_file_location
import hashlib,json,sys
BASE=Path(__file__).resolve().parent
S29=BASE.parent/'s29'
sp=spec_from_file_location('s29_independent',S29/'verify.py')
v=module_from_spec(sp);sp.loader.exec_module(v)
TRACE_SHA='08d56080fd3827fc2dc10a6a007255f40ad264f79e918e6f12a74eaad39e8c06'
ABS_SHA='020519769e9a8e24220e54917d45aa3c0995586affd12ea7c6198d60ada4e1ed'
MODES=('delta','lag2','absolute_locked','symbolic','wrong_timing','blind','no_latch','original_v4_pairwise')
def features(r,mode):
    for t,n in enumerate(r['n']):
        if mode=='delta': prev=r['n'][t-1] if t>=1 else [0]*64
        elif mode=='lag2': prev=r['n'][t-2] if t>=2 else [0]*64
        elif mode=='absolute_locked':prev=[0]*64
        else:raise ValueError(mode)
        x=[max(-(1<<31),min((1<<31)-1,a-b)) for a,b in zip(n,prev)]
        label=v.IDS.index(r['ids'][t]) if r['ids'][t] in v.IDS else None
        yield (t,x,label)
def train_gate(train,dev,k,mode):
    pos=[0]*64;neg=[0]*64;np=nn=0
    for r in train:
        for _,n,label in features(r,mode):
            if label==k: arr=pos;np+=1
            else:arr=neg;nn+=1
            for i in range(64):arr[i]+=n[i]
    assert np and nn
    weights=[v.towardzero(pos[i],np)-v.towardzero(neg[i],nn) for i in range(64)]
    samples=[(sum(w*x for w,x in zip(weights,n)),label) for r in dev for _,n,label in features(r,mode)]
    candidate_scores=sorted(set(s for s,_ in samples))
    candidate_scores.append(candidate_scores[-1]+1)
    best=None
    for threshold in candidate_scores:
        tp=sum(s>=threshold and label==k for s,label in samples)
        fp=sum(s>=threshold and label!=k for s,label in samples)
        fn=sum(s<threshold and label==k for s,label in samples)
        rank=(1000*tp-5000*fp-1000*fn,-fp,tp,threshold)
        g={'class':v.CLASSES[k],'weights':weights,'threshold':threshold,
            'train_positive':np,'train_negative':nn,'dev_tp':tp,'dev_fp':fp,'dev_fn':fn}
        if best is None or rank>best[0]:best=(rank,g)
    return best[1]
def stream(r,mode,gates):
    assert mode in ('delta','lag2')
    stored=[];previous=None;second_previous=None;pending=None
    value_next=False;query=None;cues=[[],[],[]];conflicts=0
    for t,(token,n) in enumerate(zip(r['ids'],r['n'])):
        if value_next:
            if pending is None:conflicts+=1
            else:stored.append((pending,token));pending=None
            value_next=False
        base=previous if mode=='delta' else second_previous
        if base is None:base=[0]*64
        x=[max(-(1<<31),min((1<<31)-1,a-b)) for a,b in zip(n,base)]
        hits=[v.gate(g,x) for g in gates]
        if sum(hits)>1:conflicts+=1
        if hits[0]:
            cues[0].append(t)
            if previous is None:conflicts+=1
            else:pending=previous.copy()
        if hits[1]:
            cues[1].append(t)
            if pending is not None and not value_next:value_next=True
            else:conflicts+=1
        if hits[2]:
            cues[2].append(t)
            if len(stored)>=2:
                if previous is None:conflicts+=1
                else:query=previous.copy()
            else:conflicts+=1
        second_previous=previous
        previous=n
    event_exact=cues==[r['source_relation_cues'],r['article_cues'],r['query_cues']]
    ready=(conflicts==0 and not value_next and pending is None and len(stored)==2
           and query is not None and list(map(len,cues))==[2,2,1])
    prediction=None;margin=None;correct=False
    if ready:
        scores=[v.native_score(query,key) for key,_ in stored]
        winner=0 if scores[0]>scores[1] else 1 if scores[1]>scores[0] else None
        if winner is not None:
            prediction=stored[winner][1]
            correct=prediction==r['gold_value_token_id']
        gold=[j for j,(_,value) in enumerate(stored) if value==r['gold_value_token_id']]
        if len(gold)==1:
            g=gold[0];margin=scores[g]-scores[1-g]
            correct=correct and margin>0
    return {'article':r['article'],'reversed':r['reversed'],'swapped_assignment':r['swapped_assignment'],
        'side':r['side'],'mode':mode,'cue_source':cues[0],'cue_article':cues[1],
        'cue_query':cues[2],'conflicts':conflicts,'stored':len(stored),
        'value_ids':[x[1] for x in stored],'query_found':query is not None,
        'events_exact':event_exact,'predicted':prediction,'margin':margin,
        'correct':correct,'original_baseline_correct':r['original_pair_correct']}
def run(r,mode,delta,lag2,absolute):
    if mode in ('delta','lag2'):return stream(r,mode,delta if mode=='delta' else lag2)
    if mode=='absolute_locked':
        result=v.run(r,'learned',absolute)
        result['mode']='absolute_locked'
        return result
    return v.run(r,mode,absolute)
def main():
    assert len(sys.argv)==2,'Usage verify.py EVIDENCE_DIR'
    evidence=Path(sys.argv[1])
    raw=(S29/'evidence/native56.jsonl').read_bytes()
    assert v.sha(raw)==TRACE_SHA
    rows=[json.loads(x) for x in raw.splitlines()]
    assert len(rows)==56
    assert {(r['article'],r['reversed'],r['swapped_assignment'],r['side']) for r in rows}=={
       (a,o,s,j) for a in range(7) for o in (False,True) for s in (False,True) for j in (0,1)}
    abs_raw=(S29/'evidence/DEV-LOCK.json').read_bytes()
    assert v.sha(abs_raw)==ABS_SHA
    abs_gate=json.loads(abs_raw)['gates']
    lock_raw=(evidence/'DEV-LOCK.json').read_bytes()
    transfer_raw=(evidence/'TRANSFER-ONCE.jsonl').read_bytes()
    lock=json.loads(lock_raw);transfer=json.loads(transfer_raw)
    assert lock['schema']=='ncq001s30/1' and lock['trace_sha']==TRACE_SHA
    assert lock['source_sha']==v.sha((BASE/'src/main.rs').read_bytes())
    assert lock['order_sha']==v.sha((BASE.parent/'S30-ORDER.md').read_bytes())
    assert lock['prior_abs_lock_sha']==ABS_SHA
    assert not lock['transfer_opened']
    assert transfer['schema']=='ncq001s30-transfer/1'
    assert transfer['locked_sha']==v.sha(lock_raw)
    assert transfer['posthoc_already_exposed'] and transfer['original_S21_TEST_unopened']
    train=[x for x in rows if x['article']<4]
    dev=[x for x in rows if x['article']==4]
    post=[x for x in rows if x['article']>=5]
    assert (len(train),len(dev),len(post))==(32,8,16)
    delta=[train_gate(train,dev,j,'delta') for j in range(3)]
    lag2=[train_gate(train,dev,j,'lag2') for j in range(3)]
    assert delta==lock['delta_gates'],'independently selected delta thresholds/centroids differ'
    assert lag2==lock['lag2_gates'],'independently selected lag2 thresholds/centroids differ'
    summary={}
    for mode in MODES:
        observed={}
        for split,items in [('train',train),('dev',dev),('posthoc_transfer',post)]:
            details=[run(x,mode,delta,lag2,abs_gate) for x in items]
            g=v.grade(details)
            observed[split]=g
            if split=='train':assert g==lock['train_scores'][mode],f'TRAIN {mode}'
            elif split=='dev':assert g==lock['dev_scores'][mode],f'DEV {mode}'
            else:
                assert g==transfer['results'][mode]['grade'],f'TRANSFER GRADE {mode}'
                assert details==transfer['results'][mode]['details'],f'TRANSFER ROW {mode}'
        summary[mode]=observed
    payload={'schema':'ncq001s30-independent/1','original_native_trace_sha':TRACE_SHA,
       'prior_absolute_lock_sha':ABS_SHA,'s30_dev_sha':v.sha(lock_raw),
       's30_transfer_sha':v.sha(transfer_raw),
       'relative_centroids_independently_recomputed':True,
       'integer_thresholds_independently_recomputed':True,
       'streaming_native_integer_reads_independently_recomputed':True,
       'actor_disjoint_within_exposed_archive':True,
       'original_S21_TEST_unopened':True,
       'families':{
            family:{g['class']:{'tp':g['dev_tp'],'fp':g['dev_fp'],'fn':g['dev_fn']} for g in gates}
            for family,gates in [('delta',delta),('lag2',lag2)]
       },
       'results':summary}
    print(json.dumps(payload,indent=2,sort_keys=True))
if __name__=='__main__':main()
