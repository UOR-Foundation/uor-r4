#!/usr/bin/env python3
"""Independent AR028c posthoc native physical actor TOP1 vs positive support audit.

Uses frozen actual original AR028b correct/wrong next-BPE WQ/WK training and
AR028a original full 64D NTP query adjoint original native source receipts.
No native model training, no source address teacher or new runtime.
"""
from collections import Counter,defaultdict
from itertools import product
from pathlib import Path
import hashlib,json,sys
MODEL='672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e'
TOK='a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377'
ARMS=('shift0_correct_BPE','shift0_wrong_BPE','shift8_correct_BPE','shift8_wrong_BPE')
def need(x,m):
 if not x:raise AssertionError(m)
def digest(p):return hashlib.sha256(Path(p).read_bytes()).hexdigest()
def qdot(a,b):
 need(len(a)==len(b)==64,'original full Q64/K64')
 return sum(int(x)*int(y) for x,y in zip(a,b))
def load(path,top):
 rows=[json.loads(l) for l in Path(path).read_bytes().splitlines()]
 expect={'seal':1,'identity_parity':1,'AR028B_ORIGINAL_NATIVE_EVAL_CASE':192,
   'AR028B_ORIGINAL_NATIVE_ORDINARY4':32,
   'AR028B_ORIGINAL_NATIVE_EVAL_SUMMARY':8,
   'AR028B_REAL_NATIVE_WQ_WK_UPDATE':4,'AR028B_COMPLETE':1}
 need(Counter(x['stage'] for x in rows)==expect,'original native ring 239 record census')
 seal=rows[0];last=rows[-1]
 need(seal['cross_plane_variant']==top and
   seal['original_checkpoint_sha256']==MODEL and
   seal['original_tokenizer_sha256']==TOK and
   seal['train_articles']==[0,2,3] and seal['strict_articles']==[1,4,5] and
   seal['no_S21_TEST_access'] and seal['no_artifact_promotion'],
   'original frozen training-only protocol')
 need(last['topology']==top and
   last['four_matched_original_BPE_learning_arms']==4 and
   last['actual_native_BPTT_calls']==96 and
   last['original_frozen_checkpoint_unchanged'] and
   last['original_native_score_shift_reset'] and
   last['original_heldout_S21_TEST_unopened'] and
   last['no_model_promotion'],'original native no-promotion result')
 cases={}
 for r in rows:
  if r['stage']!='AR028B_ORIGINAL_NATIVE_EVAL_CASE':continue
  key=(r['arm'],r['phase'],r['article'],r['reverse'],r['swap'],r['side'])
  need(key not in cases and
    r['arm'] in ARMS and r['phase'] in ('before','after') and
    r['topology']==top and r['article'] in (0,2,3) and
    r['score_shift']==int(r['arm'].split('_')[0][5:]) and
    r['source_grading_only'] and r['actual_original_native_output'],
    'original native source grading never used for training')
  source=r['source_writer_step']
  alternate=r['other_writer_step']
  top1=r['native_first_selected_writer_step']
  positions=r['native_selected_writer_steps']
  weights=r['native_selected_weights_q15']
  n=r['native_positive_support']
  need(source!=alternate and len(positions)==len(weights) and
   1<=n<=len(weights)<=8 and
   top1==positions[0] and
   all(w>0 for w in weights[:n]) and
   all(w==0 for w in weights[n:]) and
   r['asked_actor_source_positive']==(source in positions[:n]),
   'positive physical source support, Q15 and TOP1 exact replay')
  need(r['later_presented_source']==(source>alternate) and
   len(r['prefix_sha256'])==64,
   'original writer physical chronology and prompt identity')
  cases[key]={
   'topology':top,'arm':r['arm'],'phase':r['phase'],
   'article':r['article'],'reverse':r['reverse'],'swap':r['swap'],
   'side':r['side'],'prefix_sha256':r['prefix_sha256'],
   'source_writer_step':source,'other_writer_step':alternate,
   'asked_actor_top1':source==top1,
   'other_actor_top1':alternate==top1,
   'neither_actor_top1':top1 not in (source,alternate),
   'both_actor_keys_positive':source in positions[:n] and
     alternate in positions[:n],
   'asked_actor_positive':r['asked_actor_source_positive'],
   'native_positive_support':n,
   'correct_greedy':r['original_actual_greedy']==r['original_correct_BPE'],
   'later_presented':r['later_presented_source'],
   'original_loss':r['actual_masked_original_BPE_loss'],
   'native_first_selected_writer_step':top1,
   'actual_native_greedy_BPE':r['original_actual_greedy'],
   'original_true_BPE':r['original_correct_BPE']
  }
 expected={(arm,phase,a,rev,sw,side) for arm in ARMS
     for phase in ('before','after') for a in (0,2,3)
     for rev,sw,side in product((False,True),repeat=3)}
 need(set(cases)==expected,'full 4 matched arms x 2 phases x 24 native questions')
 summaries={}
 for arm in ARMS:
  for phase in ('before','after'):
   values=[cases[(arm,phase,a,rev,sw,side)] for a in (0,2,3)
      for rev,sw,side in product((False,True),repeat=3)]
   paired=defaultdict(dict)
   for v in values:
    paired[(v['article'],v['reverse'],v['swap'])][v['side']]=v
   need(len(paired)==12 and all(set(x)=={0,1} for x in paired.values()),
    '12 original same-passage actor question pairs')
   summaries[f'{arm}/{phase}']={
    'n':24,
    'asked_actor_positive':sum(x['asked_actor_positive'] for x in values),
    'both_actor_keys_positive':sum(x['both_actor_keys_positive'] for x in values),
    'asked_actor_TOP1':sum(x['asked_actor_top1'] for x in values),
    'other_actor_TOP1':sum(x['other_actor_top1'] for x in values),
    'neither_actor_TOP1':sum(x['neither_actor_top1'] for x in values),
    'reciprocal_positive_support_pairs':sum(
      all(r['asked_actor_positive'] for r in pair.values()) for pair in paired.values()),
    'reciprocal_TOP1_pairs':sum(
      all(r['asked_actor_top1'] for r in pair.values()) for pair in paired.values()),
    'native_greedy_correct':sum(x['correct_greedy'] for x in values),
    'later_actor_greedy_correct':sum(x['correct_greedy'] and x['later_presented'] for x in values),
    'reciprocal_generated_correct_pairs':sum(
      all(r['correct_greedy'] for r in pair.values()) for pair in paired.values()),
    'original_next_BPE_loss_sum':sum(x['original_loss'] for x in values)
   }
 for shift in (0,8):
  for a,rev,sw,side in product((0,2,3),(False,True),(False,True),(0,1)):
   t=cases[(f'shift{shift}_correct_BPE','before',a,rev,sw,side)]
   w=cases[(f'shift{shift}_wrong_BPE','before',a,rev,sw,side)]
   for k in ('prefix_sha256','source_writer_step','other_writer_step',
             'native_first_selected_writer_step','original_loss','actual_native_greedy_BPE'):
    need(t[k]==w[k],f'original correct/wrong same-input baseline parity {k}')
 # Verify real training receipt census and original next-BPE optimizer.
 updates={}
 for r in rows:
  if r['stage']!='AR028B_REAL_NATIVE_WQ_WK_UPDATE':continue
  need(r['arm'] in ARMS and r['arm'] not in updates and
    r['original_native_masked_NTP_BPTT_calls']==24 and
    r['actual_native_optimizer']=='apply_research_source_wq_wk_step' and
    r['original_BPE_loss_only_no_writer_teacher'] and
    r['original_other_model_parameters_frozen'] and
    (r['original_optimizer_lr_q8'],r['original_optimizer_wd_shift'],
    r['original_optimizer_epsilon'],r['original_optimizer_step_seed'])==
    (8192,20,16,0),'original native exact equal training budget')
  updates[r['arm']]={
    'active_final_query_score_gradients':r['native_final_supervised_query_score_grad_active'],
    'native_parameter_updates_WQ':r['native_WQ_parameter_changes'],
    'native_parameter_updates_WK':r['native_WK_parameter_changes']}
 need(set(updates)==set(ARMS),'all true/wrong original BPE WQ/WK learning arms')
 # Ordinary original last-token BPE controls, posthoc only.
 ordinary={}
 for r in rows:
  if r['stage']!='AR028B_ORIGINAL_NATIVE_ORDINARY4':continue
  key=(r['arm'],r['phase'],r['ordinary_index'])
  need(key not in ordinary and r['ordinary_index'] in range(4)
   and r['control_is_not_sealed_S21'] and r['topology']==top,
   'original four ordinary controls, not sealed S21')
  ordinary[key]=r
 need(len(ordinary)==32,'ordinary4 full matched original 4x2 x4')
 ordinary_loss={}
 for arm in ARMS:
  for phase in ('before','after'):
   ordinary_loss[f'{arm}/{phase}']=sum(ordinary[arm,phase,i]['original_masked_BPE_loss']
     for i in range(4))
 baseline=summaries['shift0_correct_BPE/before']
 need(baseline['original_next_BPE_loss_sum']==
    (49551202 if top=='ring1' else 50434738),
   'original frozen model exact NTP baseline from prior native AR027v/028a')
 t=summaries['shift8_correct_BPE/after']
 w=summaries['shift8_wrong_BPE/after']
 b=summaries['shift8_correct_BPE/before']
 gates={
  'correct_target_reciprocal_TOP1_at_least_two':t['reciprocal_TOP1_pairs']>=2,
  'later_presented_actor_greedy_at_least_one':t['later_actor_greedy_correct']>=1,
  'complete_reciprocal_greedy_at_least_one':t['reciprocal_generated_correct_pairs']>=1,
  'ordinary4_nondegradation_vs_original':
     ordinary_loss['shift8_correct_BPE/after']<=ordinary_loss['shift0_correct_BPE/before'],
  'true_BPE_beats_wrong_BPE_on_reciprocal_TOP1_or_greedy':
      t['reciprocal_TOP1_pairs']>w['reciprocal_TOP1_pairs']
      or t['native_greedy_correct']>w['native_greedy_correct']
 }
 return {
  'topology':top,'AR028b_original_native_sha256':digest(path),
  'original_native_training_backward_passes':96,
  'source_ranking_summaries':summaries,
  'original_ordinary4_loss':ordinary_loss,
  'original_optimizer_evidence':updates,
  'hard_promotion_gates':gates,
  'disposition':'KILL_RETAIN_ONLY_NO_PROMOTION' if not all(gates.values())
    else 'TRAIN_ONLY_TOP1_GATES_PASS_NOT_YET_PROMOTABLE',
  'case_level_actor_rank':list(cases.values())
 }
def original_query_gradient(path,top):
 rows=[json.loads(l) for l in Path(path).read_bytes().splitlines()]
 need(Counter(r['stage'] for r in rows)=={
  'seal':1,'identity_parity':1,'AR028A_ORIGINAL_NATIVE_QUERY_CREDIT':48,
  'AR028A_ORIGINAL_NATIVE_QUERY_CREDIT_COMPLETE':1},
  'original actual native frozen Q64 BPTT trace census')
 seal,end=rows[0],rows[-1]
 need(seal['original_checkpoint_sha256']==MODEL and
  seal['original_tokenizer_sha256']==TOK and
  seal['cross_plane_variant']==top and
  seal['train_articles']==[0,2,3] and seal['strict_articles']==[1,4,5]
  and seal['no_S21_TEST_access'] and
  end['original_checkpoint_unchanged'] and end['no_model_promotion']
  and end['S21_TEST_unopened'],'actual original NTP gradient model sealed')
 controls={}
 for r in rows:
  if r['stage']!='AR028A_ORIGINAL_NATIVE_QUERY_CREDIT':continue
  key=(r['article'],r['reverse'],r['swap'],r['side'],r['wrong_target_control'])
  need(key not in controls and r['posthoc_writer_identity_only'] and
      r['native_original_next_BPE_BPTT'] and
      r['original_native_inference_unchanged'],
      'actual original loss gradient and no gold index supervision')
  d=[a-b for a,b in zip(
      r['actor0_key64'] if r['side']==0 else r['actor1_key64'],
      r['actor1_key64'] if r['side']==0 else r['actor0_key64'])]
  g=r['native_original_dq_clamped64']
  need(len(d)==len(g)==64,'original full Q/K actor contrast')
  down=-sum(int(x)*int(y) for x,y in zip(g,d))
  controls[key]=down
 need(len(controls)==48,'matched original true/wrong BPE query gradients')
 flip=0
 actual_nonzero=0
 for a,rev,sw,side in product((0,2,3),(False,True),(False,True),(0,1)):
  c=controls[(a,rev,sw,side,False)]
  w=controls[(a,rev,sw,side,True)]
  flip+=int(c*w<0)
  actual_nonzero+=int(c!=0)
 return {'original_query_score_gradient_source_sha256':digest(path),
    'original_correct_target_downhill_nonzero':actual_nonzero,
    'correct_vs_wrong_target_actor_gradient_sign_reversals':flip,
    'scope':'original frozen shift0 only, not trained AR028b or shift8 gradients'}
if __name__=='__main__':
 need(len(sys.argv)==5,
    'usage: audit.py AR028b-native-ring1 AR028b-native-ring7 AR028a-native-ring1 AR028a-native-ring7')
 runs={}
 for i,top in enumerate(('ring1','ring7')):
  r=load(sys.argv[1+i],top)
  r['original_frozen_query_gradient_control']=original_query_gradient(sys.argv[3+i],top)
  runs[top]=r
 print(json.dumps({'schema':'ar028c/original-native-query-conditioned-actor-top1-audit/1',
  'status':'PASS','scope':'saved original native actual source TOP1 ranking vs mere positive support and matched correct/wrong BPE trained controls; no new model forward/BPTT',
  'runs':runs},indent=2,sort_keys=True))
