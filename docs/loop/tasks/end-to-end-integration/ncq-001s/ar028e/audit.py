#!/usr/bin/env python3
"""AR028e saved-only original native WQ/WK LR sweep and strict TRAIN gate audit.

Independently recompute actual physical native first selected writer, real BPE,
posthoc Q/K actor margin constraints, 24 TRAIN cases and 4 ordinary controls per
phase, original wrong-target vs correct-target learning parity and optimizer
budgets. Does not rerun model optimizer/native BPTT or access sealed S21 TEST.
"""
from pathlib import Path
from collections import Counter,defaultdict
from itertools import product
import hashlib,json,sys
MODEL='672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e'
TOK='a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377'
LRS=(512,2048,8192)
ARMS=tuple(f'shift8_lr{lr}_{target}_BPE' for lr in LRS for target in ('correct','wrong'))
def check(p,msg):
 if not p:raise AssertionError(msg)
def digest(p):return hashlib.sha256(Path(p).read_bytes()).hexdigest()
def audit(path,top):
 raw=Path(path).read_bytes()
 rows=[json.loads(x) for x in raw.splitlines()]
 stage=Counter(x['stage'] for x in rows)
 expected={'seal':1,'identity_parity':1,
  'AR028E_ORIGINAL_NATIVE_EVAL_CASE':6*2*24,
  'AR028E_ORIGINAL_NATIVE_ORDINARY4':6*2*4,
  'AR028E_ORIGINAL_NATIVE_EVAL_SUMMARY':6*2,
  'AR028E_REAL_NATIVE_WQ_WK_UPDATE':6,
  'AR028E_COMPLETE':1,'AR028E_FROZEN_RESEARCH_ONLY':1}
 check(stage==expected,'full original native six-arm per-stage census '+str(stage))
 seal,last,complete=rows[0],rows[-1],rows[-2]
 check(seal['cross_plane_variant']==top and seal['original_checkpoint_sha256']==MODEL
  and seal['original_tokenizer_sha256']==TOK and seal['train_articles']==[0,2,3]
  and seal['strict_articles']==[1,4,5] and seal['no_S21_TEST_access']
  and seal['no_artifact_promotion'] and
  seal['physical_source_addresses_used_only_for_posthoc_grading'],
  'original pinned UORBFY04 train-only sealed S21')
 check(complete['topology']==top and
  complete['matched_original_BPE_learning_arms']==6 and
  complete['actual_native_BPTT_calls']==144 and
  complete['original_frozen_checkpoint_unchanged'] and
  complete['original_native_score_shift_reset'] and
  complete['original_heldout_S21_TEST_unopened'] and
  complete['no_model_promotion'],'native final six-arm experimental completion')
 check(last['topology']==top and last['original_model_bytes_unchanged'] and
    last['S21_TEST_unopened'] and last['no_checkpoint_promotion'],
    'original frozen model unmodified')
 cases={}
 for r in rows:
  if r['stage']!='AR028E_ORIGINAL_NATIVE_EVAL_CASE':continue
  key=(r['arm'],r['phase'],r['article'],r['reverse'],r['swap'],r['side'])
  check(key not in cases and r['arm'] in ARMS and
    r['phase'] in ('before','after') and r['article'] in (0,2,3)
    and r['score_shift']==8 and r['source_grading_only'] and
    r['actual_original_native_output'] and r['topology']==top,
    'original TRAIN actor/source case unique and labels posthoc only')
  chosen=r['source_writer_step'];other=r['other_writer_step']
  selected=r['native_selected_writer_steps'];weights=r['native_selected_weights_q15']
  n=r['native_positive_support']
  check(chosen!=other and
    len(selected)==len(weights) and 1<=n<=len(weights)<=8 and
    all(v>0 for v in weights[:n]) and all(v==0 for v in weights[n:]),
    'original Q15 sparsemax real positive support')
  check(r['native_first_selected_writer_step']==selected[0] and
    r['native_requested_actor_top1']==(selected[0]==chosen) and
    r['native_other_actor_top1']==(selected[0]==other) and
    r['asked_actor_source_positive']==(chosen in selected[:n]) and
    r['later_presented_source']==(chosen>other) and
    len(r['prefix_sha256'])==64,
    'true physical actor source TOP1 and support independently matched')
  check(isinstance(r['original_actor_minus_other_raw_Q18_score_margin'],int)
     and isinstance(r['actual_actor_minus_other_shift8_competition_margin'],int)
     and isinstance(r['original_actor_minus_protocol_raw_Q18_score_margin'],int)
     and isinstance(r['actual_actor_minus_protocol_shift8_competition_margin'],int),
     'actual native raw and shift8 source score margins present')
  cases[key]=r
 check(set(cases)=={(arm,phase,article,rev,swap,side) for arm in ARMS
   for phase in ('before','after') for article in (0,2,3)
   for rev,swap,side in product((False,True),repeat=3)},
   'all six native arms, both phases, 24 original TRAIN actor prompts')
 ordinary={}
 for r in rows:
  if r['stage']!='AR028E_ORIGINAL_NATIVE_ORDINARY4':continue
  k=(r['arm'],r['phase'],r['ordinary_index'])
  check(k not in ordinary and r['arm'] in ARMS and
   r['phase'] in ('before','after') and r['ordinary_index'] in range(4)
   and r['score_shift']==8 and r['control_is_not_sealed_S21'],
   'actual ordinary4 original last-BPE sentinel')
  ordinary[k]=r
 check(len(ordinary)==48,'all 6 arms 2 phases 4 ordinary cases')
 updates={}
 for r in rows:
  if r['stage']!='AR028E_REAL_NATIVE_WQ_WK_UPDATE':continue
  arm=r['arm'];lr=int(arm.split('_')[1].removeprefix('lr'))
  check(arm in ARMS and arm not in updates and
    r['topology']==top and r['score_shift']==8 and
    r['wrong_BPE_control']==arm.endswith('wrong_BPE') and
    r['original_native_masked_NTP_BPTT_calls']==24 and
    r['actual_native_optimizer']=='apply_research_source_wq_wk_step' and
    r['original_optimizer_lr_q8']==lr and
    r['original_optimizer_wd_shift']==20 and
    r['original_optimizer_epsilon']==16 and
    r['original_optimizer_step_seed']==0 and
    r['original_BPE_loss_only_no_writer_teacher'] and
    r['original_other_model_parameters_frozen'],
    'native original WQ/WK optimizer exact equal work per rate')
  check(0<=r['native_final_supervised_query_score_grad_active']<=24,
    'real original query score gradient support')
  updates[arm]=r
 check(set(updates)==set(ARMS),'all matched WQ/WK native training updates')
 for lr in LRS:
  for article,rev,sw,side in product((0,2,3),(False,True),(False,True),(0,1)):
   a=cases[(f'shift8_lr{lr}_correct_BPE','before',article,rev,sw,side)]
   b=cases[(f'shift8_lr{lr}_wrong_BPE','before',article,rev,sw,side)]
   for f in ('prefix_sha256','original_correct_BPE','original_actual_greedy',
     'actual_masked_original_BPE_loss','native_selected_writer_steps',
     'native_selected_weights_q15','original_actor_minus_other_raw_Q18_score_margin',
     'actual_actor_minus_other_shift8_competition_margin'):
    check(a[f]==b[f],f'correct/wrong original frozen model identical before update {f}')
 summary={}
 for arm in ARMS:
  for phase in ('before','after'):
   xs=[cases[(arm,phase,a,rev,sw,side)] for a in (0,2,3)
     for rev,sw,side in product((False,True),repeat=3)]
   paired=defaultdict(dict)
   for x in xs:paired[(x['article'],x['reverse'],x['swap'])][x['side']]=x
   check(len(paired)==12 and all(set(p)=={0,1} for p in paired.values()),
    '12 original reciprocal passages per arm')
   real={
    'actor_cases':24,
    'actual_original_BPE_loss_sum':sum(x['actual_masked_original_BPE_loss'] for x in xs),
    'correct_greedy_BPE':sum(x['original_actual_greedy']==x['original_correct_BPE'] for x in xs),
    'later_presented_correct_greedy_BPE':sum(x['later_presented_source'] and
       x['original_actual_greedy']==x['original_correct_BPE'] for x in xs),
    'actual_actor_source_positive':sum(x['asked_actor_source_positive'] for x in xs),
    'actual_actor_top1':sum(x['native_requested_actor_top1'] for x in xs),
    'actual_other_actor_top1':sum(x['native_other_actor_top1'] for x in xs),
    'positive_support_singleton':sum(x['native_positive_support']==1 for x in xs),
    'reciprocal_physical_actor_source_positive':sum(all(v['asked_actor_source_positive']
       for v in pair.values()) for pair in paired.values()),
    'reciprocal_actual_actor_top1':sum(all(v['native_requested_actor_top1']
       for v in pair.values()) for pair in paired.values()),
    'reciprocal_full_greedy_BPE_pairs':sum(all(v['original_actual_greedy']==v['original_correct_BPE']
       for v in pair.values()) for pair in paired.values()),
    'ordinary4_masked_BPE_loss_sum':sum(ordinary[(arm,phase,i)]['original_masked_BPE_loss']
       for i in range(4)),
    'ordinary4_correct_BPE':sum(
       ordinary[(arm,phase,i)]['actual_native_greedy']==
       ordinary[(arm,phase,i)]['original_BPE_target'] for i in range(4))}
   ev=next(r for r in rows if r['stage']=='AR028E_ORIGINAL_NATIVE_EVAL_SUMMARY'
          and r['arm']==arm and r['phase']==phase)
   for key,value in real.items():
    check(ev[key]==value,'exact original native summary full case-level reconciliation '+key)
   summary[f'{arm}/{phase}']=real
 # Frozen native AR028b SHIFT8 pretrain baseline must be EXACT.
 for lr in LRS:
  b=summary[f'shift8_lr{lr}_correct_BPE/before']
  check(b['actual_original_BPE_loss_sum']==
    (45110765 if top=='ring1' else 46063347) and
    b['actual_actor_source_positive']==(17 if top=='ring1' else 14) and
    b['reciprocal_physical_actor_source_positive']==(5 if top=='ring1' else 2),
    'exact original AR028b frozen shift8 pretrain baseline reproduced')
 control_ordinary=(5223808 if top=='ring1' else 5226209)
 arms={}
 for lr in LRS:
  a=f'shift8_lr{lr}_correct_BPE';b=f'shift8_lr{lr}_wrong_BPE'
  x=summary[f'{a}/after'];y=summary[f'{b}/after']
  gate={
   'reciprocal_actual_TOP1_at_least_two':x['reciprocal_actual_actor_top1']>=2,
   'later_presented_correct_greedy_at_least_one':x['later_presented_correct_greedy_BPE']>=1,
   'full_generated_reciprocal_pair_at_least_one':x['reciprocal_full_greedy_BPE_pairs']>=1,
   'ordinary4_loss_nondegradation_original':x['ordinary4_masked_BPE_loss_sum']<=control_ordinary,
   'true_better_than_wrong_at_same_rate':(
       x['reciprocal_actual_actor_top1']>y['reciprocal_actual_actor_top1']
       or x['correct_greedy_BPE']>y['correct_greedy_BPE'])}
  arms[str(lr)]={
    'correct_BPE_training':updates[a],
    'wrong_BPE_training':updates[b],
    'before':summary[f'{a}/before'],'after_correct':x,
    'after_wrong':y,'hard_promotion_gates':gate,
    'disposition':'RETAIN_ONLY_NO_PROMOTION' if not all(gate.values())
      else 'TRAIN_GATES_PASS_STRICT_STILL_SEALED',
    'actor_score_margin_true_training_after':[
       {'article':q['article'],'reverse':q['reverse'],'swap':q['swap'],'side':q['side'],
        'physical_asked_actor_TOP1':q['native_requested_actor_top1'],
        'raw_actor_minus_other_margin_Q18':q['original_actor_minus_other_raw_Q18_score_margin'],
        'actual_shift8_actor_minus_other_margin':q['actual_actor_minus_other_shift8_competition_margin'],
        'actual_shift8_actor_minus_protocol_margin':q['actual_actor_minus_protocol_shift8_competition_margin']}
       for q in [cases[(a,'after',art,rev,sw,side)] for art in (0,2,3)
        for rev,sw,side in product((False,True),repeat=3)]]
   }
 return {'topology':top,'native_original_receipt_sha256':digest(path),
   'records':len(rows),'native_actual_BPTT_calls':144,'arms':arms,
   'no_source_index_in_gradient_training':True,
   'all_strict_training_gates_unopened':True}
if __name__=='__main__':
 check(len(sys.argv)==3,'usage audit.py ring1-original.jsonl ring7-original.jsonl')
 result={t:audit(p,t) for t,p in zip(('ring1','ring7'),sys.argv[1:])}
 print(json.dumps({'schema':'ar028e/original-native-shift8-LR-WQWK-actor-ranking/1',
  'status':'PASS','scope':'independent saved-only original native 24x6 BPE learning/eval/source TOP1 and ordinary4 audit, not independent optimizer/BPTT replay',
  'runs':result},indent=2,sort_keys=True))
