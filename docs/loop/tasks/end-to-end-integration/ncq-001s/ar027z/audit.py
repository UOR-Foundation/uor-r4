#!/usr/bin/env python3
"""Frozen native Q64 orthogonal projection: exact integer-rational audit.

All 24 original native TRAIN actor queries per ring1/ring7. Counterfactual
scores computed as exact rational numerator, no floating rounding or source
labels inside the protocol-key or random control projection. Not inference.
"""
from pathlib import Path
from collections import Counter
from itertools import product
import hashlib,json,math,statistics,sys
MODEL='672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e'
TOK='a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377'
SEED=b'AR027z/protocol-independent-random-direction/v1'
def need(v,msg):
 if not v:raise AssertionError(msg)
def rng_direction():
 # Fixed SHA256 counter stream: independent of native case/actor keys or result.
 result=[]
 for i in range(64):
  digest=hashlib.sha256(SEED+(i).to_bytes(4,'big')).digest()
  x=int.from_bytes(digest[:4],'big',signed=False)
  result.append((x%65535)-32767)
 assert len(result)==64 and any(result)
 return result
def dot(a,b):
 need(len(a)==len(b)==64,'original 64-dimensional Q/K vectors')
 return sum(int(x)*int(y) for x,y in zip(a,b))
def score(q,k):
 return max(-(1<<31),min((1<<31)-1,((dot(q,k)+(1<<17))>>18)))
def projection(q,axis,keys):
 norm=dot(axis,axis)
 need(norm>0,'projection axis nonzero')
 qa=dot(q,axis)
 numbers=[dot(q,k)*norm-qa*dot(axis,k) for k in keys]
 return numbers,norm
def protocol_cases(path,top):
 raw=Path(path).read_bytes()
 rows=[json.loads(x) for x in raw.splitlines()]
 need(Counter(x['stage'] for x in rows)=={
  'seal':1,'identity_parity':1,'AR027L_ORIGINAL_NATIVE_VECTOR':24,
  'AR027L_VECTOR_COMPLETE':1},'original native 27 records per ring')
 seal=rows[0];last=rows[-1]
 need(seal['original_checkpoint_sha256']==MODEL and
  seal['original_tokenizer_sha256']==TOK and
  seal['cross_plane_variant']==top and seal['train_articles']==[0,2,3]
  and seal['strict_articles']==[1,4,5]
  and seal['no_S21_TEST_access'] and seal['no_artifact_promotion']
  and seal['physical_source_addresses_used_only_for_posthoc_grading'],
  'frozen original model TRAIN-only sealed test')
 need(last['topology']==top and last['frozen_original_checkpoint_unchanged']
  and last['no_model_promotion'] and last['S21_TEST_unopened'],
  'original native R4 no-promotion seal')
 return raw,[x for x in rows if x['stage']=='AR027L_ORIGINAL_NATIVE_VECTOR']
def audit(path,top):
 raw,records=protocol_cases(path,top)
 control=rng_direction()
 need(dot(control,control)>0,'random control nonzero')
 obs={}
 for x in records:
  key=(x['article'],x['reverse'],x['swap'],x['side'])
  need(key not in obs and x['article'] in (0,2,3)
   and x['side'] in (0,1)
   and x['protocol_key_writer_step']==3
   and x['actor_source_writer_steps']==[s-1 for s in x['actor_source_value_steps']]
   and x['source_positions_posthoc_grading_only']
   and x['reference_prepared_native_forward']
   and x['frozen_original_native_inputs']
   and x['no_model_promotion'],'actual causal native physical source identity')
  q=x['query64'];kp=x['protocol_key64'];k0=x['actor0_key64'];k1=x['actor1_key64']
  original=[score(q,kp),score(q,k0),score(q,k1)]
  need(original==[x['native_original_protocol_score'],
     x['native_original_actor0_score'],x['native_original_actor1_score']],
   'independently reproduced original exact native Q15/Q18 scoring')
  keys=[kp,k0,k1]
  p,normp=projection(q,kp,keys)
  r,normr=projection(q,control,keys)
  need(p[0]==0,'exact projection protocol dot zero by algebra')
  # No rounding before exact projected score comparison: all scores share
  # the same positive per-case denominator.
  entries={
   'original':[int(v) for v in original],
   'protocol_orthogonal_rational_numerators':p,
   'random_control_rational_numerators':r
  }
  comparisons={}
  for name,value in entries.items():
   # p=prefix index0, original physically stored actor0/1 at index1/2.
   actor=1+x['side'];other=2-x['side']
   comparisons[name]={
     'asked_actor_beats_other_actor':value[actor]>value[other],
     'asked_actor_beats_protocol':value[actor]>value[0],
     'protocol_beats_both_actor_keys':value[0]>max(value[1],value[2]),
     'actor_margin_numerator':value[actor]-value[other],
     'protocol_margin_numerator':value[0]-value[actor]
   }
  obs[key]={
   'article':key[0],'reverse':key[1],'swap':key[2],'side':key[3],
   'protocol_writer_step':x['protocol_key_writer_step'],
   'actor_writer_steps':x['actor_source_writer_steps'],
   'query64':q,'protocol_key64':kp,'actor0_key64':k0,'actor1_key64':k1,
   'original_native_scores':original,
   'protocol_orthogonal_numerators':p,'protocol_axis_norm_squared':normp,
   'random_orthogonal_numerators':r,'random_axis_norm_squared':normr,
   'scores':comparisons
  }
 need(set(obs)=={(a,r,s,side) for a in (0,2,3)
     for r,s,side in product((False,True),(False,True),(0,1))},
   'full 24 original actual TRAIN actor questions')
 pairrows=[]
 for a,rev,swap in product((0,2,3),(False,True),(False,True)):
  x=obs[(a,rev,swap,0)];y=obs[(a,rev,swap,1)]
  for k in ('protocol_key64','actor0_key64','actor1_key64'):
   need(x[k]==y[k],f'physical writer key immutable per passage {k}')
  comparison={}
  for name in x['scores']:
   xx=x['scores'][name];yy=y['scores'][name]
   comparison[name]={
     'both_queries_actor_key_correct':xx['asked_actor_beats_other_actor'] and
        yy['asked_actor_beats_other_actor'],
     'both_queries_asked_actor_beats_protocol':xx['asked_actor_beats_protocol'] and
        yy['asked_actor_beats_protocol'],
     'at_least_one_query_correct':xx['asked_actor_beats_other_actor'] or
        yy['asked_actor_beats_other_actor']
   }
  pairrows.append({'article':a,'reverse':rev,'swap':swap,'controls':comparison})
 def summarize(name):
  cases=[c['scores'][name] for c in obs.values()]
  pairs=[p['controls'][name] for p in pairrows]
  margin=[c['actor_margin_numerator'] /
     (1 if name=='original' else
       c0['protocol_axis_norm_squared'] if name=='protocol_orthogonal_rational_numerators'
       else c0['random_axis_norm_squared'])
       for c0 in obs.values() for c in [c0['scores'][name]]]
  return {
   'original_train_questions':24,
   'asked_actor_beats_other_actor':sum(c['asked_actor_beats_other_actor'] for c in cases),
   'asked_actor_beats_protocol':sum(c['asked_actor_beats_protocol'] for c in cases),
   'protocol_beats_both_actor_keys':sum(c['protocol_beats_both_actor_keys'] for c in cases),
   'reciprocal_actor_pair_correct':sum(p['both_queries_actor_key_correct'] for p in pairs),
   'reciprocal_both_beat_protocol':sum(p['both_queries_asked_actor_beats_protocol'] for p in pairs),
   'median_actor_margin_in_raw_dot_units':statistics.median(margin)
  }
 summaries={name:summarize(name) for name in next(iter(obs.values()))['scores']}
 return {
  'topology':top,'source_sha256':hashlib.sha256(raw).hexdigest(),
  'native_source_records':27,'sha256_control_seed':SEED.decode(),
  'frozen_random_direction64':control,'random_control_direction_norm_squared':dot(control,control),
  'summaries':summaries,
  'original_question_cases':list(obs.values()),
  'same_passage_actor_pairs':pairrows,
  'no_gold_source_index_in_projection':True,
  'exact_rational_not_native_inference':True
 }
if __name__=='__main__':
 need(len(sys.argv)==3,'usage: audit.py AR027l-ring1 AR027l-ring7')
 reports={t:audit(p,t) for t,p in zip(('ring1','ring7'),sys.argv[1:])}
 print(json.dumps({'schema':'ar027z/original-native-protocol-orthogonal-rational-probe/1',
  'status':'PASS','scope':'saved original R4 Q64/K64 exact rational posthoc protocol/random projection, NO native inference or BPTT',
  'runs':reports},sort_keys=True,indent=2))
