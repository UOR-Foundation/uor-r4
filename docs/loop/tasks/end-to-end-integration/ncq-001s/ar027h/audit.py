#!/usr/bin/env python3
"""Independently count AR027h saved original native selected-pair support traces."""
import hashlib,json,collections,sys
from pathlib import Path
fields=('h_active_groups','h_active_support_singleton','h_active_pairs','h_active_distinct_pairs','h_active_overlap_pairs','h_active_nonzero_dot_pairs','h_active_cancelled_pairs','h_active_copy_difference_pairs','score_groups_nonuniform_value_vectors','score_groups_nonuniform_value_dot_before_shift','score_groups_nonzero_dp','dz_nonzero')
runs=[]
for topology,path in zip(('ring1','ring7'),sys.argv[1:]):
 raw=Path(path).read_bytes()
 rows=[json.loads(x) for x in raw.splitlines()]
 c=collections.Counter(x['stage'] for x in rows)
 assert c=={'AR027F_ORIGINAL_NATIVE_CREDIT_TRACE':96,'seal':1,'identity_parity':1,'angular_finite_difference_probe':1,'AR027F_TRACE_COMPLETE':1},c
 s=next(x for x in rows if x['stage']=='seal')
 assert s['cross_plane_variant']==topology
 assert s['train_articles']==[0,2,3] and s['strict_articles']==[1,4,5]
 assert s['original_checkpoint_sha256']=='672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e'
 assert s['original_tokenizer_sha256']=='a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377'
 assert rows[-1]['no_model_promotion'] and rows[-1]['frozen_model_unchanged']
 cases=[x for x in rows if x['stage']=='AR027F_ORIGINAL_NATIVE_CREDIT_TRACE' and x['arm']=='conditioned_upstream_original_BPE_train']
 assert len(cases)==24
 assert len({(x['article'],x['reverse'],x['swap'],x['side']) for x in cases})==24
 total={key:sum(t[key] for x in cases for t in x['trace_rows']) for key in fields}
 assert total['h_active_pairs']>=total['h_active_distinct_pairs']>=total['h_active_overlap_pairs']>=total['h_active_nonzero_dot_pairs']
 assert total['h_active_pairs']>=total['h_active_copy_difference_pairs']
 assert total['h_active_groups']==24
 runs.append({'topology':topology,'sha256':hashlib.sha256(raw).hexdigest(),'records':len(rows),'training_cases':len(cases),'totals':total})
assert runs[0]['totals']['h_active_pairs']==5 and runs[0]['totals']['h_active_nonzero_dot_pairs']==5
assert runs[1]['totals']['h_active_support_singleton']==24 and runs[1]['totals']['h_active_pairs']==0
assert runs[1]['totals']['dz_nonzero']==0
print(json.dumps({'schema':'ar027h/original-native-credit-active-competition/1','status':'PASS','scope':'independent saved-only native per-step trace recount; not model forward/backward replay','runs':runs},indent=2,sort_keys=True))
