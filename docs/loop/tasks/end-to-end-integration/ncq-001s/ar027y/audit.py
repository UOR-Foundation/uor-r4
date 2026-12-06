#!/usr/bin/env python3
"""Exact saved original native 64D physical Q/K and protocol dominance auditor.

Uses original AR027l actual Rust Q64,K64 protocol plus actor memory vectors
and AR027t original TRAIN lexical full factorial actor QK64. Completely
read-only, no gradient, no model forward or source-address training.
"""
from collections import Counter,defaultdict
from pathlib import Path
from itertools import product
import hashlib,json,math,statistics,sys
MODEL="672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
TOK="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
ROSTER="c9e1909b1865877c0c3c535334fefa2e6f0343861e8ef5d71247fb77725155cc"
def need(x,m):
 if not x:raise AssertionError(m)
def digest(p):return hashlib.sha256(Path(p).read_bytes()).hexdigest()
def dot(a,b):
 need(len(a)==len(b)==64,"64D native original vector")
 return sum(int(x)*int(y) for x,y in zip(a,b))
def score(q,k):
 z=dot(q,k)
 return max(-(1<<31),min((1<<31)-1,(z+(1<<17))>>18))
def norm(a):return math.sqrt(dot(a,a))
def cos(a,b):
 d=norm(a)*norm(b)
 return dot(a,b)/d if d else None
def median(v):return statistics.median(v) if v else None
def stage_rows(path,top,stage):
 raw=Path(path).read_bytes()
 rows=[json.loads(x) for x in raw.splitlines()]
 expected={'seal':1,'identity_parity':1,stage:24 if stage=='AR027L_ORIGINAL_NATIVE_VECTOR' else 576,
      'AR027L_VECTOR_COMPLETE' if stage=='AR027L_ORIGINAL_NATIVE_VECTOR'
       else 'AR027T_FULL_COMPLETE':1}
 need(Counter(r['stage'] for r in rows)==expected,"native original stage census")
 seal=rows[0]
 need(seal['cross_plane_variant']==top and
      seal['original_checkpoint_sha256']==MODEL and
      seal['original_tokenizer_sha256']==TOK and
      seal['train_articles']==[0,2,3] and
      seal['strict_articles']==[1,4,5] and
      seal['no_S21_TEST_access'] and
      seal['no_artifact_promotion'],"frozen original input/no sealed TEST")
 exit=rows[-1]
 need(exit['topology']==top and exit['no_model_promotion'] and
      exit['S21_TEST_unopened'],"no promotion")
 if stage=='AR027L_ORIGINAL_NATIVE_VECTOR':
  need(exit['frozen_original_checkpoint_unchanged'] and
       exit['train_cases']==24 and
       exit['source_positions_posthoc_grading_only'],"original native protocol readout seal")
 else:
  need(exit['checkpoint_frozen_sha256']==MODEL and
       exit['original_model_unchanged'] and
       exit['no_source_address_gradient'] and
       exit['inputs']==288 and
       exit['original_native_BPE_gradients']==576 and
       exit['roster_sha256']==ROSTER,"original lexical factorial roster seal")
 return [x for x in rows if x['stage']==stage]
def vector_diff(a,b):return [x-y for x,y in zip(a,b)]
def component(q,k1,k2):
 signed=[int(x)*(int(y)-int(z)) for x,y,z in zip(q,k1,k2)]
 total=sum(signed)
 abs_sum=sum(abs(x) for x in signed)
 top=sorted((abs(x) for x in signed),reverse=True)
 return {
  'raw_margin':total,
  'native_rounded_margin':score(q,k1)-score(q,k2),
  'positive_coordinate_count':sum(x>0 for x in signed),
  'negative_coordinate_count':sum(x<0 for x in signed),
  'zero_coordinate_count':sum(x==0 for x in signed),
  'cancellation_fraction':1-abs(total)/abs_sum if abs_sum else 0,
  'top_abs_1_fraction':sum(top[:1])/abs_sum if abs_sum else 0,
  'top_abs_4_fraction':sum(top[:4])/abs_sum if abs_sum else 0,
  'top_abs_8_fraction':sum(top[:8])/abs_sum if abs_sum else 0,
  'top_abs_16_fraction':sum(top[:16])/abs_sum if abs_sum else 0,
  'largest_signed_coordinate_indexes':sorted(range(64),key=lambda j:abs(signed[j]),reverse=True)[:8],
  'signed_64_coordinate_raw_products':signed,
  'key1_norm':norm(k1),'key2_norm':norm(k2),
  'query_cos_key1':cos(q,k1),'query_cos_key2':cos(q,k2),
  'key1_cos_key2':cos(k1,k2)
 }
def analyze_original(rows,top):
 obs={}
 for r in rows:
  key=(r['article'],r['reverse'],r['swap'],r['side'])
  need(key not in obs and key[0] in (0,2,3) and key[3] in (0,1),"unique original question")
  need(r['source_positions_posthoc_grading_only'] and
       r['frozen_original_native_inputs'] and
       r['reference_prepared_native_forward'] and
       not r['no_model_promotion']==False,"native original reference evidence")
  need(r['protocol_key_writer_step']==3 and
       r['actor_source_writer_steps']==[x-1 for x in r['actor_source_value_steps']] and
       all(x<r['query_token_count'] for x in r['actor_source_value_steps']),
       "physical protocol/actor writer positions causal")
  q,kp,k0,k1=(r[x] for x in
   ('query64','protocol_key64','actor0_key64','actor1_key64'))
  sp,s0,s1=score(q,kp),score(q,k0),score(q,k1)
  need((sp,s0,s1)==(r['native_original_protocol_score'],
         r['native_original_actor0_score'],r['native_original_actor1_score']) and
       s0-s1==r['native_original_actor0_minus_actor1'],
       "exact original native i64 Q64/K64 score parity")
  requested=key[3]
  kt,kother=(k0,k1) if requested==0 else (k1,k0)
  st,so=(s0,s1) if requested==0 else (s1,s0)
  obs[key]={
   'article':key[0],'reverse':key[1],'swap':key[2],'side':requested,
   'source_writer_steps':r['actor_source_writer_steps'],
   'protocol_writer_step':r['protocol_key_writer_step'],
   'protocol_score':sp,'correct_actor_score':st,'other_actor_score':so,
   'protocol_higher_than_target':sp>st,
   'protocol_higher_than_both_actors':sp>max(st,so),
   'target_actor_higher_than_other':st>so,
   'protocol_vs_target':component(q,kp,kt),
   'protocol_vs_other':component(q,kp,kother),
   'target_vs_other':component(q,kt,kother),
   'query_norm':norm(q),
   'protocol_norm':norm(kp),
   'target_key_norm':norm(kt),
   'other_key_norm':norm(kother)
  }
 need(set(obs)=={(a,r,s,side) for a in (0,2,3)
   for r,s in product((False,True),repeat=2) for side in (0,1)},
   'full TRAIN 24 actor questions')
 reciprocals=[]
 for a,rev,sw in product((0,2,3),(False,True),(False,True)):
  o0=obs[(a,rev,sw,0)];o1=obs[(a,rev,sw,1)]
  k0=next(r for r in rows if (r['article'],r['reverse'],r['swap'],r['side'])==(a,rev,sw,0))
  k1=next(r for r in rows if (r['article'],r['reverse'],r['swap'],r['side'])==(a,rev,sw,1))
  for f in ('protocol_key64','actor0_key64','actor1_key64'):
   need(k0[f]==k1[f],f"physically immutable native writer {f}")
  dQ=vector_diff(k0['query64'],k1['query64'])
  dK=vector_diff(k0['actor0_key64'],k0['actor1_key64'])
  reciprocals.append({
   'article':a,'reverse':rev,'swap':sw,
   'both_actor_QK_directions_correct':o0['target_actor_higher_than_other']
     and o1['target_actor_higher_than_other'],
   'both_questions_beat_protocol':not o0['protocol_higher_than_target']
     and not o1['protocol_higher_than_target'],
   'query_difference_cosine_actor_key_difference':cos(dQ,dK),
   'query_difference_norm':norm(dQ),
   'actor_key_difference_norm':norm(dK),
   'both_source_keys_physically_immutable':True
  })
 details=list(obs.values())
 return {
  'topology':top,'records':len(details),
  'protocol_beats_queried_actor':sum(x['protocol_higher_than_target'] for x in details),
  'protocol_beats_both_actor_keys':sum(x['protocol_higher_than_both_actors'] for x in details),
  'queried_actor_beats_other_actor':sum(x['target_actor_higher_than_other'] for x in details),
  'actor_pair_reciprocal_QK':sum(x['both_actor_QK_directions_correct'] for x in reciprocals),
  'actor_pair_both_beat_protocol':sum(x['both_questions_beat_protocol'] for x in reciprocals),
  'median_protocol_minus_target_score':median([x['protocol_score']-x['correct_actor_score'] for x in details]),
  'median_protocol_key_norm_div_target_key_norm':median([
     x['protocol_norm']/x['target_key_norm'] if x['target_key_norm'] else None for x in details]),
  'median_query_cos_protocol':median([x['protocol_vs_target']['query_cos_key1'] for x in details]),
  'median_query_cos_target':median([x['protocol_vs_target']['query_cos_key2'] for x in details]),
  'median_protocol_vs_target_raw_margin_cancellation':median([
     x['protocol_vs_target']['cancellation_fraction'] for x in details]),
  'median_protocol_vs_target_top8_abs_contribution':median([
     x['protocol_vs_target']['top_abs_8_fraction'] for x in details]),
  'median_actor_query_delta_cos_actor_key_delta':median([
     x['query_difference_cosine_actor_key_difference'] for x in reciprocals]),
  'cases':details,'paired_actor_questions':reciprocals
 }
def analyze_lexical(rows,top):
 cases={}
 for x in rows:
  key=(x['actor_pair_article'],x['value_pair_article'],
    x['actor_flip'],x['value_flip'],x['reverse'],x['swap'],x['side'],x['wrong_target'])
  need(key not in cases,"lexical original factorial unique")
  need(x['actor_pair_article'] in (0,2,3) and x['value_pair_article'] in (0,2,3)
   and x['posthoc_source_address_grade_only']
   and x['no_native_forward_or_BPTT_changes'],
   "original lexical TRAIN and no source oracle")
  need(x['source_writer_steps']==[s-1 for s in x['source_value_steps']]
   and all(s<x['original_supervised_step'] for s in x['source_value_steps']),
   "original source lag/causal question")
  q,k0,k1=x['original_query64'],x['original_actor0_key64'],x['original_actor1_key64']
  sc0,sc1=score(q,k0),score(q,k1)
  need([sc0,sc1]==x['original_actor_QK_scores'],
   "exact original lexical source QK scores")
  correct=x['side']
  qkey,kother=(k0,k1) if correct==0 else (k1,k0)
  cases[key]={
   'actor_pair_article':x['actor_pair_article'],
   'value_pair_article':x['value_pair_article'],
   'actor_flip':x['actor_flip'],'value_flip':x['value_flip'],
   'reverse':x['reverse'],'swap':x['swap'],
   'side':correct,'wrong_target':x['wrong_target'],
   'prefix_sha256':x['prefix_sha256'],
   'queried_actor_QK_direction_correct':sc0>sc1 if correct==0 else sc1>sc0,
   'queried_actor_score_margin':sc0-sc1 if correct==0 else sc1-sc0,
   'source_value_writer_steps':x['source_writer_steps'],
   'query_norm':norm(q),
   'queried_actor_key_norm':norm(qkey),
   'other_actor_key_norm':norm(kother),
   'queried_actor_cos':cos(q,qkey),
   'other_actor_cos':cos(q,kother),
   'actor_key_discrimination':component(q,qkey,kother)
  }
 need(len(cases)==576,"full native lexical 288 prompts with two targets")
 for a,v,af,vf,rev,sw,side in product((0,2,3),(0,2,3), (False,True),(False,True),
    (False,True),(False,True),(0,1)):
  c=cases[(a,v,af,vf,rev,sw,side,False)]
  w=cases[(a,v,af,vf,rev,sw,side,True)]
  need(c['prefix_sha256']==w['prefix_sha256'] and
       c['queried_actor_score_margin']==w['queried_actor_score_margin'] and
       c['source_value_writer_steps']==w['source_value_writer_steps'],
       "native QK selection invariant to original correct/wrong target control")
 data=[x for x in cases.values() if not x['wrong_target']]
 def block(items):
  return {
   'n':len(items),'actor_key_direction_correct':sum(x['queried_actor_QK_direction_correct'] for x in items),
   'median_signed_actor_margin':median([x['queried_actor_score_margin'] for x in items]),
   'median_cos_queried_key':median([x['queried_actor_cos'] for x in items]),
   'median_cos_other_key':median([x['other_actor_cos'] for x in items]),
   'median_queried_key_norm_div_other_key_norm':median([
      x['queried_actor_key_norm']/x['other_actor_key_norm'] for x in items]),
   'median_discrimination_top8_abs_contribution':median([
      x['actor_key_discrimination']['top_abs_8_fraction'] for x in items])
  }
 grouping={}
 for k in ('actor_pair_article','value_pair_article','actor_flip',
      'value_flip','reverse','swap','side'):
  vals=(0,2,3) if k.endswith('article') else (False,True) if k!='side' else (0,1)
  for v in vals:grouping[k+'='+str(v)]=block([x for x in data if x[k]==v])
 return {
  'topology':top,'native_gradient_rows':len(rows),'unique_inputs':len(data),
  'TRAIN_QK_actor_correct':sum(x['queried_actor_QK_direction_correct'] for x in data),
  'median_queried_actor_QK_margin':median([x['queried_actor_score_margin'] for x in data]),
  'median_discriminating_key_delta_top8_abs_contribution':median([
      x['actor_key_discrimination']['top_abs_8_fraction'] for x in data]),
  'per_factor':grouping,
  'case_actors':[{
   **{k:v for k,v in c.items() if k not in ('actor_key_discrimination',)},
   'key_discrimination':c['actor_key_discrimination']
  } for c in data],
  'no_protocol_key_in_original_lexical_receipts':True
 }
if __name__=='__main__':
 need(len(sys.argv)==5,"usage audit.py ar027l-ring1 ar027l-ring7 ar027t-ring1 ar027t-ring7")
 result={'schema':'ar027y/original-native-physical-protocol-vs-actor-Q64-K64/1',
    'status':'PASS','no_new_model_or_gradient':True,'runs':{}}
 for i,top in enumerate(('ring1','ring7')):
  l=stage_rows(sys.argv[1+i],top,'AR027L_ORIGINAL_NATIVE_VECTOR')
  t=stage_rows(sys.argv[3+i],top,'AR027T_FULL_NATIVE_BPE_CREDIT')
  result['runs'][top]={
   'original_AR027l_sha256':digest(sys.argv[1+i]),
   'original_AR027t_sha256':digest(sys.argv[3+i]),
   'original_protocol_actor':analyze_original(l,top),
   'TRAIN_cross_lexical_actor':analyze_lexical(t,top)
  }
 print(json.dumps(result,indent=2,sort_keys=True))
