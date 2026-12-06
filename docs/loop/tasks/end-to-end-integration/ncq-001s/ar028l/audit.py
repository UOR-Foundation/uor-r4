#!/usr/bin/env python3
"""AR028l saved-native original Q64 reciprocal actor-key geometry falsifier.

Only reads immutable original optimized Rust AR028k traces and independently
recomputes exact i64 signed Q/K dot and paired reciprocal contrasts. Source
role is a posthoc grade, never a model feature or optimizer label.
"""
import json,hashlib,math,statistics,sys,csv
from itertools import product
from collections import Counter,defaultdict
from pathlib import Path
MODEL='672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e'
TOK='a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377'
def need(x,msg):
 if not x:raise AssertionError(msg)
def dot(a,b):
 need(len(a)==len(b)==64,'exact native Q/K dimensions')
 return sum(int(x)*int(y) for x,y in zip(a,b))
def diff(a,b):return [int(x)-int(y) for x,y in zip(a,b)]
def normsq(v):return dot(v,v)
def cosine(a,b):
 na=normsq(a);nb=normsq(b)
 return dot(a,b)/math.sqrt(na*nb) if na>0 and nb>0 else None
def rnd(v,s):return (int(v)+(1<<(s-1)))>>s
def hashfile(p):return hashlib.sha256(Path(p).read_bytes()).hexdigest()
def native_read(path,top):
 rows=[json.loads(l) for l in Path(path).read_bytes().splitlines()]
 stages=Counter(x['stage'] for x in rows)
 need(stages=={'seal':1,'identity_parity':1,'AR028K_NATIVE_SOURCE_CASE':96,
       'AR028K_NATIVE_ORDINARY4':16,'AR028K_NATIVE_MODE_SUMMARY':4,
       'AR028K_NATIVE_COMPLETE':1},'full original 119-record native scorer')
 seal=rows[0];end=rows[-1]
 need(seal['original_checkpoint_sha256']==MODEL and
      seal['original_tokenizer_sha256']==TOK and
      seal['cross_plane_variant']==top and
      seal['train_articles']==[0,2,3] and seal['strict_articles']==[1,4,5]
      and seal['no_S21_TEST_access'] and seal['no_artifact_promotion']
      and end['S21_TEST_unopened'] and end['no_training_or_promotion'],
      'original frozen checkpoint and sealed TEST')
 obs={(r['mode'],r['article'],r['reverse'],r['swap'],r['side']):r
   for r in rows if r['stage']=='AR028K_NATIVE_SOURCE_CASE'}
 need(len(obs)==96,'four source modes x 24 original TRAIN cases')
 expected={(m,a,r,s,side) for m in range(4) for a in (0,2,3)
   for r,s,side in product((False,True),repeat=3)}
 need(set(obs)==expected,'12 reciprocal original actor passage roster')
 summaries={r['mode']:r for r in rows if r['stage']=='AR028K_NATIVE_MODE_SUMMARY'}
 need(set(summaries)==set(range(4)),'original four source mode summary')
 for mode in range(4):
  need(summaries[mode]['native_correct_greedy_BPE']==0 and
   summaries[mode]['reciprocal_asked_TOP1']==0,
   'original observed native generation/retrieval failure')
 pairs=[]
 for a,r,s in product((0,2,3),(False,True),(False,True)):
  k=(a,r,s)
  case0=obs[(0,*k,0)]
  case1=obs[(0,*k,1)]
  h0=case0['native_heads'][0]
  h1=case1['native_heads'][0]
  q0=h0['query64'];q1=h1['query64']
  steps0=h0['candidate_entry_steps'];steps1=h1['candidate_entry_steps']
  asked0=case0['asked_source_entry_step'];asked1=case1['asked_source_entry_step']
  need(asked0==case1['other_actor_entry_step'] and
    asked1==case0['other_actor_entry_step'],
    'same passage reciprocal actor labels are exact opposites')
  need(asked0 in steps0 and asked1 in steps0 and
   asked0 in steps1 and asked1 in steps1,'actual two actor K64 sources exist')
  key0a=h0['candidate_key64'][steps0.index(asked0)]
  key0b=h1['candidate_key64'][steps1.index(asked0)]
  key1a=h0['candidate_key64'][steps0.index(asked1)]
  key1b=h1['candidate_key64'][steps1.index(asked1)]
  need(key0a==key0b and key1a==key1b,
    'original paired physical actor K64 same keys for both query sides')
  dk=diff(key1a,key0a)
  dq=diff(q1,q0)
  m0=dot(q0,diff(key0a,key1a))
  m1=dot(q1,dk)
  C=dot(dq,dk)
  need(C==m0+m1,
    'exact signed integer reciprocal Q64 difference dot K64 actor contrast identity')
  d_raw0=rnd(m0,18)
  d_raw1=rnd(m1,18)
  d_score0=h0['candidate_raw_q18_score'][steps0.index(asked0)]-h0['candidate_raw_q18_score'][steps0.index(asked1)]
  d_score1=h1['candidate_raw_q18_score'][steps1.index(asked1)]-h1['candidate_raw_q18_score'][steps1.index(asked0)]
  # Independent roundshift of each native actor score, not of the difference
  # (nonlinear rounding can produce +/-1 discrepancy).
  need(abs(d_score0-d_raw0)<=1 and abs(d_score1-d_raw1)<=1,
    'original actual Q18 native actor score margin within exact rounding interval')
  # All four modes use the same frozen original learned Q and K:
  source_mass={}
  for mode in range(4):
   rec0=obs[(mode,*k,0)]
   rec1=obs[(mode,*k,1)]
   mrec0=rec0['native_heads'][0]
   mrec1=rec1['native_heads'][0]
   need(mrec0['query64']==q0 and mrec1['query64']==q1,
    'original frozen Q64 remains unchanged under source-scoring arms')
   need(mrec0['candidate_key64']==h0['candidate_key64'] and
     mrec1['candidate_key64']==h1['candidate_key64'],
     'original frozen native K64 unchanged under scoring arms')
   source_mass[str(mode)]={
     'actor0_TOP1':rec0['requested_actor_TOP1'],
     'actor1_TOP1':rec1['requested_actor_TOP1'],
     'actor0_positive':rec0['requested_actor_positive_Q15'],
     'actor1_positive':rec1['requested_actor_positive_Q15'],
     'actor0_asked_Q15':mrec0['posthoc_category_mass_Q15']['asked'],
     'actor1_asked_Q15':mrec1['posthoc_category_mass_Q15']['asked'],
   }
  pair={
    'topology':top,'article':a,'reverse':r,'swap':s,
    'actor0_source_entry_step':asked0,'actor1_source_entry_step':asked1,
    'original_native_query0_64':q0,'original_native_query1_64':q1,
    'original_native_actor0_key64':key0a,'original_native_actor1_key64':key1a,
    'Q1_minus_Q0_64':dq,'K1_minus_K0_64':dk,
    'Q0_asked_vs_other_dot_i64':m0,'Q1_asked_vs_other_dot_i64':m1,
    'Q1_minus_Q0_dot_K1_minus_K0_i64':C,
    'reciprocal_contrast_reversed_query_mapping_i64':-C,
    'Q64_delta_norm_sq_i64':normsq(dq),
    'K64_actor_delta_norm_sq_i64':normsq(dk),
    'reciprocal_contrast_cosine':cosine(dq,dk),
    'original_Q18_actor0_asked_minus_other':d_score0,
    'original_Q18_actor1_asked_minus_other':d_score1,
    'original_actor0_query_key_norm_sq':normsq(q0),
    'original_actor1_query_key_norm_sq':normsq(q1),
    'original_actor0_key_norm_sq':normsq(key0a),
    'original_actor1_key_norm_sq':normsq(key1a),
    'native_mode_actor_Q15_source_election':source_mass}
  pairs.append(pair)
 need(len(pairs)==12,'twelve complete original reciprocal passage contrasts')
 return {'topology':top,'native_source_sha256':hashfile(path),
   'original_ACTUAL_saved_native_BPE_correct_per_mode':{
      str(m):summaries[m]['native_correct_greedy_BPE'] for m in range(4)},
   'pairs':pairs}
def summarize(result):
 data=result['pairs']
 z=[x['Q1_minus_Q0_dot_K1_minus_K0_i64'] for x in data]
 cos=[x['reciprocal_contrast_cosine'] for x in data]
 need(all(v is not None for v in cos),'nonzero original paired query/key contrasts')
 contrasts=[]
 for i,v in enumerate(data):
  for step in (1,3,6):
   wrong=data[(i+step)%12]['K1_minus_K0_64']
   contrasts.append({'source_passage':i,'shift':step,
      'control_query_dot_shifted_key_i64':dot(v['Q1_minus_Q0_64'],wrong),
      'control_cosine':cosine(v['Q1_minus_Q0_64'],wrong)})
 result['summary']={
  'actual_original_TRAIN_reciprocal_pairs':12,
  'Q64_question_differences_nonzero':sum(x['Q64_delta_norm_sq_i64']>0 for x in data),
  'actor_key_differences_nonzero':sum(x['K64_actor_delta_norm_sq_i64']>0 for x in data),
  'reciprocal_contrast_positive':sum(x>0 for x in z),
  'reciprocal_contrast_zero':sum(x==0 for x in z),
  'reciprocal_contrast_negative':sum(x<0 for x in z),
  'both_reciprocal_actor_vs_other_raw_dot_favorable':sum(
   x['Q0_asked_vs_other_dot_i64']>0 and
   x['Q1_asked_vs_other_dot_i64']>0 for x in data),
  'reciprocal_contrast_i64_min':min(z),
  'reciprocal_contrast_i64_max':max(z),
  'reciprocal_contrast_cosine_median':statistics.median(cos),
  'reciprocal_contrast_cosine_min':min(cos),
  'reciprocal_contrast_cosine_max':max(cos),
  'signed_cyclic_shift_cosine_median':{
   str(step):statistics.median(x['control_cosine']
       for x in contrasts if x['shift']==step) for step in (1,3,6)
  },
  'source_role_labels_only_posthoc':True,
  'original_model_not_updated':True}
 result['cyclic_shift_control_cases']=contrasts
if __name__=='__main__':
 need(len(sys.argv)==3,'usage audit.py actual_original_ring1.jsonl actual_original_ring7.jsonl')
 runs={t:native_read(p,t) for p,t in zip(sys.argv[1:],('ring1','ring7'))}
 for r in runs.values():summarize(r)
 print(json.dumps({'schema':'ar028l/reciprocal-original-Q64-vs-actor-K64/1',
   'status':'PASS','runs':runs},indent=2,sort_keys=True))
