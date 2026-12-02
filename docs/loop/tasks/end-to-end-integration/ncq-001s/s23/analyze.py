#!/usr/bin/env python3
"""Independent exact aggregate receipt checks for registered S23 integer control."""
from pathlib import Path
from collections import Counter,defaultdict
import json,hashlib
base=Path(__file__).resolve().parent
raw=(base/'evidence/receipts.jsonl').read_bytes()
rows=[json.loads(s) for s in raw.splitlines()]
SEEDS=(11,23,37,41,73)
LOADS=(1,2,4,8,16)
assert len(rows)==len(SEEDS)*len(LOADS)*256==6400
expected={(seed,n,t) for seed in SEEDS for n in LOADS for t in range(256)}
assert {(r['seed'],r['load'],r['trial']) for r in rows}==expected
for r in rows:
 n=r['load']
 assert r['all_order_equal'] is True
 assert len(r['actor_ids'])==len(r['value_ids'])==n
 assert len(set(r['actor_ids']))==len(set(r['value_ids']))==n
 assert all(0<=x<128 for x in r['actor_ids'])
 assert all(0<=x<64 for x in r['value_ids'])
 assert all(0<=r[k]<=n for k in ('correct','blind_correct','swapped_correct'))
 assert r['all_correct']==(r['correct']==n)
 assert len(r['memory_digest'])==64
for n in LOADS:
 g=[r for r in rows if r['load']==n]
 payload={
  'load':n,'trials':len(g),'question_count':len(g)*n,
  'complete_trials':sum(r['all_correct'] for r in g),
  'correct_top1':sum(r['correct'] for r in g),
  'blind_top1':sum(r['blind_correct'] for r in g),
  'swapped_top1':sum(r['swapped_correct'] for r in g),
  'nonpositive_min_margin_trials':sum(r['min_margin']<=0 for r in g),
  'all_source_orders_identical':all(r['all_order_equal'] for r in g),
 }
 if n in (1,2):assert payload['complete_trials']==1280
 print(json.dumps(payload,sort_keys=True))
print(json.dumps({'sha256':hashlib.sha256(raw).hexdigest(),
 'verified_trials':len(rows),'learned_keys':False,'native_v4_model_modified':False},sort_keys=True))
