#!/usr/bin/env python3
"""S32 full-native receipt validation and original Codex-4432 eight-arm byte-equivalence.

No native model inference here. Reads exact published original DEV/holdout and new
S32 nine-arm receipts, independently verifies source ranks, native memory/copy
provenance, self-fed output grading and episode capture/release logic.
"""
from collections import defaultdict
from pathlib import Path
import hashlib,json,sys,os
ROOT=Path(__file__).resolve().parent
PUBLISHED=Path(os.environ.get('S32_PUBLISHED_EVIDENCE_ROOT',str(Path.home()/'uor-r4/docs/loop/tasks/end-to-end-integration/codex-4432/evidence/raw')))
SHA={'dev':'5836f23fad6941df8e6c10c964566bb336aeab6e4fcfa399f0c8510282a39bc6',
     'holdout':'edf8bf2da04fdb0d57643219aec86d0aa483b54a74d12b602a3e6eb83d35b37b'}
ORIGINAL=('stock','learned','wrong','exchanged','oracle_capture','oracle_all','instant','unprotected')
NEW='episode_protect'
ALL=ORIGINAL+(NEW,)
def sha(b):return hashlib.sha256(b).hexdigest()
def load(path):return [json.loads(x) for x in path.read_bytes().splitlines() if x]
def identity(r):return tuple(r[k] for k in ('split','pair','template','order','assignment','ask','arm'))
def ctx(r):return tuple(r[k] for k in ('split','pair','template','order','assignment'))
def trial_grade(r):
    assert r['gain']==65536 and len(r['values'])==2 and len(r['ends'])==3
    assert len(r['memory'])==len(r['write_codes'])
    assert r['generated'] and len(r['generated'])<=8
    assert r['target'] in (0,1) and r['ask'] in (0,1)
    assert r['stop'] in ('eos','bos','cap')
    assert all(len(e)==7 for e in r['memory'])
    assert all(e[0]>0 for e in r['memory'])
    assert all(isinstance(z,int) for e in r['memory'] for z in e)
    target=r['values'][r['target']]
    other=r['values'][1-r['target']]
    a=next(e for e in r['memory'] if e[0]==target)
    b=next(e for e in r['memory'] if e[0]==other)
    assert r['expected_id']==a[1]
    pair=a[3]>b[3]
    full=all(e[0]==a[0] or e[3]<a[3] for e in r['memory'])
    target_mass=a[4]>0
    first=r['generated'][0]==r['expected_id']
    strict=r['generated']==[r['expected_id'],r['eos_id']]
    eos=r['stop']=='eos'
    txt=r['decoded_text'].strip()
    fmt=eos and (txt[:-1] if txt.endswith('.') else txt).rstrip()==r['expected_word']
    assert r['strict']==strict
    assert r['formatted']==fmt
    origin_correct=a[6]==r['ends'][r['target']]
    # Stored source key points to the already consumed actor, not a future value.
    if a[6]>=0:assert a[6]<a[0]
    return {'pair':int(pair),'full':int(full),'target_mass':int(target_mass),
            'first':int(first),'formatted':int(fmt),'eos':int(eos),
            'strict':int(strict),'origin_correct':int(origin_correct)}
def episode_audit(r):
    assert r['arm']==NEW
    active=False;captures=0;vetoes=0;releases=0
    for t,e in enumerate(r['events']):
        step,signal,protect,origin,live,pend=e
        assert step==t
        if signal and active:
            vetoes+=1;assert origin==-1
        elif signal and t>0 and not active:
            captures+=1;assert origin==t-1;active=True
        if pend and active:
            releases+=1;active=False
    assert vetoes==r['episode_vetoed'],f"veto mismatch {identity(r)}"
    assert releases==r['episode_releases'],f"release mismatch {identity(r)}"
    return {'captures':captures,'vetoes':vetoes,'releases':releases,
            'source_episodes':sum(0<=e[3] and e[3] in r['ends'][:2] for e in r['events']),
            'capture_overwrites':sum(0<=e[3] and e[3] not in r['ends'] for e in r['events'])}
def report(split,path):
    original_path=PUBLISHED/f'{split}.jsonl'
    original_raw=original_path.read_bytes()
    assert sha(original_raw)==SHA[split],f"Source archive drift {split}"
    previous=load(original_path)
    rows=load(path)
    assert len(rows)==(128 if split=='dev' else 256)*9
    assert len(previous)==(128 if split=='dev' else 256)*8
    historic={identity(r):r for r in previous}
    assert len(historic)==len(previous)
    registered={identity(r):r for r in rows}
    assert len(registered)==len(rows)
    assert set(r['arm'] for r in rows)==set(ALL)
    old_keys=set(historic)
    assert old_keys.issubset(registered)
    # Exact equality of every original published result, except two newly added
    # episode-only diagnostic counters (zero on all eight original arms).
    for k,v in historic.items():
        new=registered[k].copy()
        assert new.pop('episode_vetoed')==0
        assert new.pop('episode_releases')==0
        assert v==new,f"Original native arm drift {k}"
    grouped=defaultdict(list)
    summary={}
    for r in rows:
        z=trial_grade(r)
        grouped[(r['arm'],ctx(r))].append((r,z))
    for arm in ALL:
        gs=[(key,val) for key,val in grouped.items() if key[0]==arm]
        assert len(gs)==(64 if split=='dev' else 128)
        assert all(len(val)==2 and {v['ask'] for v,_ in val}=={0,1} for _,val in gs)
        rr=[(r,z) for _,val in gs for r,z in val]
        out={key:sum(z[key] for _,z in rr) for key in ('pair','full','target_mass','first','formatted','eos','strict','origin_correct')}
        out['contexts']=len(gs);out['questions']=len(rr)
        out['reciprocal_pair']=sum(all(z['pair'] for _,z in val) for _,val in gs)
        out['reciprocal_full']=sum(all(z['full'] for _,z in val) for _,val in gs)
        out['all_wordings_pass']=sum(all(all(z['full'] for _,z in val)
             for (name,c),val in gs if c[1]==pair)
             for pair in sorted({c[1] for (name,c),_ in gs}))
        if arm==NEW:
            audits=[episode_audit(r) for r,_ in rr]
            for k in audits[0]:
                out[k]=sum(z[k] for z in audits)
            out['by_template']={}
            for template in range(4):
                block=[(r,z) for r,z in rr if r['template']==template]
                out['by_template'][str(template)]={'questions':len(block),'formatted':sum(z['formatted'] for _,z in block),
                  'correct_origin':sum(z['origin_correct'] for _,z in block),
                  'reciprocal_full':sum(all(z['full'] for _,z in val)
                    for (a,c),val in gs if c[2]==template)}
        summary[arm]=out
    return {'split':split,'published_sha':SHA[split],'new_sha':sha(path.read_bytes()),
             'original_eight_arms_exact':True,'controls':summary}
def main():
    assert len(sys.argv)==3,'usage S32 verify.py DEV_JSONL HOLDOUT_JSONL'
    dev=report('dev',Path(sys.argv[1]))
    hold=report('holdout',Path(sys.argv[2]))
    print(json.dumps({'schema':'s32-native-baseline-and-episode-audit/1',
        'original_model_sha':'672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e',
        'prior_published_model_sha':'96c3892cbf03097c2d2b47736247d3f843c75f1b968074dbfca5501f6fcb6b7c',
        'original_S21_TEST_unopened':True,'retrospective_exposed_holdout':True,
        'dev':dev,'holdout':hold},sort_keys=True,indent=2))
if __name__=='__main__':main()
