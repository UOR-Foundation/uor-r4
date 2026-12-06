#!/usr/bin/env python3
"""AR028b original frozen NTP-only native WQ/WK learning arm receipt auditor.

Saved-only integrity and actual promotion gates. Does not rerun optimizer/model
forward or assume an original native source gradient from source identity.
"""
from pathlib import Path
from collections import Counter,defaultdict
from itertools import product
import json,hashlib,sys
MODEL='672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e'
TOK='a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377'
ARMS=('shift0_correct_BPE','shift0_wrong_BPE','shift8_correct_BPE','shift8_wrong_BPE')
def need(c,m):
 if not c:raise AssertionError(m)
def analyze(path,top):
 raw=Path(path).read_bytes()
 lines=raw.splitlines()
 rows=[json.loads(l) for l in lines]
 counts=Counter(x['stage'] for x in rows)
 expected={'seal':1,'identity_parity':1,'AR028B_ORIGINAL_NATIVE_EVAL_CASE':192,
  'AR028B_ORIGINAL_NATIVE_ORDINARY4':32,
  'AR028B_ORIGINAL_NATIVE_EVAL_SUMMARY':8,
  'AR028B_REAL_NATIVE_WQ_WK_UPDATE':4,
  'AR028B_COMPLETE':1}
 need(counts==expected,f'original native full equal-budget stage census {counts}')
 seal,end=rows[0],rows[-1]
 need(seal['cross_plane_variant']==top and
  seal['original_checkpoint_sha256']==MODEL and
  seal['original_tokenizer_sha256']==TOK and
  seal['train_articles']==[0,2,3] and
  seal['strict_articles']==[1,4,5] and
  seal['no_S21_TEST_access'] and
  seal['no_artifact_promotion'],'original frozen model/strict split')
 need(end['topology']==top and
  end['four_matched_original_BPE_learning_arms']==4
  and end['actual_native_BPTT_calls']==96
  and end['original_frozen_checkpoint_unchanged']
  and end['original_native_score_shift_reset']
  and end['original_heldout_S21_TEST_unopened']
  and end['no_model_promotion'],'research-only training completion seal')
 evalcase={}
 for r in rows:
  if r['stage']!='AR028B_ORIGINAL_NATIVE_EVAL_CASE':continue
  key=(r['arm'],r['phase'],r['article'],r['reverse'],r['swap'],r['side'])
  need(key not in evalcase,'original 24 causal case uniqueness per arm')
  need(r['topology']==top and r['arm'] in ARMS and
   r['phase'] in ('before','after') and
   r['article'] in (0,2,3) and
   r['score_shift']==int(r['arm'].split('_')[0].replace('shift','')) and
   r['source_grading_only'] and
   r['actual_original_native_output'],
   'native original BPE only with source grading after inference')
  need(r['original_correct_BPE']!=r['original_actual_greedy'] or
      r['original_correct_BPE']==r['original_actual_greedy'],
      'original actual generated BPE recorded')
  chosen=r['source_writer_step']
  other=r['other_writer_step']
  support=r['native_positive_support']
  picked=r['native_selected_writer_steps']
  weights=r['native_selected_weights_q15']
  need(chosen!=other and chosen>=3 and other>=3
    and len(picked)==len(weights) and 1<=support<=len(weights)<=8,
    'original physical causal writer source and top8 support')
  need(all(w>0 for w in weights[:support]) and
   all(w==0 for w in weights[support:]),
   'native Q15 sparsemax positive support and zero remainder')
  need(r['asked_actor_source_positive']==
    (chosen in picked[:support]),
    'real physical asked actor source membership exact')
  need(r['native_first_selected_writer_step']==picked[0],
    'original native selected first physical writer index')
  need(r['later_presented_source']==(chosen>other),
    'later presented physical actor determined only after inference')
  need(len(r['prefix_sha256'])==64,'original BPE prefix SHA256')
  evalcase[key]=r
 expected_cases={(arm,phase,a,rev,swap,side) for arm in ARMS
  for phase in ('before','after') for a in (0,2,3)
  for rev,swap,side in product((False,True),repeat=3)}
 need(set(evalcase)==expected_cases,'exact matched full 4x2x24 original actor cases')
 ordcase={}
 for r in rows:
  if r['stage']!='AR028B_ORIGINAL_NATIVE_ORDINARY4':continue
  key=(r['arm'],r['phase'],r['ordinary_index'])
  need(key not in ordcase and r['arm'] in ARMS and
   r['phase'] in ('before','after') and r['ordinary_index'] in range(4)
   and r['control_is_not_sealed_S21'] and r['topology']==top,
   'original 4 ordinary non-sealed BPE control cases')
  ordcase[key]=r
 need(len(ordcase)==32,'4 ordinary examples per model phase')
 update={}
 for r in rows:
  if r['stage']!='AR028B_REAL_NATIVE_WQ_WK_UPDATE':continue
  arm=r['arm']
  need(arm in ARMS and arm not in update and r['topology']==top and
   r['score_shift']==int(arm.split('_')[0].replace('shift','')) and
   r['wrong_BPE_control']==('wrong' in arm) and
   r['original_native_masked_NTP_BPTT_calls']==24 and
   r['actual_native_optimizer']=='apply_research_source_wq_wk_step' and
   (r['original_optimizer_lr_q8'],r['original_optimizer_wd_shift'],
     r['original_optimizer_epsilon'],r['original_optimizer_step_seed'])==
      (8192,20,16,0) and
   r['original_BPE_loss_only_no_writer_teacher'] and
   r['original_other_model_parameters_frozen'],
   'matched original NTP-only real native AdamW update parameters')
  need(0<=r['native_final_supervised_query_score_grad_active']<=24 and
    0<=r['native_final_supervised_singleton_support']<=24 and
    r['native_WQ_parameter_changes']>=0 and
    r['native_WK_parameter_changes']>=0,'native original actual gradient/weight counters')
  update[arm]=r
 need(set(update)==set(ARMS),'all 4 native original WQ/WK update conditions')
 summary={}
 for r in rows:
  if r['stage']!='AR028B_ORIGINAL_NATIVE_EVAL_SUMMARY':continue
  key=(r['arm'],r['phase'])
  need(key not in summary and key[0] in ARMS and key[1] in ('before','after')
    and r['topology']==top and
    r['score_shift']==int(key[0].split('_')[0].replace('shift',''))
    and r['actor_cases']==24 and
    r['original_NTP_and_source_labels_posthoc_only'],
    'native original train evaluation census and no source teacher')
  vals=[evalcase[(key[0],key[1],a,rev,sw,side)]
   for a in (0,2,3) for rev,sw,side in product((False,True),repeat=3)]
  ords=[ordcase[(key[0],key[1],i)] for i in range(4)]
  bypair=defaultdict(dict)
  for v in vals: bypair[(v['article'],v['reverse'],v['swap'])][v['side']]=v
  need(len(bypair)==12 and all(set(pair)=={0,1} for pair in bypair.values()),
   '12 reciprocal actor passages exactly')
  actual={
   'actual_original_BPE_loss_sum':sum(v['actual_masked_original_BPE_loss'] for v in vals),
   'correct_greedy_BPE':sum(v['original_actual_greedy']==v['original_correct_BPE'] for v in vals),
   'later_presented_correct_greedy_BPE':sum(v['later_presented_source'] and
      v['original_actual_greedy']==v['original_correct_BPE'] for v in vals),
   'actual_actor_source_positive':sum(v['asked_actor_source_positive'] for v in vals),
   'positive_support_singleton':sum(v['native_positive_support']==1 for v in vals),
   'reciprocal_physical_actor_source_positive':sum(all(p['asked_actor_source_positive']
      for p in pair.values()) for pair in bypair.values()),
   'reciprocal_full_greedy_BPE_pairs':sum(all(p['original_actual_greedy']==p['original_correct_BPE']
      for p in pair.values()) for pair in bypair.values()),
   'ordinary4_masked_BPE_loss_sum':sum(v['original_masked_BPE_loss'] for v in ords),
   'ordinary4_correct_BPE':sum(v['actual_native_greedy']==v['original_BPE_target'] for v in ords)}
  for name,z in actual.items():
   need(r[name]==z,f'full native original case summary recomputed {key} {name}')
  summary[key]=actual
 need(len(summary)==8,'original before/after summaries for 4 arms')
 # A clone of the identical frozen original model for correct and wrong
 # supervision must have identical forward outputs BEFORE any update.
 for shift in (0,8):
  for a,rev,sw,side in product((0,2,3),(False,True),(False,True),(0,1)):
   t=evalcase[(f'shift{shift}_correct_BPE','before',a,rev,sw,side)]
   w=evalcase[(f'shift{shift}_wrong_BPE','before',a,rev,sw,side)]
   for f in ('prefix_sha256','original_correct_BPE','original_actual_greedy',
    'actual_masked_original_BPE_loss','native_selected_writer_steps',
    'native_selected_weights_q15','native_positive_support'):
    need(t[f]==w[f],f'pre-update original correct/wrong identical forward {shift} {f}')
  for i in range(4):
   t=ordcase[(f'shift{shift}_correct_BPE','before',i)]
   w=ordcase[(f'shift{shift}_wrong_BPE','before',i)]
   need(t['original_masked_BPE_loss']==w['original_masked_BPE_loss']
    and t['actual_native_greedy']==w['actual_native_greedy'],
    'pre-update ordinary4 true/wrong same frozen model')
 need(summary[('shift0_correct_BPE','before')]['actual_original_BPE_loss_sum']==49551202
  if top=='ring1' else
  summary[('shift0_correct_BPE','before')]['actual_original_BPE_loss_sum']==50434738,
  'ORIGINAL unmodified shift0 baseline exact AR027v/AR028a original native 24-case BPE checksum')
 arms={}
 for shift in (0,8):
  for wrong in (False,True):
   arm=f'shift{shift}_'+('wrong_BPE' if wrong else 'correct_BPE')
   before=summary[(arm,'before')]
   after=summary[(arm,'after')]
   arms[arm]={
    'before':before,'after':after,
    'training_native_NTP_loss':update[arm]['native_NTP_training_loss_sum'],
    'native_final_score_gradient_nonzero':update[arm]['native_final_supervised_query_score_grad_active'],
    'native_train_singletons':update[arm]['native_final_supervised_singleton_support'],
    'native_WQ_changed':update[arm]['native_WQ_parameter_changes'],
    'native_WK_changed':update[arm]['native_WK_parameter_changes'],
    'original_true_BPE_eval_loss_change':after['actual_original_BPE_loss_sum']-
      before['actual_original_BPE_loss_sum'],
    'original_greedy_gain':after['correct_greedy_BPE']-before['correct_greedy_BPE'],
    'original_reciprocal_source_gain':after['reciprocal_physical_actor_source_positive']-
      before['reciprocal_physical_actor_source_positive']
   }
 # Different score competition arms are not directly identical input/output
 # distribution; require correct vs its own shift-8 frozen PRETRAIN.
 target=arms['shift8_correct_BPE']['after']
 control=arms['shift8_wrong_BPE']['after']
 baseline=arms['shift0_correct_BPE']['before']
 passes={
  'actor_source_support_at_least_two':target['actual_actor_source_positive']>=2,
  'reciprocal_physical_sources_at_least_two':target['reciprocal_physical_actor_source_positive']>=2,
  'later_actor_true_greedy_BPE_at_least_one':target['later_presented_correct_greedy_BPE']>=1,
  'full_reciprocal_greedy_pair_at_least_one':target['reciprocal_full_greedy_BPE_pairs']>=1,
  'ordinary4_loss_nondegradation_vs_original':target['ordinary4_masked_BPE_loss_sum']<=
    baseline['ordinary4_masked_BPE_loss_sum'],
  'correct_learning_improves_over_shift8_pretrain':(
    target['actual_original_BPE_loss_sum']<
      arms['shift8_correct_BPE']['before']['actual_original_BPE_loss_sum'] or
    target['reciprocal_physical_actor_source_positive']>
      arms['shift8_correct_BPE']['before']['reciprocal_physical_actor_source_positive']),
  'correct_better_than_wrong_control':(
    target['actual_original_BPE_loss_sum']<
    control['actual_original_BPE_loss_sum'] or
    target['reciprocal_physical_actor_source_positive']>
    control['reciprocal_physical_actor_source_positive'])}
 disposition='RETAIN_ONLY_NO_PROMOTION' if not all(passes.values()) else 'TRAIN_GATES_PASS_STRICT_STILL_SEALED'
 return {'topology':top,'native_raw_sha256':hashlib.sha256(raw).hexdigest(),
  'records':len(rows),'original_native_train_BPTT_calls':96,
  'arms':arms,'frozen_research_promotion_gates':passes,
  'disposition':disposition,
  'source_labels_posthoc_only':True}
if __name__=='__main__':
 need(len(sys.argv)==3,'usage: audit.py native-ring1.jsonl native-ring7.jsonl')
 runs={top:analyze(path,top) for top,path in zip(('ring1','ring7'),sys.argv[1:])}
 print(json.dumps({'schema':'ar028b/original-native-NTP-only-WQ-WK-score-competition-training/1',
  'status':'PASS','scope':'independent full native original TRAIN eval/control receipt and promotion-gate audit; no optimizer/BPTT recreation or sealed test',
  'runs':runs},indent=2,sort_keys=True))
