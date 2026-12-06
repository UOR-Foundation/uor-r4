#!/usr/bin/env python3
import hashlib,json,sys,collections
from pathlib import Path
fields=('score_groups_processed','score_groups_singleton','score_groups_nonzero_dp','score_groups_uniform_dp','score_groups_nonzero_dp_zero_dz','score_groups_nonzero_read_dp','score_groups_nonzero_copy_dp','score_groups_nonuniform_value_vectors','score_groups_nonuniform_value_dot_before_shift','score_groups_nonuniform_read_dp_after_shift','score_groups_nonuniform_copy_dp','score_groups_nonuniform_combined_dp','score_groups_all_read_dp_rounded_zero','score_groups_copy_cursor_suppressed','combined_dp_nonzero','dz_nonzero')
runs=[]
for topology,path in zip(('ring1','ring7'),sys.argv[1:]):
 raw=Path(path).read_bytes()
 rows=[json.loads(x) for x in raw.splitlines()]
 count=collections.Counter(x['stage'] for x in rows)
 assert count=={'AR027F_ORIGINAL_NATIVE_CREDIT_TRACE':96,'seal':1,'identity_parity':1,'angular_finite_difference_probe':1,'AR027F_TRACE_COMPLETE':1},count
 seal=next(x for x in rows if x['stage']=='seal')
 assert seal['cross_plane_variant']==topology
 assert seal['original_checkpoint_sha256']=='672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e'
 assert seal['original_tokenizer_sha256']=='a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377'
 assert seal['train_articles']==[0,2,3] and seal['strict_articles']==[1,4,5]
 assert rows[-1]['frozen_model_unchanged'] and rows[-1]['no_model_promotion']
 cases=[r for r in rows if r['stage']=='AR027F_ORIGINAL_NATIVE_CREDIT_TRACE' and r['arm']=='conditioned_upstream_original_BPE_train']
 assert len(cases)==24
 total={k:sum(step[k] for r in cases for step in r['trace_rows']) for k in fields}
 assert total['score_groups_processed']==780
 assert total['score_groups_nonuniform_value_vectors']==756
 assert total['score_groups_nonzero_dp']==24
 assert total['score_groups_nonuniform_combined_dp']==780-total['score_groups_uniform_dp']
 assert total['score_groups_nonuniform_read_dp_after_shift']==total['score_groups_nonuniform_value_dot_before_shift']
 assert total['score_groups_all_read_dp_rounded_zero']==0
 runs.append({'topology':topology,'sha256':hashlib.sha256(raw).hexdigest(),'record_count':len(rows),'train_case_count':len(cases),'totals':total})
assert runs[0]['totals']['score_groups_nonuniform_value_dot_before_shift']==5
assert runs[1]['totals']['score_groups_nonuniform_value_dot_before_shift']==0
print(json.dumps({'schema':'ar027g/native-selected-value-projection/1','status':'PASS','scope':'saved-only aggregation of actual native trace; not BPTT reproduction','runs':runs},indent=2,sort_keys=True))
