#!/usr/bin/env python3
"""AR028g saved-only exact original native gradient pair grouping pilot.

Exact original 11,264D WQ/WK per-question native NTP gradients, all 12 true
passage pairs, correct/wrong BPE controls. NO source-address labels enter an
optimizer. This saved analysis establishes what uniform pair grouping can
and cannot change before any expensive sequential optimizer sweep.
"""
from collections import Counter
from pathlib import Path
from itertools import product
import hashlib,json,math,sys,statistics
MODEL='672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e'
TOK='a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377'
ARMS=('shift8_lr8192_correct_BPE','shift8_lr8192_wrong_BPE')
def need(x,msg):
 if not x:raise AssertionError(msg)
def dot(x,y):
 need(len(x)==len(y),'exact native vector dimension')
 return sum(a*b for a,b in zip(x,y))
def cos(x,y):
 a,b=dot(x,x),dot(y,y)
 return dot(x,y)/math.sqrt(a*b) if a>0 and b>0 else None
def L1(x):return sum(abs(a) for a in x)
def sumrows(rows):
 assert rows
 result=[0]*len(rows[0])
 for x in rows:
  assert len(x)==len(result)
  for i,v in enumerate(x):result[i]+=v
 return result
def run(path,top):
 data=Path(path).read_bytes()
 rows=[json.loads(l) for l in data.splitlines()]
 counts=Counter(x['stage'] for x in rows)
 need(counts['seal']==1 and counts['identity_parity']==1 and
   counts['AR028F_PER_CASE_REAL_NATIVE_PARAM_GRAD']==48 and
   counts['AR028F_REAL_NATIVE_PARAM_UPDATE_VECTORS']==2 and
   counts['AR028F_COMPLETE']==1 and counts['AR028F_RESEARCH_ONLY_FROZEN']==1
   and len(rows)==202,'full original AR028f native 202 row corpus')
 seal=rows[0]
 need(seal['original_checkpoint_sha256']==MODEL
   and seal['original_tokenizer_sha256']==TOK
   and seal['cross_plane_variant']==top
   and seal['train_articles']==[0,2,3] and seal['strict_articles']==[1,4,5]
   and seal['no_S21_TEST_access'] and seal['no_artifact_promotion'],
   'immutable frozen original model and strict test constraints')
 bycase={}
 batches={}
 for x in rows:
  if x['stage']=='AR028F_PER_CASE_REAL_NATIVE_PARAM_GRAD':
   key=(x['arm'],x['article'],x['reverse'],x['swap'],x['side'])
   need(key not in bycase and key[0] in ARMS and key[1] in (0,2,3)
    and x['native_real_BPE_only'] and x['physical_writer_label_NOT_used_in_gradient'],
    'full original no-source-oracle actor BPE gradient case')
   need(len(x['WQ_param_gradient_i64'])==len(x['WK_param_gradient_i64'])==11264,
     'original full native WQ/WK gradient dimensions')
   bycase[key]=x
  elif x['stage']=='AR028F_REAL_NATIVE_PARAM_UPDATE_VECTORS':
   batches[x['arm']]=x
 need(len(bycase)==48 and set(batches)==set(ARMS),
   'original 24 correct and 24 wrong BPE cases exactly')
 out={}
 for arm in ARMS:
  p=[]
  for art,rev,sw in product((0,2,3),(False,True),(False,True)):
   a=bycase[(arm,art,rev,sw,0)]
   b=bycase[(arm,art,rev,sw,1)]
   p.append((a,b))
  need(len(p)==12,'all native 12 unchanged factual actor passages')
  summary={}
  for key in ('WQ','WK'):
   field=f'{key}_param_gradient_i64'
   passage=[sumrows([a[field],b[field]]) for a,b in p]
   full=sumrows([x[field] for q in p for x in q])
   via_pairs=sumrows(passage)
   expected=batches[arm][f'{key}_batch_grad_i64']
   need(full==via_pairs==expected,
    'exact native original 12 actor-pair batch sum equals 24-case total without weighting')
   mean=[v//24 for v in full]
   # The exact coordinate centered per-example deviations sum to zero
   # when using rational mean gbar=sum(g)/24. Preserve integer numerator.
   centered_sum=sumrows([[24*g-v for g,v in zip(x[field],full)]
    for pair in p for x in pair])
   need(all(v==0 for v in centered_sum),
    'centered full original TRAIN gradient is identically ZERO with exact rational mean')
   # Pair distinction is purely NTP gradient; actor-side order is given by
   # text role and passage structure, NEVER by correct source address.
   diff=[ [a-b for a,b in zip(x[field],y[field])] for x,y in p]
   pair_cos=[cos(x[field],y[field]) for x,y in p]
   summary[key]={
    'native_param_dimension':11264,
    'verified_original_batch_parity':True,
    'uniform_pair_grouping_sum_equals_original_24_case_batch':True,
    'full_rational_mean_centered_batch_is_exact_zero':True,
    'full_batch_gradient_L1':L1(full),
    'original_12_pair_gradient_L1':sum(L1(z) for z in passage),
    'pair_0_vs_1_query_gradient_cosine_median':statistics.median(pair_cos),
    'pair_0_vs_1_difference_L1_median':statistics.median(L1(d) for d in diff),
    'pair_sum_gradient_cosine_to_full_batch_median':
       statistics.median(cos(z,full) for z in passage),
    'pair_gradient_L1_min':min(L1(z) for z in passage),
    'pair_gradient_L1_max':max(L1(z) for z in passage)
   }
  out[arm]=summary
 across={}
 for key in ('WQ','WK'):
  a=batches[ARMS[0]][f'{key}_batch_grad_i64']
  b=batches[ARMS[1]][f'{key}_batch_grad_i64']
  across[key]={
   'correct_wrong_native_batch_gradient_cosine':cos(a,b),
   'correct_wrong_native_batch_difference_L1':L1([v-u for v,u in zip(a,b)]),
   'common_mode_gradient_L1_upper_bound':(L1(a)+L1(b))//2,
   'source_label_free_aggregation_cannot_recover_role_from_mean_only':True
  }
 return {'topology':top,'frozen_original_source_sha256':hashlib.sha256(data).hexdigest(),
  'actual_original_BPTT_cases':48,'physical_training_teacher':False,
  'uniform_pair_gradient':out,'target_difference':across,
  'interpretation':'uniform pair summation is EXACT original full batch; globally centering all 24 input gradients gives ZERO total; any real new effect needs nontrivial optimizer timing or source-independent query grouping, not algebraic re-labeling'}
if __name__=='__main__':
 need(len(sys.argv)==3,'usage audit.py original-ring1 original-ring7')
 result={t:run(p,t) for p,t in zip(sys.argv[1:],('ring1','ring7'))}
 print(json.dumps({'schema':'ar028g/original-native-pair-gradients-preflight/1',
   'status':'PASS',
   'runs':result},indent=2,sort_keys=True))
