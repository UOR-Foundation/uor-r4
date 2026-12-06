#!/usr/bin/env python3
"""AR028m exact saved-original-next-BPE-Q64 query-gradient vs reciprocal geometry.

Actual original native SHIFT8 Q26 surrogate gradients; original frozen Q64/K64
from AR028k. No new runtime, actor-source supervision or model training.
"""
from pathlib import Path
from itertools import product
from collections import Counter
import math,statistics,json,sys,hashlib
MODEL='672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e'
TOK='a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377'
def need(x,m):
 if not x:raise AssertionError(m)
def hashf(p):return hashlib.sha256(Path(p).read_bytes()).hexdigest()
def vecdiff(a,b):
 need(len(a)==len(b)==64,'vector dimensions')
 return [int(x)-int(y) for x,y in zip(a,b)]
def neg(a):return [-int(x) for x in a]
def dot(a,b):
 need(len(a)==len(b)==64,'dot dimensions')
 return sum(int(x)*int(y) for x,y in zip(a,b))
def cos(a,b):
 n=dot(a,a)*dot(b,b)
 return dot(a,b)/math.sqrt(n) if n>0 else None
def read_native(d_path,k_path,top):
 d=[json.loads(l) for l in Path(d_path).read_bytes().splitlines()]
 k=[json.loads(l) for l in Path(k_path).read_bytes().splitlines()]
 need(Counter(x['stage'] for x in d)=={
  'seal':1,'identity_parity':1,'AR028D_SHIFT8_NATIVE_QUERY_CREDIT':48,
  'AR028D_SHIFT8_NATIVE_QUERY_CREDIT_COMPLETE':1,
  'AR028D_SHIFT8_RESEARCH_SHIFT_RESET':1},
  'AR028d original 52-case true/wrong native BPTT census')
 need(Counter(x['stage'] for x in k)=={
  'seal':1,'identity_parity':1,'AR028K_NATIVE_SOURCE_CASE':96,
  'AR028K_NATIVE_ORDINARY4':16,'AR028K_NATIVE_MODE_SUMMARY':4,
  'AR028K_NATIVE_COMPLETE':1},'AR028k original 119 saved native source census')
 for a in (d[0],k[0]):
  need(a['original_checkpoint_sha256']==MODEL
   and a['original_tokenizer_sha256']==TOK
   and a['cross_plane_variant']==top and
   a['train_articles']==[0,2,3] and a['strict_articles']==[1,4,5]
   and a['no_S21_TEST_access'] and a['no_artifact_promotion'],
   'pinned original real model/tok and TRAIN/S21')
 native={}
 for x in d:
  if x['stage']!='AR028D_SHIFT8_NATIVE_QUERY_CREDIT':continue
  key=(x['article'],x['reverse'],x['swap'],x['side'],x['wrong_target_control'])
  need(key not in native and x['score_shift']==8 and
   x['native_original_score_gradient_shift']==26 and
   x['native_original_next_BPE_BPTT'] and
   x['original_native_inference_unchanged'] and x['posthoc_writer_identity_only']
   and len(x['native_original_dq_raw64'])==len(x['native_original_dq_clamped64'])==64
   and len(x['original_query64'])==len(x['actor0_key64'])==len(x['actor1_key64'])==64,
   'actual original native Q26 full gradient and actor keys')
  need(x['native_original_dq_raw64']==x['native_original_dq_clamped64'],
       'native actual source adjoint has no activation clamp distinction')
  native[key]=x
 need(len(native)==48,'exact original 24 true and 24 wrong native query score vectors')
 source={(x['article'],x['reverse'],x['swap'],x['side']):x
   for x in k if x['stage']=='AR028K_NATIVE_SOURCE_CASE' and x['mode']==0}
 need(len(source)==24,'actual original native 24 frozen Q64 questions')
 records=[]
 for article,reverse,swap in product((0,2,3),(False,True),(False,True)):
  key=(article,reverse,swap)
  case=[source[(*key,side)] for side in (0,1)]
  truth=[native[(*key,side,False)] for side in (0,1)]
  wrong=[native[(*key,side,True)] for side in (0,1)]
  Q=[]
  for side in (0,1):
   x=case[side];t=truth[side];w=wrong[side]
   need(t['prefix_sha256']==w['prefix_sha256']==x['prefix_sha256'] and
     t['original_true_BPE']==w['original_true_BPE']==x['true_BPE'] and
     t['original_wrong_BPE']==w['original_wrong_BPE']==x['wrong_BPE'] and
     t['supervision_BPE']==t['original_true_BPE'] and
     w['supervision_BPE']==w['original_wrong_BPE'] and
     t['original_query64']==w['original_query64']==x['native_heads'][0]['query64'] and
     t['actor0_key64']==w['actor0_key64'] and
     t['actor1_key64']==w['actor1_key64'],
     'original native same-prefix Q64, target BPE and true/wrong frozen parity')
   h=x['native_heads'][0]
   steps=h['candidate_entry_steps']
   S0=t['physical_actor0_writer_step']+1
   S1=t['physical_actor1_writer_step']+1
   need(S0 in steps and S1 in steps and
      h['candidate_key64'][steps.index(S0)]==t['actor0_key64'] and
      h['candidate_key64'][steps.index(S1)]==t['actor1_key64'] and
      x['asked_source_entry_step']==(S0 if side==0 else S1),
      'physical actor key/source address exact original posthoc data')
   Q.append(t['original_query64'])
  need(truth[0]['actor0_key64']==truth[1]['actor0_key64'] and
    truth[0]['actor1_key64']==truth[1]['actor1_key64'],
    'same physical two original keys across reciprocal questions')
  dq=vecdiff(Q[1],Q[0])
  dk=vecdiff(truth[0]['actor1_key64'],truth[0]['actor0_key64'])
  sign_dk=[neg(dk),dk]
  gT=[x['native_original_dq_raw64'] for x in truth]
  gW=[x['native_original_dq_raw64'] for x in wrong]
  gd=[vecdiff(gT[i],gW[i]) for i in (0,1)]
  # Native gradients are original BPE loss derivatives dL/dQ64.
  # Downhill source contrast is -dot(grad, requested-other K).
  actor_downhill_t=[dot(neg(gT[i]),sign_dk[i]) for i in (0,1)]
  actor_downhill_w=[dot(neg(gW[i]),sign_dk[i]) for i in (0,1)]
  actor_downhill_diff=[dot(neg(gd[i]),sign_dk[i]) for i in (0,1)]
  G=vecdiff(gT[1],gT[0])
  H=vecdiff(gW[1],gW[0])
  T=vecdiff(gd[1],gd[0])
  m0=dot(Q[0],neg(dk))
  m1=dot(Q[1],dk)
  C=dot(dq,dk)
  need(C==m0+m1,'reciprocal original physical K64 score dot identity')
  rec={
    'topology':top,'article':article,'reverse':reverse,'swap':swap,
    'prefix_SHA256_actor0':truth[0]['prefix_sha256'],
    'prefix_SHA256_actor1':truth[1]['prefix_sha256'],
    'Q0_original_64':Q[0],'Q1_original_64':Q[1],
    'Q1_minus_Q0_64':dq,
    'K1_minus_K0_64':dk,
    'original_m0_actor0_score_dot_i64':m0,
    'original_m1_actor1_score_dot_i64':m1,
    'original_query_reciprocal_C_i64':C,
    'original_query_reciprocal_cosine':cos(dq,dk),
    'true_actor_downhill_grad_source_contrast_i64':actor_downhill_t,
    'wrong_actor_downhill_grad_source_contrast_i64':actor_downhill_w,
    'true_minus_wrong_actor_downhill_grad_contrast_i64':actor_downhill_diff,
    'true_actor_gradient_64':gT,'wrong_actor_gradient_64':gW,
    'true_minus_wrong_gradient_64':gd,
    'correct_wrong_per_input_gradient_cosine':[cos(gT[i],gW[i]) for i in (0,1)],
    'true_side1_minus_side0_gradient_64':G,
    'wrong_side1_minus_side0_gradient_64':H,
    'target_gradient_difference_side1_minus_side0_64':T,
    'true_differential_downhill_dot_original_Dq':dot(neg(G),dq),
    'wrong_differential_downhill_dot_original_Dq':dot(neg(H),dq),
    'true_minus_wrong_differential_downhill_dot_original_Dq':dot(neg(T),dq),
    'true_differential_downhill_dot_actor_Dk':dot(neg(G),dk),
    'wrong_differential_downhill_dot_actor_Dk':dot(neg(H),dk),
    'true_minus_wrong_differential_downhill_dot_actor_Dk':dot(neg(T),dk),
    'true_differential_downhill_cos_actor_Dk':cos(neg(G),dk),
    'wrong_differential_downhill_cos_actor_Dk':cos(neg(H),dk),
    'true_minus_wrong_differential_downhill_cos_actor_Dk':cos(neg(T),dk),
    'true_differential_downhill_cos_original_Dq':cos(neg(G),dq),
    'wrong_differential_downhill_cos_original_Dq':cos(neg(H),dq),
    'true_minus_wrong_differential_downhill_cos_original_Dq':cos(neg(T),dq),
    'true_grad_nonzero_sides':[sum(v!=0 for v in g) for g in gT],
    'wrong_grad_nonzero_sides':[sum(v!=0 for v in g) for g in gW],
    'reciprocal_gradient_source_sign_favorable_both_true':
       all(v>0 for v in actor_downhill_t),
    'original_both_actor_keys_favorable':m0>0 and m1>0
  }
  need(all(v is not None for v in rec['correct_wrong_per_input_gradient_cosine']),
   'original true/wrong source gradients nonzero all prompts')
  records.append(rec)
 need(len(records)==12,'all 12 original paired factual passages')
 return {'topology':top,'original_native_shift8_gradient_receipt_SHA256':hashf(d_path),
   'original_native_source_Q64_K64_receipt_SHA256':hashf(k_path),
   'pairs':records}
def summary(r):
 d=r['pairs']
 m=[x for x in d]
 tside=[v for x in d for v in x['true_actor_downhill_grad_source_contrast_i64']]
 wside=[v for x in d for v in x['wrong_actor_downhill_grad_source_contrast_i64']]
 cosT=[x['true_differential_downhill_cos_actor_Dk'] for x in d]
 cosW=[x['wrong_differential_downhill_cos_actor_Dk'] for x in d]
 need(all(v is not None for v in cosT+cosW),'no zero differential BPE gradients')
 control={}
 for sh in (1,3,6):
  control[str(sh)]={'true_cosine_median':statistics.median(
      cos(neg(x['true_side1_minus_side0_gradient_64']),d[(i+sh)%12]['K1_minus_K0_64'])
      for i,x in enumerate(d)),
    'wrong_cosine_median':statistics.median(
      cos(neg(x['wrong_side1_minus_side0_gradient_64']),d[(i+sh)%12]['K1_minus_K0_64'])
      for i,x in enumerate(d))}
 r['summary']={
  'TRAIN_reciprocal_passages':12,
  'original_reciprocal_query_alignment_positive':sum(x['original_query_reciprocal_C_i64']>0 for x in d),
  'original_both_actor_key_own_scores_favorable':sum(x['original_both_actor_keys_favorable'] for x in d),
  'true_source_gradient_actor_downhill_favorable_queries':sum(v>0 for v in tside),
  'wrong_source_gradient_actor_downhill_favorable_queries':sum(v>0 for v in wside),
  'true_both_reciprocal_actor_downhill_favorable_passages':sum(x['reciprocal_gradient_source_sign_favorable_both_true'] for x in d),
  'true_target_gradient_differential_favorable_actor_Dk':sum(x['true_differential_downhill_dot_actor_Dk']>0 for x in d),
  'wrong_target_gradient_differential_favorable_actor_Dk':sum(x['wrong_differential_downhill_dot_actor_Dk']>0 for x in d),
  'true_target_gradient_differential_favorable_query_Dq':sum(x['true_differential_downhill_dot_original_Dq']>0 for x in d),
  'wrong_target_gradient_differential_favorable_query_Dq':sum(x['wrong_differential_downhill_dot_original_Dq']>0 for x in d),
  'true_gradient_differential_cos_actor_Dk_median':statistics.median(cosT),
  'wrong_gradient_differential_cos_actor_Dk_median':statistics.median(cosW),
  'true_gradient_differential_cos_query_Dq_median':statistics.median(x['true_differential_downhill_cos_original_Dq'] for x in d),
  'wrong_gradient_differential_cos_query_Dq_median':statistics.median(x['wrong_differential_downhill_cos_original_Dq'] for x in d),
  'true_wrong_per_example_gradient_cosine_median':statistics.median(
      c for x in d for c in x['correct_wrong_per_input_gradient_cosine']),
  'cyclic_control_shifted_actor_keys':control,
  'native_score_gradient_straight_through_Q26_not_exact_hard_topk_derivative':True,
  'source_addresses_for_posthoc_only':True,
  'no_new_BPTT_or_optimizer':True}
if __name__=='__main__':
 need(len(sys.argv)==5,'usage audit.py D1 D7 K1 K7')
 result={t:read_native(sys.argv[1+i],sys.argv[3+i],t) for i,t in enumerate(('ring1','ring7'))}
 for r in result.values():summary(r)
 print(json.dumps({'schema':'ar028m/native-original-NTP-Q64-gradient-vs-reciprocal-geometry/1',
  'status':'PASS','runs':result},indent=2,sort_keys=True))
