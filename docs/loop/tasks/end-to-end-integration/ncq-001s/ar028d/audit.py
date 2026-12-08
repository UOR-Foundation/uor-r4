#!/usr/bin/env python3
"""AR028a independent exact original native query-score adjoint replay.

Shift8 original native loss-derived centered sparsemax dz_i and actual original
physical K64 writer keys drive the score-space query gradient. Reconstruct
sum_i round_shift26(dz_i * K_i[d]) and Q-score/actor downhill contrast from
saved frozen original BPTT events only. Do not extrapolate to exact discrete
finite-difference derivatives or learn from source addresses.
"""
from collections import Counter,defaultdict
from pathlib import Path
from itertools import product
import hashlib,json,sys,statistics
MODEL='672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e'
TOKENIZER='a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377'
CLAMP=1<<22
def need(v,msg):
 if not v:raise AssertionError(msg)
def dot(a,b):
 need(len(a)==len(b)==64,'actual original complete 64D vector')
 return sum(int(x)*int(y) for x,y in zip(a,b))
def rnd(x,k):return (int(x)+(1<<(k-1)))>>k
def score(q,k):
 return max(-(1<<31),min((1<<31)-1,rnd(dot(q,k),18)))
def audit(path,topology):
 raw=Path(path).read_bytes()
 rows=[json.loads(line) for line in raw.splitlines()]
 need(Counter(x['stage'] for x in rows)=={
  'seal':1,'identity_parity':1,'AR028D_SHIFT8_NATIVE_QUERY_CREDIT':48,
  'AR028D_SHIFT8_NATIVE_QUERY_CREDIT_COMPLETE':1,'AR028D_SHIFT8_RESEARCH_SHIFT_RESET':1},
  'original frozen native 52-row SHIFT8 credit trace census')
 seal=rows[0];end=rows[-2];reset=rows[-1]
 need(reset['topology']==topology and reset['score_shift_reset'] and
  reset['frozen_original_model'] and reset['no_checkpoint_promotion'] and
  reset['S21_TEST_unopened'],'research shift reset to zero and frozen model')
 need(seal['original_checkpoint_sha256']==MODEL and
  seal['original_tokenizer_sha256']==TOKENIZER and
  seal['cross_plane_variant']==topology and
  seal['train_articles']==[0,2,3] and seal['strict_articles']==[1,4,5] and
  seal['no_S21_TEST_access'] and seal['no_artifact_promotion'],
  'frozen original checksum and sealed TRAIN/strict partition')
 need(end['topology']==topology and
  end['original_train_prefixes']==24 and
  end['correct_wrong_BPTT_calls']==48 and
  end['original_checkpoint_unchanged'] and
  end['source_labels_grade_only'] and
  end['S21_TEST_unopened'] and
  end['no_model_promotion'],'original no-promotion final seal')
 cases={}
 for x in rows:
  if x['stage']!='AR028D_SHIFT8_NATIVE_QUERY_CREDIT':continue
  need(x['score_shift']==8 and x['native_original_score_gradient_shift']==26,
   'frozen original SHIFT8 and Q26 surrogate scale')
  key=(x['article'],x['reverse'],x['swap'],x['side'],
       x['wrong_target_control'])
  need(key not in cases and key[0] in (0,2,3),
    'unique original TRAIN actor question and supervision type')
  need(x['native_original_next_BPE_BPTT'] and
       x['posthoc_writer_identity_only'] and
       x['original_native_inference_unchanged'],
    'no source-oracle or changed learning')
  need(x['original_true_BPE']!=x['original_wrong_BPE'] and
       x['supervision_BPE']==(x['original_wrong_BPE'] if key[4] else x['original_true_BPE']),
    'native original true vs deliberately wrong next BPE supervision')
  need(x['physical_protocol_writer_step']==3 and
       x['physical_actor0_writer_step']<x['original_supervised_step'] and
       x['physical_actor1_writer_step']<x['original_supervised_step'],
    'protocol physical writer3 and two earlier source writer positions')
  q=x['original_query64']
  p=x['protocol_key64']
  a=x['actor0_key64']
  b=x['actor1_key64']
  graw=x['native_original_dq_raw64']
  gclamp=x['native_original_dq_clamped64']
  need(all(len(v)==64 for v in (q,p,a,b,graw,gclamp)),
    'complete original native Q/K and true loss-derived score adjoints')
  seen=set()
  reconst=[0]*64
  for rec in x['original_nonzero_writer_score_credit']:
   need(rec['head']==0 and
      rec['read_step']==x['original_supervised_step'] and
      rec['writer_step']+1==rec['source_value_step'] and
      rec['writer_step']<rec['read_step'] and
      rec['positive_weight_q15']>0 and
      rec['centered_dz']!=0 and
      rec['original_query64']==q and
      len(rec['physical_key64'])==64,
      'native score-gradient event on actual positive source support')
   need(rec['writer_step'] not in seen,'native unique selected physical writer key')
   seen.add(rec['writer_step'])
   if rec['writer_step']==3:
    need(rec['physical_key64']==p,'true native physical protocol key')
   if rec['writer_step']==x['physical_actor0_writer_step']:
    need(rec['physical_key64']==a,'true native physical source actor0 key')
   if rec['writer_step']==x['physical_actor1_writer_step']:
    need(rec['physical_key64']==b,'true native physical source actor1 key')
   for i,k in enumerate(rec['physical_key64']):
    reconst[i]+=rnd(int(rec['centered_dz'])*int(k),26)
  need(reconst==graw,
     'independent exact original score-space 64D query gradient from actual dz*K terms')
  need([max(-CLAMP,min(CLAMP,z)) for z in reconst]==gclamp,
     'original ACT_CLAMP score-space query adjoint exact parity')
  need(x['native_original_dz_entries']==len(x['original_nonzero_writer_score_credit']),
     'every original nonzero centered score-gradient event accounted for')
  need(len(x['original_selected_writer_steps'])==len(x['original_selected_weights_q15'])
     and 1<=x['native_positive_support']<=len(x['original_selected_writer_steps'])<=8,
     'real original top8/sparsemax selection and support')
  need(all(w>0 for w in x['original_selected_weights_q15'][:x['native_positive_support']]) and
       all(w==0 for w in x['original_selected_weights_q15'][x['native_positive_support']:]),
     'exact sparsemax positive support')
  asked=key[3]
  desired=a if asked==0 else b
  other=b if asked==0 else a
  keydelta=[ka-kb for ka,kb in zip(desired,other)]
  downhill=-dot(gclamp,keydelta)
  raw_downhill=-dot(graw,keydelta)
  source_active=x['physical_actor0_writer_step'] if asked==0 else x['physical_actor1_writer_step']
  row={
    'article':key[0],'reverse':key[1],'swap':key[2],
    'side':asked,'wrong_target':key[4],
    'prefix_sha256':x['prefix_sha256'],
    'true_BPE':x['original_true_BPE'],
    'wrong_BPE':x['original_wrong_BPE'],
    'original_NTP_loss':x['original_native_masked_BPE_loss'],
    'original_query_margin_actor':score(q,desired)-score(q,other),
    'original_query_margin_protocol':score(q,desired)-score(q,p),
    'actual_selected_writer_steps':x['original_selected_writer_steps'],
    'actual_selected_weights_q15':x['original_selected_weights_q15'],
    'native_positive_support':x['native_positive_support'],
    'original_nonzero_dz_entries':x['native_original_dz_entries'],
    'native_q64_gradient_nonzero':sum(z!=0 for z in gclamp),
    'native_q64_gradient_L1':sum(abs(z) for z in gclamp),
    'native_q64_raw_gradient_L1':sum(abs(z) for z in graw),
    'downhill_actor_relative_score_direction':downhill,
    'downhill_actor_relative_score_direction_raw':raw_downhill,
    'hypothetical_downhill_actor_gap_increases':downhill>0,
    'hypothetical_downhill_actor_gap_decreases':downhill<0,
    'physical_asked_actor_positive_support':source_active in
       x['original_selected_writer_steps'][:x['native_positive_support']],
    'native_original_q64':q,
    'native_original_K0':a,'native_original_K1':b,
    'native_original_K_protocol':p,
    'native_local_dL_dQ64':gclamp,
    'native_dL_dQ64_unclamped':graw,
    'actual_original_writer_score_events':x['original_nonzero_writer_score_credit']
  }
  cases[key]=row
 expected={(article,reverse,swap,side,wrong) for article in (0,2,3)
    for reverse,swap,side,wrong in product((False,True),repeat=4)}
 need(set(cases)==expected,'complete 24 real original TRAIN inputs x matched target control')
 stats=Counter()
 loss={'correct':0,'wrong':0}
 paired=[]
 for stem in {(k[0],k[1],k[2],k[3]) for k in cases}:
  c=cases[stem+(False,)];w=cases[stem+(True,)]
  for f in ('prefix_sha256','native_original_q64','native_original_K0',
            'native_original_K1','native_original_K_protocol',
            'actual_selected_writer_steps','actual_selected_weights_q15',
            'native_positive_support'):
   need(c[f]==w[f],'original physical forward invariant across target '+f)
  for name,z in (('correct',c),('wrong',w)):
   stats[name+'_cases']+=1
   stats[name+'_native_q_grad_nonzero']+=int(z['native_q64_gradient_nonzero']>0)
   stats[name+'_positive_downhill_actor_direction']+=int(
     z['hypothetical_downhill_actor_gap_increases'])
   stats[name+'_negative_downhill_actor_direction']+=int(
     z['hypothetical_downhill_actor_gap_decreases'])
   stats[name+'_actor_source_positive_support']+=int(z['physical_asked_actor_positive_support'])
   stats[name+'_singleton_support']+=int(z['native_positive_support']==1)
   loss[name]+=z['original_NTP_loss']
  stats['correct_wrong_q_grad_changed']+=int(
    c['native_local_dL_dQ64']!=w['native_local_dL_dQ64'])
  stats['correct_wrong_downhill_sign_reversed']+=int(
    c['downhill_actor_relative_score_direction']*
      w['downhill_actor_relative_score_direction']<0)
  paired.append({'article':stem[0],'reverse':stem[1],
    'swap':stem[2],'side':stem[3],
    'correct_downhill':c['downhill_actor_relative_score_direction'],
    'wrong_downhill':w['downhill_actor_relative_score_direction'],
    'sign_reverses':c['downhill_actor_relative_score_direction']*
      w['downhill_actor_relative_score_direction']<0})
 # Strictly verify physically immutable source key for two actor questions,
 # but different query Q64 is permitted.
 reciprocal=0
 for article,reverse,swap in product((0,2,3),(False,True),(False,True)):
  c0=cases[(article,reverse,swap,0,False)]
  c1=cases[(article,reverse,swap,1,False)]
  for f in ('native_original_K0','native_original_K1','native_original_K_protocol'):
   need(c0[f]==c1[f],'original same factual passage immutable physical K64 '+f)
  reciprocal+=int(c0['hypothetical_downhill_actor_gap_increases']
       and c1['hypothetical_downhill_actor_gap_increases'])
 stats['reciprocal_both_actor_downhill_query_directions']=reciprocal
 return {'topology':topology,'raw_sha256':hashlib.sha256(raw).hexdigest(),
   'records':len(rows),'summary':dict(stats),
   'loss_sum_correct':loss['correct'],'loss_sum_wrong':loss['wrong'],
   'paired_true_wrong':sorted(paired,key=lambda x:(x['article'],x['reverse'],x['swap'],x['side'])),
   'cases':sorted(cases.values(),key=lambda x:(x['article'],x['reverse'],x['swap'],
     x['side'],x['wrong_target'])),
   'source_address_grade_only':True,
   'native_score_gradient_straight_through_not_exact_discrete_Jacobian':True}
if __name__=='__main__':
 need(len(sys.argv)==3,'usage audit.py original-ring1.jsonl original-ring7.jsonl')
 runs={top:audit(p,top) for top,p in zip(('ring1','ring7'),sys.argv[1:])}
 print(json.dumps({'schema':'ar028d/original-native-shift8-actor-query-score-credit/1',
    'status':'PASS','scope':'saved original native BPE BPTT score-gradient trace exact replay; no native model forward/BPTT reexecution or source teacher',
    'runs':runs},indent=2,sort_keys=True))
