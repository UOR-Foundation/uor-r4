#!/usr/bin/env python3
"""AR027r source-gradient factorial, exact frozen original native saved receipts.
No BPTT replay, gradient/source address teacher, new training or S21 TEST.
"""
from pathlib import Path
from collections import Counter,defaultdict
import hashlib,json,itertools,statistics,sys
MODEL='672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e'
TOKEN='a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377'
FACTORS=('reverse','swap','side','wrong_target_control')
def check(v,msg):
 if not v: raise AssertionError(msg)
def ndot(a,b):return sum(int(x)*int(y) for x,y in zip(a,b))
def roundshift(v,shift):return (v+(1<<(shift-1)))>>shift
def qkscore(q,k):
 return max(-(1<<31), min((1<<31)-1,roundshift(ndot(q,k),18)))
def arm(rows,topology):
 check(Counter(r['stage'] for r in rows)=={'seal':1,'identity_parity':1,
   'AR027Q_ORIGINAL_PRECENTER':48,'AR027Q_PRECENTER_COMPLETE':1},
   'original native stage census')
 seal=next(x for x in rows if x['stage']=='seal')
 check(seal['cross_plane_variant']==topology
   and seal['original_checkpoint_sha256']==MODEL
   and seal['original_tokenizer_sha256']==TOKEN,'frozen checkpoint/tokenizer and ring')
 check(seal['train_articles']==[0,2,3]
   and seal['strict_articles']==[1,4,5]
   and seal['no_S21_TEST_access'] and seal['no_artifact_promotion'],'original TRAIN/strict partition')
 final=rows[-1]
 check(final['frozen_checkpoint_unchanged']
   and final['S21_TEST_unopened'] and final['no_model_promotion'],'frozen exit')
 cases={}
 for c in rows:
  if c['stage']!='AR027Q_ORIGINAL_PRECENTER': continue
  k=(c['article'],c['reverse'],c['swap'],c['side'],c['wrong_target_control'])
  check(k not in cases,'unique native original factor cell')
  check(c['article'] in (0,2,3)
    and c['source_addresses_posthoc_grading_only']
    and c['original_gradients_not_modified'],'no source-address training oracle')
  check(c['correct_original_BPE'] != c['other_original_BPE']
    and c['actual_target_BPE']==(c['other_original_BPE'] if c['wrong_target_control']
      else c['correct_original_BPE']),'correct vs deliberately wrong next BPE control')
  check(len(c['probes'])==1,'one final original native supervised read')
  p=c['probes'][0]
  check(p['model_dim']==1024 and len(p['dr'])==1024
    and len(p['actor0_value'])==len(p['actor1_value'])==1024,'1024D readout/value vectors')
  check(len(p['query64'])==len(p['actor0_key64'])==len(p['actor1_key64'])==64,
    '64D Q/K vectors distinct from model values')
  check(p['actor0_writer_step']==p['actor0_value_step']-1
    and p['actor1_writer_step']==p['actor1_value_step']-1
    and p['actor0_writer_step']<p['read_step']
    and p['actor1_writer_step']<p['read_step'],'original causal physical writer lag')
  for ix in (0,1):
   raw=ndot(p['dr'],p[f'actor{ix}_value'])
   check(raw==p[f'actor{ix}_raw_dr_dot_value']
     and roundshift(raw,15)==p[f'actor{ix}_rounded_read_dp'],
     'original native 1024D dot product and Q15 round')
   check(qkscore(p['query64'],p[f'actor{ix}_key64'])==
     p[f'actor{ix}_qk_score'],'original native 64D Q/K score and shift')
  kpos=p['positive_support'];n=len(p['selected_writer_steps'])
  check(1<=kpos<=n<=8
    and len(p['selected_weights_q15'])==n
    and all(v>0 for v in p['selected_weights_q15'][:kpos])
    and all(v==0 for v in p['selected_weights_q15'][kpos:]),
    'original selected sources, Q15 positive support')
  read0=p['actor0_rounded_read_dp']
  read1=p['actor1_rounded_read_dp']
  raw0=p['actor0_raw_dr_dot_value']
  raw1=p['actor1_raw_dr_dot_value']
  direction=(1 if c['side']==0 else -1)
  cases[k]={
   'article':c['article'],'reverse':c['reverse'],'swap':c['swap'],
   'side':c['side'],'wrong_target_control':c['wrong_target_control'],
   'target_BPE':c['actual_target_BPE'],'prefix_hash':c['prefix_sha256'],
   'read_diff':read0-read1,'raw_read_diff':raw0-raw1,
   'actor_relative_read_diff':(read0-read1)*direction,
   'actor_relative_raw_read_diff':(raw0-raw1)*direction,
   'actor_appropriate_positive':int((read0-read1)*direction>0),
   'wrong_actor_positive':int((read0-read1)*direction<0),
   'query_actor_source_qk_diff':(p['actor0_qk_score']-p['actor1_qk_score'])*direction,
   'actor0_writer':p['actor0_writer_step'],'actor1_writer':p['actor1_writer_step'],
   'actor0_source_value_step':p['actor0_value_step'],
   'actor1_source_value_step':p['actor1_value_step'],
   'selected_target_actor':int([p['actor0_writer_step'],p['actor1_writer_step']][c['side']]
      in p['selected_writer_steps'][:kpos]),
   'selected_wrong_actor':int([p['actor1_writer_step'],p['actor0_writer_step']][c['side']]
      in p['selected_writer_steps'][:kpos]),
   'selected_prefix':int(3 in p['selected_writer_steps'][:kpos]),
   'positive_support':kpos,
   'value0':p['actor0_value'],'value1':p['actor1_value'],
   'key0':p['actor0_key64'],'key1':p['actor1_key64'],'q':p['query64'],
  }
 check(len(cases)==3*16,'full factorial blocks 3x2x2x2x2')
 check(set(cases)=={(a,r,s,side,wrong) for a in (0,2,3)
   for r,s,side,wrong in itertools.product((False,True),repeat=4)},
    'no factorial holes')
 # Pair target only, then query side. Passage order/value swap are distinct
 # interventions and are NOT incorrectly assumed to leave physical source
 # tensor indices or token identities fixed.
 for a,r,s,side in itertools.product((0,2,3),(False,True),(False,True),(0,1)):
  x=cases[(a,r,s,side,False)]; y=cases[(a,r,s,side,True)]
  check(x['prefix_hash']==y['prefix_hash'] and
    x['value0']==y['value0'] and x['value1']==y['value1'] and
    x['key0']==y['key0'] and x['key1']==y['key1'] and x['q']==y['q'],
    'only target changed, original native source values/keys/query frozen')
 for a,r,s,wrong in itertools.product((0,2,3),(False,True),(False,True),(False,True)):
  x=cases[(a,r,s,0,wrong)]; y=cases[(a,r,s,1,wrong)]
  check(x['value0']==y['value0'] and x['value1']==y['value1'] and
    x['key0']==y['key0'] and x['key1']==y['key1'],
    'actual same factual passage physical K/U is immutable across actor questions')
 compact=[{k:v for k,v in case.items() if k not in ('value0','value1','key0','key1','q')}
   for case in cases.values()]
 compact=sorted(compact,key=lambda c:(c['article'],c['reverse'],c['swap'],
  c['side'],c['wrong_target_control']))
 groups=defaultdict(list)
 for c in compact:
  for dim in FACTORS:groups[(dim,str(c[dim]))].append(c)
  groups[('article',str(c['article']))].append(c)
  groups[('order_swap',str(int(c['reverse']))+str(int(c['swap'])))].append(c)
  groups[('side_target',str(c['side'])+str(int(c['wrong_target_control'])))].append(c)
  groups[('article_reverse',str(c['article'])+'_'+str(int(c['reverse'])))].append(c)
  groups[('article_swap',str(c['article'])+'_'+str(int(c['swap'])))].append(c)
 def stat(items):
  return {
   'n':len(items),
   'aligned':sum(x['actor_appropriate_positive'] for x in items),
   'opposed':sum(x['wrong_actor_positive'] for x in items),
   'mean_signed_read_diff':statistics.mean(x['actor_relative_read_diff'] for x in items),
   'mean_raw_read_diff':statistics.mean(x['actor_relative_raw_read_diff'] for x in items),
   'median_signed_read_diff':statistics.median(x['actor_relative_read_diff'] for x in items),
   'native_selected_correct_actor':sum(x['selected_target_actor'] for x in items),
   'native_selected_other_actor':sum(x['selected_wrong_actor'] for x in items),
   'native_selected_prefix':sum(x['selected_prefix'] for x in items)
  }
 factors={k[0]+'='+k[1]:stat(v) for k,v in sorted(groups.items())}
 cellmeans={(a,r,s,side,wrong):cases[(a,r,s,side,wrong)]['actor_relative_read_diff']
   for a in (0,2,3) for r,s,side,wrong in itertools.product((False,True),repeat=4)}
 effects={}
 for factor in FACTORS:
  values0=[c['actor_relative_read_diff'] for c in compact if not c[factor]]
  values1=[c['actor_relative_read_diff'] for c in compact if c[factor]]
  effects[factor]=statistics.mean(values1)-statistics.mean(values0)
 paired=[]
 for a,r,s,side in itertools.product((0,2,3),(False,True),(False,True),(0,1)):
  x=cases[(a,r,s,side,False)];y=cases[(a,r,s,side,True)]
  paired.append({'article':a,'reverse':r,'swap':s,'side':side,
     'correct_relative':x['actor_relative_read_diff'],
     'wrong_relative':y['actor_relative_read_diff'],
     'reverses_sign':x['actor_relative_read_diff']*y['actor_relative_read_diff']<0})
 reciprocal=[]
 for a,r,s in itertools.product((0,2,3),(False,True),(False,True)):
  x=cases[(a,r,s,0,False)];y=cases[(a,r,s,1,False)]
  reciprocal.append({'article':a,'reverse':r,'swap':s,
    'both_actors_correct_precenter':x['actor_appropriate_positive'] and y['actor_appropriate_positive'],
    'both_actors_correct_QK_forward':x['query_actor_source_qk_diff']>0
      and y['query_actor_source_qk_diff']>0})
 # Tests of pure source preference: along actor's side, this is a direction-
 # normalized signal. The same-source preference occurs when side0 and side1
 # align or oppose in opposite ways. Factor order may correlate with either.
 obs_order={}
 for a,s,wrong in itertools.product((0,2,3),(False,True),(False,True)):
  x=cases[(a,False,s,0,wrong)];y=cases[(a,True,s,0,wrong)]
  obs_order[(a,s,wrong)]=(x['read_diff'],y['read_diff'])
 return {
  'topology':topology,'rows':len(rows),'factorial_cells':len(compact),
  'counts':{
   'correct_target_actor_aligned':sum(c['actor_appropriate_positive'] for c in compact if not c['wrong_target_control']),
   'wrong_target_actor_aligned':sum(c['actor_appropriate_positive'] for c in compact if c['wrong_target_control']),
   'correct_target_reciprocal_pairs':sum(x['both_actors_correct_precenter'] for x in reciprocal),
   'forward_QK_correct_reciprocal_pairs':sum(x['both_actors_correct_QK_forward'] for x in reciprocal),
   'target_switch_reversals':sum(x['reverses_sign'] for x in paired),
   'correct_target_actor_QK_positive':sum(c['query_actor_source_qk_diff']>0 for c in compact if not c['wrong_target_control']),
  },
  'main_effects_signed_read_diff':effects,
  'group_statistics':factors,
  'target_switch_pairs':paired,'actor_reciprocal_pairs':reciprocal,
  'original_native_factorial_cells':compact,
 }
def main(paths):
 results={}
 for topology,path in zip(('ring1','ring7'),paths):
  raw=Path(path).read_bytes()
  rows=[json.loads(x) for x in raw.splitlines()]
  results[topology]=arm(rows,topology)
  results[topology]['sha256']=hashlib.sha256(raw).hexdigest()
 # Same factor inventory but no presumption that actual original 1024D
 # readout gradient is topology-invariant for every example. Report differences.
 cross={'per_factor_cells':len(results['ring1']['original_native_factorial_cells']),
   'same_signed_raw_gradient':0,'same_rounded_read_difference':0,
   'same_actor_alignment_sign':0,'changed_signed_gradient_cells':[],
   'source_geometry_score_changed':0}
 for row1,row7 in zip(results['ring1']['original_native_factorial_cells'],
    results['ring7']['original_native_factorial_cells']):
  key={k:row1[k] for k in ('article','reverse','swap','side','wrong_target_control')}
  for k in key:
   check(row1[k]==row7[k],f'factorial cell mismatch {k}')
  same_raw=row1['raw_read_diff']==row7['raw_read_diff']
  same_round=row1['read_diff']==row7['read_diff']
  same_direction=row1['actor_appropriate_positive']==row7['actor_appropriate_positive']
  cross['same_signed_raw_gradient']+=int(same_raw)
  cross['same_rounded_read_difference']+=int(same_round)
  cross['same_actor_alignment_sign']+=int(same_direction)
  cross['source_geometry_score_changed']+=int(row1['query_actor_source_qk_diff']!=row7['query_actor_source_qk_diff'])
  if not same_raw or not same_round:
   cross['changed_signed_gradient_cells'].append({**key,
     'ring1_raw':row1['raw_read_diff'],'ring7_raw':row7['raw_read_diff'],
     'ring1_rounded':row1['read_diff'],'ring7_rounded':row7['read_diff']})
 print(json.dumps({'schema':'ar027r/original-native-actor-order-swap-target-factorial/1',
  'status':'PASS','scope':'saved actual native original TRAIN dr/value and Q/K readout independent integer audit; no BPTT replay, actor oracle or model modification',
  'results':results,'cross_topology':cross},indent=2,sort_keys=True))
if __name__=='__main__':
 check(len(sys.argv)==3,'usage: audit.py ring1-original-native.jsonl ring7-original-native.jsonl')
 main(sys.argv[1:])
