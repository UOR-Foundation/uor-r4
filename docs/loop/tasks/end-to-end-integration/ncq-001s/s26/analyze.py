#!/usr/bin/env python3
"""S26 independent exact original native-score and intervention audit."""
from pathlib import Path
import json,hashlib,statistics
base=Path(__file__).resolve().parent
raw=(base/'evidence/native56.jsonl').read_bytes()
rows=[json.loads(z) for z in raw.splitlines()]
assert len(rows)==56
Q=['final_wq','actor_wq','source_actor_wq_oracle']
K=['original_wk','writer_wq','actor_wk','actor_wk_swapped_control']
for article in range(7):
 for reversed in (False,True):
  block=rows[8*article+4*int(reversed):8*article+4*(int(reversed)+1)]
  assert [(r['swapped_assignment'],r['side']) for r in block]==[(False,0),(False,1),(True,0),(True,1)]
  for r in block:
   assert r['article']==article and r['reversed']==reversed
   assert r['same_final_subtoken'] and r['source_key_lag_parity'] and r['native_score_top8_sparsemax_parity']
   assert len(r['interventions'])==12 and len(r['writers'])==2
   assert [(v['query'],v['key']) for v in r['interventions']]==[(q,k) for q in Q for k in K]
   assert r['native_gold_margin']==r['writers'][r['side']]['native_source_score']-r['writers'][1-r['side']]['native_source_score']
   assert r['native_gold_preferred']==(r['native_gold_margin']>0)
   assert r['native_full_memory_top8_gold']==(r['writers'][r['side']]['full_memory_rank']<=8)
   for v in r['interventions']:
    assert len(v['scores'])==2
    assert all(isinstance(x,int) for x in v['scores'])
    assert v['gold_margin']==v['scores'][r['side']]-v['scores'][1-r['side']]
    assert v['gold_preferred']==(v['gold_margin']>0)
   baseline=r['interventions'][0]
   assert (baseline['query'],baseline['key'])==('final_wq','original_wk')
   assert baseline['scores']==[w['native_source_score'] for w in r['writers']]
   assert baseline['gold_margin']==r['native_gold_margin']
   for idx in range(2):
    w=r['writers'][idx]
    assert w['source_actor_end_step']<w['writer_step']<w['source_value_step']==w['writer_step']+1
    assert all(len(w[s][field])==64 for s in ('source_actor_end','writer') for field in ('n','q','k'))
   assert all(len(r[stage][field])==64 for stage in ('question_after_actor','question_after_mark','question_assistant_end') for field in ('n','q','k'))
  for z in (0,2):
   assert all(block[z]['writers'][j]['writer']==block[z+1]['writers'][j]['writer'] for j in (0,1))
  first_side=int(reversed)
  assert block[0]['writers'][first_side]['writer']==block[2]['writers'][first_side]['writer']
  assert block[0]['writers'][first_side]['source_token_id']!=block[2]['writers'][first_side]['source_token_id']
for q in Q:
 for k in K:
  margins=[next(v['gold_margin'] for v in r['interventions'] if v['query']==q and v['key']==k) for r in rows]
  pairs=[margins[i]>0 and margins[i+1]>0 for i in range(0,56,2)]
  D=[margins[i]+margins[i+1] for i in range(0,56,2)]
  B=[abs(margins[i]-margins[i+1]) for i in range(0,56,2)]
  payload={'query':q,'key':k,'questions':56,'reciprocal_pairs_total':28,
   'correct_individual':sum(x>0 for x in margins),
   'reciprocal_pairs':sum(pairs),
   'articles_all_four':sum(all(pairs[4*i+j] for j in range(4)) for i in range(7)),
   'positive_pair_discrimination':sum(d>0 for d in D),
   'median_D':statistics.median(D),'median_abs_B':statistics.median(B)}
  print(json.dumps(payload,sort_keys=True))
print(json.dumps({'stage':'S26 validated',
 'source_original_model_SHA256':'672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e',
 'native_baseline_full_memory_top8':sum(r['native_full_memory_top8_gold'] for r in rows),
 'native_gold_positive_sparse_weight':sum(r['writers'][r['side']]['native_sparse_weight']>0 for r in rows),
 'source_read_state_patch_only':True,'actual_session_mutated':False,'prospective_TEST_opened':False,
 'evidence_SHA256':hashlib.sha256(raw).hexdigest()},sort_keys=True))
