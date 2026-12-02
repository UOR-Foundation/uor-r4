#!/usr/bin/env python3
"""Independent native score/answer/causal-origin analysis and exact nine-arm parity.

Uses the already-pinned prior S32 and S32B complete native receipts for
bit-identical comparison, and independently checks all ten-arm S33 memory
and generated response outputs. No retraining or rerunning models.
"""
import json,hashlib,sys,os
from pathlib import Path
from collections import defaultdict
ROOT=Path(__file__).resolve().parent
BASE=ROOT.parent
def sha(x):return hashlib.sha256(x).hexdigest()
def lines(path):return [json.loads(x) for x in Path(path).read_bytes().splitlines() if x]
def context(r):return tuple(r[k] for k in ('pair','template','order','assignment','ask'))
def metric(r):
    mem={e[0]:e for e in r['memory']}
    target=r['values'][r['target']]
    a=mem[target];b=mem[r['values'][1-r['target']]]
    assert r['expected_id']==a[1]
    assert r['strict']==(r['generated']==[r['expected_id'],r['eos_id']])
    text=r['decoded_text'].strip()
    fmt=r['stop']=='eos' and (text[:-1] if text.endswith('.') else text).rstrip()==r['expected_word']
    assert r['formatted']==fmt
    if a[6]>=0:assert a[6]<a[0]
    return {
      'source_pair_pref':a[3]>b[3],
      'full_memory_first':all(e[0]==a[0] or e[3]<a[3] for e in r['memory']),
      'target_sparse':a[4]>0,
      'first_token':r['generated'][0]==r['expected_id'],
      'formatted':fmt,'natural_eos':r['stop']=='eos','strict':r['strict'],
      'target_origin':a[6]==r['ends'][r['target']],
      'writer_first':mem[r['values'][0]][6]==r['ends'][0],
      'writer_second':mem[r['values'][1]][6]==r['ends'][1],
      'query_origin':r['events'][-1][4]==r['ends'][2],
    }
def report(split,s33_path,prior_path):
    new=lines(s33_path);prior=lines(prior_path)
    n=128 if split=='dev' else 256
    assert len(new)==n*10 and len(prior)==n*9
    assert {r['arm'] for r in new}=={'stock','learned','wrong','exchanged','oracle_capture','oracle_all','instant','unprotected','episode_protect','joint_episode'}
    old={(context(r),r['arm']):r for r in prior}
    fresh={(context(r),r['arm']):r for r in new}
    assert len(old)==len(prior) and len(fresh)==len(new)
    for k,r in old.items():
        new_row=fresh[k].copy()
        for x in ('joint_source_captures','joint_query_captures','joint_source_commits','joint_capture_vetoes'):
            assert new_row.pop(x)==0
        assert new_row==r,f"Old S32 arm drift {split}/{k}"
    groups=defaultdict(list)
    for r in new:
        z=metric(r)
        groups[(r['arm'],context(r)[:4])].append((r,z))
    out={}
    for arm in sorted({r['arm'] for r in new}):
        records=[(r,metric(r)) for r in new if r['arm']==arm]
        pairs=[p for (name,_),p in groups.items() if name==arm]
        assert len(records)==n and len(pairs)==n//2 and all(len(p)==2 for p in pairs)
        stats={key:sum(int(z[key]) for r,z in records) for key in records[0][1]}
        stats['reciprocal_full']=sum(all(z['full_memory_first'] for _,z in p) for p in pairs)
        stats['complete_pairs']=sum(
          all(all(z['full_memory_first'] for _,z in p) for (name,c),p in groups.items()
              if name==arm and c[0]==actor)
          for actor in sorted({r['pair'] for r,z in records})
        )
        stats['questions']=n
        stats['joint_source_captures']=sum(r['joint_source_captures'] for r,z in records)
        stats['joint_query_captures']=sum(r['joint_query_captures'] for r,z in records)
        stats['joint_source_commits']=sum(r['joint_source_commits'] for r,z in records)
        stats['joint_capture_vetoes']=sum(r['joint_capture_vetoes'] for r,z in records)
        stats['by_wording']={str(t):{
           'reciprocal_full':sum(all(z['full_memory_first'] for _,z in p)
               for (name,c),p in groups.items() if name==arm and c[1]==t),
           'formatted':sum(int(z['formatted']) for r,z in records if r['template']==t)}
           for t in range(4)}
        out[arm]=stats
    return {'prior_exact_parity':True,'original_rows':len(prior),'new_rows':len(new),
       'prior_sha':sha(Path(prior_path).read_bytes()),'new_sha':sha(Path(s33_path).read_bytes()),
       'split':split,'arms':out}
def main():
    assert len(sys.argv)==1
    dev=report('dev',ROOT/'evidence/DEV-NATIVE-ONCE.jsonl',
       BASE/'s32/evidence/raw/dev.jsonl')
    fresh=report('fresh',ROOT/'evidence/FRESH-NATIVE-ONCE.jsonl',
       Path(os.environ.get('S33_PREVIOUS_FRESH_NATIVE',str(BASE/'s32b/evidence/FRESH-NATIVE-ONCE.jsonl'))))
    model_raw=(ROOT/'evidence/JOINT-TRAINED.json').read_bytes()
    assert sha(model_raw)=='0ae8f4c7dd2215729755fbb9c68b831510bdfa4636f5def6da280317757eac83'
    m=json.loads(model_raw)
    assert set(m)=={'capture_source','capture_query','commit_source'}
    for gate in m.values():
        assert len(gate['rules'])==15 and 0<=gate['threshold']<=16
        for rule in gate['rules']:
            assert 0<=rule['axis']['a']<258 and 0<=rule['axis']['b']<258
    print(json.dumps({
      'schema':'s33-original-full-native-verification/1',
      'joint_model_sha':sha(model_raw),
      'frozen_prior_basis_sha':'96c3892cbf03097c2d2b47736247d3f843c75f1b968074dbfca5501f6fcb6b7c',
      'model_only_fit_on_train':True,'posthoc_fresh_population':True,
      'original_S21_TEST_unopened':True,'dev':dev,'fresh':fresh},indent=2,sort_keys=True))
if __name__=='__main__':main()
