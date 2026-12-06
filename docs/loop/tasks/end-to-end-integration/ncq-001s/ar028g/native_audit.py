#!/usr/bin/env python3
"""AR028g original native frozen-gradient paired AdamW grouping audit.

Verify authentic original AR028f 48 BPTT gradient source records, exact
11,264D one-step batch parity, source-agnostic query pairing, original actual
native before/after causal writer TOP1, reciprocal actor source and generated
BPE, 4 ordinary-text controls, and saved native AdamW update step budgets.
The auditor does not independently run native optimizer or model forward.
"""
from collections import Counter,defaultdict
from pathlib import Path
from itertools import product
import hashlib,json,struct,sys,statistics
MODEL='672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e'
TOK='a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377'
ARMS=('full_1_native_step_correct_BPE','paired_12_native_steps_correct_BPE',
      'full_1_native_step_wrong_BPE','paired_12_native_steps_wrong_BPE')
def need(cond,why):
 if not cond:raise AssertionError(why)
def digest(p):return hashlib.sha256(Path(p).read_bytes()).hexdigest()
def sha_i64(x):
 return hashlib.sha256(b''.join(struct.pack('<q',int(v)) for v in x)).hexdigest()
def sumvec(vecs):
 out=[0]*len(vecs[0])
 for row in vecs:
  need(len(row)==len(out),'original parameter gradient vector dimensions')
  for i,v in enumerate(row):out[i]+=v
 return out
def audit(original_path,probe_path,topology):
 old=[json.loads(l) for l in Path(original_path).read_bytes().splitlines()]
 raw=Path(probe_path).read_bytes()
 rows=[json.loads(l) for l in raw.splitlines()]
 expected={
  'seal':1,'identity_parity':1,
  'AR028G_ORIGINAL_NATIVE_EVAL_CASE':192,
  'AR028G_ORIGINAL_NATIVE_ORDINARY4':32,
  'AR028G_ORIGINAL_NATIVE_EVAL_SUMMARY':8,
  'AR028G_ACTUAL_NATIVE_ORIGINAL_ADAMW':4,
  'AR028G_FULL_BATCH_EXACT_ORIGINAL_PARITY':2,
  'AR028G_FROZEN_NATIVE_COMPLETE':1}
 need(Counter(r['stage'] for r in rows)==expected,'full original native paired experiment record census')
 seal=rows[0];last=rows[-1]
 need(seal['original_checkpoint_sha256']==MODEL and
  seal['original_tokenizer_sha256']==TOK and
  seal['cross_plane_variant']==topology and
  seal['train_articles']==[0,2,3] and seal['strict_articles']==[1,4,5]
  and seal['no_S21_TEST_access'] and seal['no_artifact_promotion'],
  'original frozen UORBFY04 ByteBPE and sealed train split')
 need(last['topology']==topology and last['score_shift_research_reset'] and
  last['original_checkpoint_unchanged'] and last['S21_TEST_unopened'] and
  last['no_model_promotion'] and
  last['native_optimizer_steps_correct_wrong']==[1,12,1,12] and
  last['real_original_BPTT_cases_reused_from_AR028f']==48,
  'frozen native shift reset, no model promotion, exact source BPTT count')
 original={}
 full={}
 previous={}
 for x in old:
  stage=x['stage']
  if stage=='AR028F_PER_CASE_REAL_NATIVE_PARAM_GRAD':
   need(x['topology']==topology and x['native_real_BPE_only']
    and x['physical_writer_label_NOT_used_in_gradient'],
    'no known source oracle in genuine original BPE BPTT')
   wrong=x['arm'].endswith('wrong_BPE')
   k=(x['article'],x['reverse'],x['swap'],x['side'],wrong)
   need(k not in original and x['article'] in (0,2,3) and
     len(x['WQ_param_gradient_i64'])==11264 and
     len(x['WK_param_gradient_i64'])==11264,
     'complete original source gradient shapes/labels')
   original[k]=x
  elif stage=='AR028F_REAL_NATIVE_PARAM_UPDATE_VECTORS':
   full[x['arm'].endswith('wrong_BPE')]=x
  elif stage=='AR028F_ORIGINAL_NATIVE_EVAL_CASE':
   previous[(x['arm'],x['phase'],x['article'],x['reverse'],x['swap'],x['side'])]=x
 need(len(original)==48 and len(full)==2,'frozen actual 24 correct and wrong original BPTT')
 parity={}
 for x in rows:
  if x['stage']!='AR028G_FULL_BATCH_EXACT_ORIGINAL_PARITY':continue
  wrong=x['original_BPE_training_target']=='wrong_BPE'
  need(wrong not in parity and x['topology']==topology
   and x['original_grad_receipt_sha256']==digest(original_path)
   and x['real_frozen_BPTT_gradient_cases']==24
   and x['twelve_pair_sums_equal_original_full_batch']
   and x['source_writer_identity_not_used_in_training'],
   'original source gradients and source-free paired aggregation')
  pairkeys=[(a,rev,swap) for a,rev,swap in
    product((0,2,3),(False,True),(False,True))]
  for tag in ('WQ','WK'):
   vecs=[]
   pairs=[]
   for art,rev,sw in pairkeys:
    vv=[original[(art,rev,sw,side,wrong)][f'{tag}_param_gradient_i64']
       for side in (0,1)]
    pairs.append(sumvec(vv));vecs+=vv
   need(sumvec(pairs)==sumvec(vecs)==
    full[wrong][f'{tag}_batch_grad_i64'],
    'native 12 pair gradient sums exactly equal unmodified 24-case full batch')
   need(x[f'native_{tag}_full_gradient_sha256']==sha_i64(sumvec(vecs)),
    'native Rust exact original 11,264D batch gradient little endian input SHA256')
  parity[wrong]=True
 need(len(parity)==2,'true and wrong source-free exact batch gradient parity')
 cases={}
 for x in rows:
  if x['stage']!='AR028G_ORIGINAL_NATIVE_EVAL_CASE':continue
  key=(x['arm'],x['phase'],x['article'],x['reverse'],x['swap'],x['side'])
  need(key not in cases and x['arm'] in ARMS and
   x['phase'] in ('before','after') and x['article'] in (0,2,3)
   and x['score_shift']==8 and x['source_grading_only'] and
   x['actual_original_native_output'] and x['topology']==topology,
   'real original native TRAIN cases and strict source posthoc')
  writer=x['source_writer_step'];other=x['other_writer_step']
  positions=x['native_selected_writer_steps'];weights=x['native_selected_weights_q15']
  pos=x['native_positive_support']
  need(writer!=other and
   1<=pos<=len(positions)==len(weights)<=8 and
   all(w>0 for w in weights[:pos]) and all(w==0 for w in weights[pos:]),
   'native Q15 true support census')
  need(positions[0]==x['native_first_selected_writer_step'] and
   x['native_requested_actor_top1']==(writer==positions[0]) and
   x['native_other_actor_top1']==(other==positions[0]) and
   x['asked_actor_source_positive']==(writer in positions[:pos]) and
   x['later_presented_source']==(writer>other),
   'native actual causal physical writer ranking and positive support')
  cases[key]=x
 need(set(cases)=={(arm,phase,a,rev,sw,side)
    for arm in ARMS for phase in ('before','after') for a in (0,2,3)
    for rev,sw,side in product((False,True),repeat=3)},
    'full 4 native arms before/after 24 TRAIN input census')
 for target in ('correct_BPE','wrong_BPE'):
  for art,rev,sw,side in product((0,2,3),(False,True),(False,True),(0,1)):
   oldcase=previous[(f'shift8_lr8192_{target}','after',art,rev,sw,side)]
   newcase=cases[(f'full_1_native_step_{target}','after',art,rev,sw,side)]
   for key in ('prefix_sha256','original_actual_greedy',
     'actual_masked_original_BPE_loss','native_first_selected_writer_step',
     'native_selected_weights_q15',
     'actual_actor_minus_other_shift8_competition_margin',
     'actual_actor_minus_protocol_shift8_competition_margin'):
    need(oldcase[key]==newcase[key],
      'actual original frozen one-step native WQ/WK optimizer EXACT case parity '+key)
   before=cases[(f'full_1_native_step_{target}','before',art,rev,sw,side)]
   for key in ('original_correct_BPE','original_actual_greedy','prefix_sha256',
     'native_first_selected_writer_step','actual_masked_original_BPE_loss'):
    need(before[key]==cases[(f'paired_12_native_steps_{target}','before',art,rev,sw,side)][key],
       'original pretraining full-vs-paired frozen before-state exact')
 # true/wrong pretraining same frozen model
 for arm in ('full_1_native_step','paired_12_native_steps'):
  for art,rev,sw,side in product((0,2,3),(False,True),(False,True),(0,1)):
   c=cases[(f'{arm}_correct_BPE','before',art,rev,sw,side)]
   w=cases[(f'{arm}_wrong_BPE','before',art,rev,sw,side)]
   for key in ('prefix_sha256','original_correct_BPE','original_actual_greedy',
    'actual_masked_original_BPE_loss','native_selected_writer_steps'):
    need(c[key]==w[key],'frozen correct/wrong original actor pretraining parity')
 ordinary={}
 for x in rows:
  if x['stage']!='AR028G_ORIGINAL_NATIVE_ORDINARY4':continue
  k=(x['arm'],x['phase'],x['ordinary_index'])
  need(k not in ordinary and x['arm'] in ARMS and
    x['phase'] in ('before','after') and x['ordinary_index'] in range(4)
    and x['score_shift']==8 and x['control_is_not_sealed_S21'],
    'all actual ordinary4 nonsealed original BPE controls')
  ordinary[k]=x
 need(len(ordinary)==32,'4 arms × 2 phases × 4 original ordinary controls')
 arms={}
 for arm in ARMS:
  arms[arm]={}
  for phase in ('before','after'):
   rows24=[cases[(arm,phase,a,rev,sw,side)]
       for a in (0,2,3) for rev,sw,side in product((False,True),repeat=3)]
   pair=defaultdict(dict)
   for r in rows24:
    pair[(r['article'],r['reverse'],r['swap'])][r['side']]=r
   need(len(pair)==12 and all(set(v)=={0,1} for v in pair.values()),
    'full 12 original two-actor factual passage roster')
   actual={
    'actor_cases':24,
    'actual_original_BPE_loss_sum':sum(r['actual_masked_original_BPE_loss'] for r in rows24),
    'correct_greedy_BPE':sum(r['original_actual_greedy']==r['original_correct_BPE'] for r in rows24),
    'actual_actor_source_positive':sum(r['asked_actor_source_positive'] for r in rows24),
    'actual_actor_top1':sum(r['native_requested_actor_top1'] for r in rows24),
    'actual_other_actor_top1':sum(r['native_other_actor_top1'] for r in rows24),
    'source_asked_vs_other_shift8_margin_sum':sum(r['actual_actor_minus_other_shift8_competition_margin'] for r in rows24),
    'positive_support_singleton':sum(r['native_positive_support']==1 for r in rows24),
    'reciprocal_actual_actor_top1':sum(all(z['native_requested_actor_top1'] for z in v.values()) for v in pair.values()),
    'reciprocal_physical_actor_source_positive':sum(all(z['asked_actor_source_positive'] for z in v.values()) for v in pair.values()),
    'reciprocal_full_greedy_BPE_pairs':sum(all(z['original_actual_greedy']==z['original_correct_BPE'] for z in v.values()) for v in pair.values()),
    'ordinary4_masked_BPE_loss_sum':sum(ordinary[(arm,phase,i)]['original_masked_BPE_loss'] for i in range(4)),
    'ordinary4_correct_BPE':sum(ordinary[(arm,phase,i)]['actual_native_greedy']==ordinary[(arm,phase,i)]['original_BPE_target'] for i in range(4))
   }
   record=next(x for x in rows if x['stage']=='AR028G_ORIGINAL_NATIVE_EVAL_SUMMARY'
       and x['arm']==arm and x['phase']==phase)
   for key,value in actual.items():
    need(record[key]==value,'original native case-by-case evaluation aggregate '+key)
   arms[arm][phase]=actual
 # Each arm uses EXACTLY 24 frozen original NTP per-example gradients (not
 # fresh gradients after each AdamW step) and different step count as noted.
 updates={}
 for x in rows:
  if x['stage']!='AR028G_ACTUAL_NATIVE_ORIGINAL_ADAMW':continue
  arm=x['arm']
  seq=arm.startswith('paired_')
  need(arm in ARMS and arm not in updates and
    x['topology']==topology and
    x['original_native_BPE_gradient_cases_reused']==24 and
    x['actual_native_WQ_WK_optimizer_steps']==(12 if seq else 1) and
    x['native_optimizer_lr_q8']==8192 and x['wd_shift']==20 and x['eps']==16 and
    x['step_seeds']==(list(range(12)) if seq else [0]) and
    x['optimizer_native']=='apply_research_source_wq_wk_step' and
    x['stale_frozen_gradients_not_fresh_BPTT'] and
    x['source_writer_not_supervised'],
    'actual native AdamW pairing frozen gradients and budget honest')
  updates[arm]={k:x[k] for k in ('actual_native_WQ_WK_optimizer_steps',
        'native_original_WQ_changed_coordinates','native_original_WK_changed_coordinates')}
 need(set(updates)==set(ARMS),'four original native WQ/WK optimizer arms')
 for arm in ARMS:
  arms[arm]['native_optimizer']=updates[arm]
 target=arms['paired_12_native_steps_correct_BPE']['after']
 wrong=arms['paired_12_native_steps_wrong_BPE']['after']
 before=arms['paired_12_native_steps_correct_BPE']['before']
 ref=arms['full_1_native_step_correct_BPE']['after']
 strict_base=5223808 if topology=='ring1' else 5226209
 gate={
   'reciprocal_true_TOP1_at_least_two':target['reciprocal_actual_actor_top1']>=2,
   'correct_later_actor_generated_BPE_at_least_one':target['correct_greedy_BPE']>=1,
   'full_reciprocal_generated_BPE_at_least_one':target['reciprocal_full_greedy_BPE_pairs']>=1,
   'ordinary4_nondegradation_vs_original_shift0':target['ordinary4_masked_BPE_loss_sum']<=strict_base,
   'correct_beats_wrong_in_reciprocal_top1_or_generated_BPE':
     target['reciprocal_actual_actor_top1']>wrong['reciprocal_actual_actor_top1']
     or target['correct_greedy_BPE']>wrong['correct_greedy_BPE']
 }
 return {'topology':topology,'actual_native_source_sha256':digest(probe_path),
  'frozen_AR028f_source_sha256':digest(original_path),
  'native_records':len(rows),'original_real_BPTT_records_reused':48,
  'arms':arms,'paired_vs_one_step_comparison':{
    'paired_vs_full_native_original_true_BPE_loss_delta':
      target['actual_original_BPE_loss_sum']-ref['actual_original_BPE_loss_sum'],
    'paired_vs_full_actual_actor_TOP1_delta':
      target['actual_actor_top1']-ref['actual_actor_top1'],
    'paired_vs_full_original_ordinary4_delta':
      target['ordinary4_masked_BPE_loss_sum']-ref['ordinary4_masked_BPE_loss_sum'],
    'paired_vs_original_frozen_actor_source_margin_delta':
      target['source_asked_vs_other_shift8_margin_sum']-before['source_asked_vs_other_shift8_margin_sum'],
    'correct_vs_wrong_paired_source_margin_difference':
      target['source_asked_vs_other_shift8_margin_sum']-wrong['source_asked_vs_other_shift8_margin_sum']},
  'hard_promotion_gates':gate,
  'disposition':'RETAIN_ONLY_NO_PROMOTION' if not all(gate.values()) else 'TRAIN_ONLY_GATES_PASS_STRICT_STILL_SEALED',
  'frozen_gradient_stale_native_optimizer_steps_not_fresh_online_training':True}
if __name__=='__main__':
 need(len(sys.argv)==5,'usage audit.py original-f-ring1 original-f-ring7 native-g-ring1 native-g-ring7')
 result={}
 for i,top in enumerate(('ring1','ring7')):
  result[top]=audit(sys.argv[1+i],sys.argv[3+i],top)
 print(json.dumps({'schema':'ar028g/original-native-frozen-pair-optimizer-sequential-vs-full/1',
  'status':'PASS','scope':'original frozen 11264D native BPTT source plus real AdamW 1-vs12-step source ranking/greedy/ordinary audit; no independent model or optimizer execution',
  'runs':result},indent=2,sort_keys=True))
