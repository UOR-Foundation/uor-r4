#!/usr/bin/env python3
"""Posthoc read-only causal source/query retention and paired gain/loss analysis."""
from pathlib import Path
from collections import defaultdict
import hashlib,json
ROOT=Path(__file__).resolve().parent
rows=[json.loads(s) for s in (ROOT/'evidence/raw/holdout.jsonl').read_text().splitlines()]
def trial_id(r):return tuple(r[k] for k in ('pair','template','order','assignment','ask'))
by={arm:{trial_id(r):r for r in rows if r['arm']==arm} for arm in ('learned','unprotected','episode_protect','oracle_capture','oracle_all')}
assert all(len(group)==256 for group in by.values())
def state(r):
    entries={e[0]:e for e in r['memory']}
    writer=[entries[r['values'][i]][6]==r['ends'][i] for i in range(2)]
    query=r['events'][-1][4]==r['ends'][2]
    target=entries[r['values'][r['target']]]
    full=all(e[0]==target[0] or e[3]<target[3] for e in r['memory'])
    return {'writer_first':writer[0],'writer_second':writer[1],
            'both_writer':all(writer),'query':query,'all_actors':all(writer) and query,
            'target_origin':writer[r['target']],'full_memory_first':full,
            'formatted':r['formatted'],'target_sparse':target[4]>0}
out={'schema':'ncq001s32-retention-diagnosis/1','retrospective':True,
     'read_only_after_seal':True,'original_S21_TEST_unopened':True,
     'raw_holdout_sha':hashlib.sha256((ROOT/'evidence/raw/holdout.jsonl').read_bytes()).hexdigest()}
for arm,group in by.items():
    ss=[state(r) for r in group.values()]
    out[arm]={k:sum(int(s[k]) for s in ss) for k in ss[0]}
    out[arm]['prompts']=len(ss)
if True:
    gains={}
    for metric in ('both_writer','query','all_actors','target_origin','full_memory_first','formatted','target_sparse'):
        before={k:state(v)[metric] for k,v in by['learned'].items()}
        after={k:state(v)[metric] for k,v in by['episode_protect'].items()}
        gains[metric]={'improved':sum(after[k] and not before[k] for k in before),
                       'regressed':sum(before[k] and not after[k] for k in before),
                       'unchanged_true':sum(before[k] and after[k] for k in before),
                       'unchanged_false':sum(not before[k] and not after[k] for k in before)}
    out['episode_vs_learned_paired']=gains
    out['episode_by_template']={}
    for t in range(4):
        subset=[r for r in by['episode_protect'].values() if r['template']==t]
        states=[state(r) for r in subset]
        out['episode_by_template'][str(t)]={
            'prompts':len(subset),
            'both_writer':sum(z['both_writer'] for z in states),
            'query':sum(z['query'] for z in states),
            'formatted':sum(z['formatted'] for z in states),
            'vetoed':sum(r['episode_vetoed'] for r in subset),
            'releases':sum(r['episode_releases'] for r in subset)}
    episode=list(by['episode_protect'].values())
    out['episode_counters']={
        'attempted_overwrite_vetoes':sum(r['episode_vetoed'] for r in episode),
        'emission_releases':sum(r['episode_releases'] for r in episode),
        'actual_accepted_captures':sum(sum(1 for e in r['events'] if e[3]>=0) for r in episode)}
print(json.dumps(out,indent=2,sort_keys=True))
