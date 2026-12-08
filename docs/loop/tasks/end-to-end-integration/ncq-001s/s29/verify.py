#!/usr/bin/env python3
"""Independent reproduction of S29 integer gate training, stream latching and transfer scoring."""
from pathlib import Path
from collections import Counter
import json,hashlib,sys
BASE=Path(__file__).resolve().parent
TRACE_SHA="08d56080fd3827fc2dc10a6a007255f40ad264f79e918e6f12a74eaad39e8c06"
IDS=(2591,265,2028)
CLASSES=("source_cue","article_cue","query_cue")
MODES=("learned","symbolic","wrong_timing","blind","no_latch","original_v4_pairwise")
def sha(b):return hashlib.sha256(b).hexdigest()
def towardzero(a,b):
    assert b>0
    return (abs(a)//b)*(-1 if a<0 else 1)
def native_score(a,b):
    assert len(a)==len(b)==64
    s=sum(x*y for x,y in zip(a,b))
    return max(-(1<<31),min((1<<31)-1,(s+(1<<17))>>18))
def features(trace):
    for t,(token,n) in enumerate(zip(trace['ids'],trace['n'])):
        assert len(n)==64
        label=IDS.index(token) if token in IDS else None
        yield(t,n,label)
def train_gate(train,dev,k):
    pos=[0]*64;neg=[0]*64;np=nn=0
    for r in train:
        for _,n,label in features(r):
            if label==k:arr=pos;np+=1
            else:arr=neg;nn+=1
            for i in range(64):arr[i]+=n[i]
    assert np>0 and nn>0
    weights=[towardzero(pos[i],np)-towardzero(neg[i],nn) for i in range(64)]
    sample=[(sum(w*v for w,v in zip(weights,n)),label) for r in dev for _,n,label in features(r)]
    thresholds=sorted(set(x for x,_ in sample))
    thresholds.append(thresholds[-1]+1)
    best=None
    for threshold in thresholds:
        tp=sum(x>=threshold and y==k for x,y in sample)
        fp=sum(x>=threshold and y!=k for x,y in sample)
        fn=sum(x<threshold and y==k for x,y in sample)
        objective=(1000*tp-5000*fp-1000*fn,-fp,tp,threshold)
        if best is None or objective>best[0]:
            best=(objective,{'class':CLASSES[k],'weights':weights,'threshold':threshold,
                             'train_positive':np,'train_negative':nn,
                             'dev_tp':tp,'dev_fp':fp,'dev_fn':fn})
    return best[1]
def gate(g,n):return sum(x*y for x,y in zip(g['weights'],n))>=g['threshold']
def run(trace,mode,gates):
    assert mode in MODES
    stored=[];last=None;pending=None;value_next=False;query_latch=None
    cues=[[],[],[]];conflicts=0
    for t,(token,n) in enumerate(zip(trace['ids'],trace['n'])):
        if value_next:
            if pending is None:conflicts+=1
            else:stored.append((pending,token));pending=None
            value_next=False
        hits=([gate(g,n) for g in gates] if mode=="learned"
              else [token==v for v in IDS])
        if sum(hits)>1:conflicts+=1
        if hits[0]:
            cues[0].append(t)
            if last is None:conflicts+=1
            else:pending=n.copy() if mode=="wrong_timing" else last.copy()
        if hits[1]:
            cues[1].append(t)
            if pending is not None and not value_next:value_next=True
            else:conflicts+=1
        if hits[2]:
            cues[2].append(t)
            if len(stored)>=2:
                if last is None:conflicts+=1
                else:query_latch=n.copy() if mode=="wrong_timing" else last.copy()
            else:conflicts+=1
        last=n
    expected=[trace['source_relation_cues'],trace['article_cues'],trace['query_cues']]
    events_exact=cues==expected
    ready=(conflicts==0 and not value_next and pending is None and len(stored)==2
          and query_latch is not None and len(cues[0])==2 and len(cues[1])==2 and len(cues[2])==1)
    predicted=None;margin=None;correct=False
    if ready:
        scores=[native_score(query_latch,k) for k,_ in stored]
        winner=0 if scores[0]>scores[1] else 1 if scores[1]>scores[0] else None
        if winner is not None:
            predicted=stored[winner][1]
            correct=predicted==trace['gold_value_token_id']
        gold=[i for i,(_,v) in enumerate(stored) if v==trace['gold_value_token_id']]
        if len(gold)==1:
            g=gold[0]
            margin=scores[g]-scores[1-g]
            correct=correct and margin>0
    mode_selected=mode
    if mode in ("blind","no_latch","original_v4_pairwise"):
        if mode=="blind":
            predicted=stored[0][1] if stored else None
            correct=predicted==trace['gold_value_token_id']
            margin=None
        else:
            predicted=None
            correct=False
            margin=None
            query_latch=None
        if mode=="original_v4_pairwise":
            correct=trace['original_pair_correct']
            margin=trace['original_source_scores'][trace['side']]-trace['original_source_scores'][1-trace['side']]
    return {'article':trace['article'],'reversed':trace['reversed'],'swapped_assignment':trace['swapped_assignment'],
            'side':trace['side'],'mode':mode_selected,'cue_source':cues[0],
            'cue_article':cues[1],'cue_query':cues[2],'conflicts':conflicts,
            'stored':len(stored),'value_ids':[x[1] for x in stored],
            'query_found':query_latch is not None,'events_exact':events_exact,
            'predicted':predicted,'margin':margin,'correct':correct,
            'original_baseline_correct':trace['original_pair_correct']}
def grade(details):
    z=sorted(details,key=lambda r:(r['article'],r['reversed'],r['swapped_assignment'],r['side']))
    assert len(z)%8==0
    complete=reciprocal=0
    for start in range(0,len(z),8):
        full=True
        for i in range(start,start+8,2):
            assert z[i]['side']==0 and z[i+1]['side']==1
            passed=z[i]['correct'] and z[i+1]['correct']
            reciprocal+=int(passed);full=full and passed
        complete+=int(full)
    return {'articles':len(z)//8,'conditions':len(z)//2,'questions':len(z),
            'complete':complete,'reciprocal':reciprocal,'correct':sum(x['correct'] for x in z),
            'event_exact':sum(x['events_exact'] for x in z),
            'stored_two':sum(x['stored']==2 for x in z),
            'query_found':sum(x['query_found'] for x in z),
            'conflicts':sum(x['conflicts'] for x in z)}
def main():
    assert len(sys.argv)==2,'Usage: verify.py RECEIPT_DIR'
    root=Path(sys.argv[1])
    raw=(BASE/'evidence/native56.jsonl').read_bytes()
    assert sha(raw)==TRACE_SHA
    rows=[json.loads(x) for x in raw.splitlines()]
    assert len(rows)==56
    combos={(a,r,s,t) for a in range(7) for r in (False,True) for s in (False,True) for t in (0,1)}
    assert {(x['article'],x['reversed'],x['swapped_assignment'],x['side']) for x in rows}==combos
    for r in rows:
        assert r['schema']=='ncq001s29/original-native-trace'
        assert r['native_key_lag_and_score_parity']
        assert r['gold_value_token_id']==r['actual_value_token_ids'][r['side']]
        assert len(r['n'])==len(r['ids'])
        assert sum(x==IDS[0] for x in r['ids'])==2
        assert sum(x==IDS[1] for x in r['ids'])==2
        assert sum(x==IDS[2] for x in r['ids'])==1
        assert all(r['ids'][t]==IDS[0] for t in r['source_relation_cues'])
        assert all(r['ids'][t]==IDS[1] for t in r['article_cues'])
        assert all(r['ids'][t]==IDS[2] for t in r['query_cues'])
        assert r['original_pair_correct']==(r['original_source_scores'][r['side']]>r['original_source_scores'][1-r['side']])
    lock_raw=(root/'DEV-LOCK.json').read_bytes()
    test_raw=(root/'TRANSFER-ONCE.jsonl').read_bytes()
    lock=json.loads(lock_raw);test=json.loads(test_raw)
    assert lock['schema']=='ncq001s29/1' and lock['trace_sha']==TRACE_SHA
    assert lock['source_sha']==sha((BASE/'src/main.rs').read_bytes())
    assert lock['order_sha']==sha((BASE.parent/'S29-ORDER.md').read_bytes())
    assert lock['method_sha']==sha((BASE.parent/'S29-METHOD-LOCK.md').read_bytes())
    assert not lock['transfer_opened']
    assert test['schema']=='ncq001s29-transfer/1' and test['locked_sha']==sha(lock_raw)
    assert test['posthoc_already_exposed'] and test['original_S21_TEST_unopened']
    train=[x for x in rows if x['article']<4]
    dev=[x for x in rows if x['article']==4]
    transfer=[x for x in rows if x['article']>=5]
    assert (len(train),len(dev),len(transfer))==(32,8,16)
    learned=[train_gate(train,dev,k) for k in range(3)]
    assert learned==lock['gates'],'independent gate centroid or DEV threshold selection differed'
    out={}
    for mode in MODES:
        tr=grade([run(r,mode,learned) for r in train])
        dv=grade([run(r,mode,learned) for r in dev])
        post=[run(r,mode,learned) for r in transfer]
        gt=grade(post)
        assert tr==lock['train_scores'][mode],f'{mode} TRAIN mismatch'
        assert dv==lock['dev_scores'][mode],f'{mode} DEV mismatch'
        assert post==test['results'][mode]['details'],f'{mode} transfer row mismatch'
        assert gt==test['results'][mode]['grade'],f'{mode} transfer grade mismatch'
        out[mode]={'train':tr,'dev':dv,'posthoc_transfer':gt}
    summary={'schema':'ncq001s29-independent/1','native_trace_sha':TRACE_SHA,
       'dev_lock_sha':sha(lock_raw),'one_open_posthoc_transfer_sha':sha(test_raw),
       'gate_training_independent':True,'stream_latching_independent':True,
       'native_integer_scores_independent':True,'original_S21_TEST_unopened':True,
       'historical_actor_and_value_roster':True,'results':out,
       'learned_gate_dev_confusion':{x['class']:{'tp':x['dev_tp'],'fp':x['dev_fp'],'fn':x['dev_fn']} for x in learned}}
    print(json.dumps(summary,indent=2,sort_keys=True))
if __name__=='__main__':main()
