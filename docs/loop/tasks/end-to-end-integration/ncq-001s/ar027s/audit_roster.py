#!/usr/bin/env python3
"""Independent saved-native AR027s feasibility and factorial roster audit.
No native model inference or BPTT replay. Original TRAIN lexical pools only.
"""
import collections,hashlib,itertools,json,sys
from pathlib import Path
MODEL='672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e'
TOK='a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377'
def need(v,m):
 if not v:raise AssertionError(m)
def audit(path):
 raw=Path(path).read_bytes()
 rows=[json.loads(x) for x in raw.splitlines()]
 stage=collections.Counter(r['stage'] for r in rows)
 need(stage=={'seal':1,'identity_parity':1,
   'AR027S_TRAIN_PERMUTATION_VALIDATE':288,'AR027S_VALIDATE_COMPLETE':1},
   'native original roster stage census')
 seal=rows[0];end=rows[-1]
 need(seal['original_checkpoint_sha256']==MODEL and
      seal['original_tokenizer_sha256']==TOK and seal['cross_plane_variant']=='ring1',
      'original frozen source identities')
 need(seal['train_articles']==[0,2,3] and seal['strict_articles']==[1,4,5]
      and seal['no_S21_TEST_access'] and seal['no_artifact_promotion'],
      'original disjoint TRAIN/strict sets')
 need(end['checkpoint_unchanged'] and end['S21_TEST_unopened'] and
      end['no_model_promotion'] and end['source_labels_posthoc_only']
      and end['research_transport_unversioned_not_serialized'],
      'final original model/no-oracle seal')
 need(end['roster_sha256']=='c9e1909b1865877c0c3c535334fefa2e6f0343861e8ef5d71247fb77725155cc',
      'deterministic ordered roster signature')
 entries=[x for x in rows if x['stage']=='AR027S_TRAIN_PERMUTATION_VALIDATE']
 dims=('actor_pair_article','value_pair_article','actor_flip','value_flip',
       'reverse','swap','side')
 expected={(a,v,af,vf,r,sw,s) for a,v in itertools.product((0,2,3),repeat=2)
  for af,vf,r,sw,s in itertools.product((False,True),repeat=5)}
 got={}
 for x in entries:
  key=tuple(x[d] for d in dims)
  need(key not in got,'duplicate factorial cell')
  need(x['source_labels_posthoc_only'],'research source oracle veto')
  need(x['source_value_steps'][0]!=x['source_value_steps'][1]
    and x['source_writer_steps']==[s-1 for s in x['source_value_steps']],
    'physical actor-value steps and one-step writer lag')
  need(all(s>=4 and s<x['original_prefix_token_count'] for s in x['source_value_steps']),
    'source value physically causal and within original prompt')
  need(x['actual_target_original_BPE']!=x['wrong_target_original_BPE'],
    'two distinct original native one-token BPE targets')
  need(len(x['native_actor_QK_source_scores'])==2,
    'both original native physical actor key scores')
  need(len(x['prompt_sha256'])==len(x['prefix_sha256'])==64,
    'frozen original prompt and token digests')
  got[key]=x
 need(set(got)==expected,'complete exact 3x3x2x2x2x2x2 roster')
 for a,v,af,vf,r,sw in itertools.product((0,2,3),(0,2,3),
  (False,True),(False,True),(False,True),(False,True)):
  x=got[(a,v,af,vf,r,sw,0)]
  y=got[(a,v,af,vf,r,sw,1)]
  need(x['source_value_steps']==y['source_value_steps'] and
       x['source_writer_steps']==y['source_writer_steps'],
       'same source positions in both original actor questions')
  need(x['actual_target_original_BPE']==y['wrong_target_original_BPE'] and
       y['actual_target_original_BPE']==x['wrong_target_original_BPE'],
       'actor pair targets must be reciprocal')
 grouped=collections.Counter()
 for x in entries:
  grouped[(x['actor_pair_article'],x['value_pair_article'])]+=1
 return {'raw_sha256':hashlib.sha256(raw).hexdigest(),'roster_sha256':end['roster_sha256'],
  'records':len(rows),'inputs':len(entries),'distinct_value_targets':end['distinct_BPE_targets'],
  'actor_value_pair_grid':{str(k):v for k,v in sorted(grouped.items())},
  'input_token_length_min':min(x['original_prefix_token_count'] for x in entries),
  'input_token_length_max':max(x['original_prefix_token_count'] for x in entries),
  'source_writer_lag_verified':True,'complete_full_factorial':True}
if __name__=='__main__':
 need(len(sys.argv)==2,'usage audit_roster.py native-original.jsonl')
 print(json.dumps({'schema':'ar027s/native-lexical-permutation-feasibility/1',
   'status':'PASS','scope':'saved original native 288 input rows; independent source/pair/factor census only',
   'result':audit(sys.argv[1])},sort_keys=True,indent=2))
