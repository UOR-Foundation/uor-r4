#!/usr/bin/env python3
"""Frozen posthoc S33 role/episode failure audit; no optimizer or modification."""
from pathlib import Path
from collections import Counter
import json,hashlib
base=Path(__file__).resolve().parent
out={}
for split,filename in [('dev','DEV-NATIVE-ONCE.jsonl'),('fresh','FRESH-NATIVE-ONCE.jsonl')]:
 raw=(base/'evidence'/filename).read_bytes()
 rr=[json.loads(x) for x in raw.splitlines() if x]
 episode=[r for r in rr if r['arm']=='joint_episode']
 assert len(episode)==(128 if split=='dev' else 256)
 tally=Counter()
 byword={}
 for r in episode:
  target=next(e for e in r['memory'] if e[0]==r['values'][r['target']])
  origins=[next(e for e in r['memory'] if e[0]==r['values'][j])[6]==r['ends'][j] for j in (0,1)]
  query=r['events'][-1][4]==r['ends'][2]
  tally['correct_writer1']+=origins[0]
  tally['correct_writer2']+=origins[1]
  tally['correct_both_writers']+=all(origins)
  tally['correct_query']+=query
  tally['correct_all_three']+=all(origins) and query
  tally['source_captures']+=r['joint_source_captures']
  tally['query_captures']+=r['joint_query_captures']
  tally['source_commits']+=r['joint_source_commits']
  tally['capture_vetoes']+=r['joint_capture_vetoes']
  tally['formatted']+=r['formatted']
  w=byword.setdefault(str(r['template']),Counter())
  w['questions']+=1;w['source_captures']+=r['joint_source_captures'];w['query_captures']+=r['joint_query_captures'];w['commits']+=r['joint_source_commits'];w['formatted']+=r['formatted']
 out[split]={'sha256':hashlib.sha256(raw).hexdigest(),'questions':len(episode),'counts':dict(tally),
             'wording':{k:dict(v) for k,v in sorted(byword.items())}}
out['posthoc_no_retraining']=True
out['original_S21_TEST_unopened']=True
print(json.dumps(out,indent=2,sort_keys=True))
