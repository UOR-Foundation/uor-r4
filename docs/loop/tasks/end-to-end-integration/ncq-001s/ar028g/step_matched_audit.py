#!/usr/bin/env python3
"""Original native 12-step UNIFORM full-batch control vs 12-step actor-paired AdamW.

Independent exact original batch gradient 11,264D split and summation from the
previous genuine native frozen original BPE BPTT receipts; exact posthoc native
source TOP1, BPE, ordinary4 and paired optimizer same steps/seed/weight decay.
No independent full forward/AdamW execution and no source-address training.
"""
import importlib.util
import json,hashlib,struct,sys
from pathlib import Path
from collections import Counter,defaultdict
from itertools import product
def need(ok,msg):
 if not ok:raise AssertionError(msg)
def sha(p):return hashlib.sha256(Path(p).read_bytes()).hexdigest()
def signed_split(x,j):
 # Rust i64 integer truncation toward zero, signed remainder.
 q=(abs(x)//12)*(1 if x>=0 else -1)
 r=x-12*q
 return q+(1 if r>0 else -1 if r<0 else 0)*int(j<abs(r))
def checks(original_path,paired_path,uniform_path,topo,prior):
 old=[json.loads(l) for l in Path(original_path).read_bytes().splitlines()]
 rows=[json.loads(l) for l in Path(uniform_path).read_bytes().splitlines()]
 stages=Counter(x['stage'] for x in rows)
 expected={
  'seal':1,'identity_parity':1,
  'AR028G_ORIGINAL_NATIVE_EVAL_CASE':96,
  'AR028G_ORIGINAL_NATIVE_ORDINARY4':16,
  'AR028G_ORIGINAL_NATIVE_EVAL_SUMMARY':4,
  'AR028G_ACTUAL_NATIVE_ORIGINAL_ADAMW':2,
  'AR028G_FULL_BATCH_EXACT_ORIGINAL_PARITY':2,
  'AR028G_UNIFORM_FULL_GRADIENT_EXACT_PARITY':2,
  'AR028G_UNIFORM_NATIVE_COMPLETE':1}
 need(stages==expected,'original native 12-step uniform complete 125-row census '+str(stages))
 seal=rows[0];end=rows[-1]
 need(seal['original_checkpoint_sha256']==
      '672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e' and
      seal['original_tokenizer_sha256']==
      'a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377' and
      seal['cross_plane_variant']==topo and seal['train_articles']==[0,2,3]
      and seal['strict_articles']==[1,4,5] and seal['no_S21_TEST_access']
      and seal['no_artifact_promotion'],
   'original frozen model, ByteBPE and sealed native source')
 need(end['topology']==topo and
   end['native_optimizer_steps_correct_wrong']==[12,12] and
   end['real_original_BPTT_cases_reused_from_AR028f']==48 and
   end['score_shift_research_reset'] and end['original_checkpoint_unchanged']
   and end['S21_TEST_unopened'] and end['no_model_promotion'],
   'original 12-step uniform AdamW was not promoted')
 native_batch={}
 for x in old:
  if x['stage']=='AR028F_REAL_NATIVE_PARAM_UPDATE_VECTORS':
   native_batch[x['arm'].endswith('wrong_BPE')]=x
 need(set(native_batch)=={False,True},'original frozen 24-case true/wrong gradient sources')
 records_by_type={}
 for stage in ('AR028G_FULL_BATCH_EXACT_ORIGINAL_PARITY',
   'AR028G_UNIFORM_FULL_GRADIENT_EXACT_PARITY'):
  records_by_type[stage]={x['original_BPE_training_target']=='wrong_BPE':x
    for x in rows if x['stage']==stage}
  need(len(records_by_type[stage])==2,'native true/wrong frozen vector parity')
 for wrong in (False,True):
  p=records_by_type['AR028G_FULL_BATCH_EXACT_ORIGINAL_PARITY'][wrong]
  u=records_by_type['AR028G_UNIFORM_FULL_GRADIENT_EXACT_PARITY'][wrong]
  need(p['original_grad_receipt_sha256']==sha(original_path) and
    p['twelve_pair_sums_equal_original_full_batch'] and
    u['native_original_gradient_receipt_sha256']==sha(original_path)
    and u['native_complete_WQWK_gradient_sums_equal_frozen_original']
    and not u['physical_source_labels_used_in_optimizer'] and
    u['twelve_uniform_steps']==12,
    'uniform split is exact original BPE batch and role-free')
  for tag in ('WQ','WK'):
   full=native_batch[wrong][f'{tag}_batch_grad_i64']
   need(len(full)==11264,'original native source full 11264D WQ/WK')
   native_hash=hashlib.sha256(b''.join(struct.pack('<q',v) for v in full)).hexdigest()
   need(p[f'native_{tag}_full_gradient_sha256']==native_hash,
     'original native full-gradient hash exact from saved Rust source')
   groups=[[signed_split(v,j) for v in full] for j in range(12)]
   need(all(sum(group[i] for group in groups)==v for i,v in enumerate(full)),
     'independent exact native signed integer 12-step uniform gradient parity')
 cases={}
 for x in rows:
  if x['stage']!='AR028G_ORIGINAL_NATIVE_EVAL_CASE':continue
  k=(x['arm'],x['phase'],x['article'],x['reverse'],x['swap'],x['side'])
  need(k not in cases and
    x['arm'] in ('uniform_12_native_steps_correct_BPE','uniform_12_native_steps_wrong_BPE')
    and x['phase'] in ('before','after') and x['article'] in (0,2,3)
    and x['score_shift']==8 and x['source_grading_only']
    and x['actual_original_native_output'] and x['topology']==topo,
    'actual original native source election case')
  writer=x['source_writer_step'];other=x['other_writer_step']
  positions=x['native_selected_writer_steps'];weights=x['native_selected_weights_q15']
  support=x['native_positive_support']
  need(writer!=other and
    len(positions)==len(weights) and 1<=support<=len(positions)<=8 and
    positions[0]==x['native_first_selected_writer_step']
    and all(v>0 for v in weights[:support]) and
    all(v==0 for v in weights[support:]) and
    x['native_requested_actor_top1']==(writer==positions[0]) and
    x['native_other_actor_top1']==(other==positions[0]) and
    x['asked_actor_source_positive']==(writer in positions[:support]) and
    x['later_presented_source']==(writer>other),
    'native Q15 source membership and exact physical writer TOP1')
  cases[k]=x
 need(len(cases)==96,'2 arms x before and after x 24 original questions')
 paired=[json.loads(l) for l in Path(paired_path).read_bytes().splitlines()]
 pairedcases={(x['arm'],x['phase'],x['article'],x['reverse'],x['swap'],x['side']):x
    for x in paired if x['stage']=='AR028G_ORIGINAL_NATIVE_EVAL_CASE'}
 for target in ('correct_BPE','wrong_BPE'):
  for a,rev,swap,side in product((0,2,3),(False,True),(False,True),(0,1)):
   u=cases[(f'uniform_12_native_steps_{target}','before',a,rev,swap,side)]
   p=pairedcases[(f'paired_12_native_steps_{target}','before',a,rev,swap,side)]
   for f in ('prefix_sha256','original_correct_BPE','original_actual_greedy',
     'actual_masked_original_BPE_loss','native_first_selected_writer_step',
     'native_selected_writer_steps',
     'actual_actor_minus_other_shift8_competition_margin'):
    need(u[f]==p[f],'native identical frozen shift8 pretraining source state')
 ords={}
 for x in rows:
  if x['stage']=='AR028G_ORIGINAL_NATIVE_ORDINARY4':
   k=(x['arm'],x['phase'],x['ordinary_index'])
   need(k not in ords and x['ordinary_index'] in range(4)
     and x['control_is_not_sealed_S21'] and x['score_shift']==8,
     'original ordinary4 unsealed native BPE')
   ords[k]=x
 need(len(ords)==16,'complete 2 x before-after x ordinary4')
 summaries={}
 for target in ('correct_BPE','wrong_BPE'):
  arm=f'uniform_12_native_steps_{target}'
  for phase in ('before','after'):
   xs=[cases[(arm,phase,a,rev,swap,side)] for a in (0,2,3)
     for rev,swap,side in product((False,True),repeat=3)]
   pairs=defaultdict(dict)
   for x in xs:pairs[(x['article'],x['reverse'],x['swap'])][x['side']]=x
   need(len(pairs)==12 and all(set(x)=={0,1} for x in pairs.values()),
    '12 physical two-actor source pairs')
   r={
    'actor_cases':24,
    'actual_original_BPE_loss_sum':sum(x['actual_masked_original_BPE_loss'] for x in xs),
    'correct_greedy_BPE':sum(x['original_actual_greedy']==x['original_correct_BPE'] for x in xs),
    'actual_actor_top1':sum(x['native_requested_actor_top1'] for x in xs),
    'actual_other_actor_top1':sum(x['native_other_actor_top1'] for x in xs),
    'source_asked_vs_other_shift8_margin_sum':sum(x['actual_actor_minus_other_shift8_competition_margin'] for x in xs),
    'actual_actor_source_positive':sum(x['asked_actor_source_positive'] for x in xs),
    'reciprocal_actual_actor_top1':sum(all(z['native_requested_actor_top1'] for z in p.values()) for p in pairs.values()),
    'reciprocal_physical_actor_source_positive':sum(all(z['asked_actor_source_positive'] for z in p.values()) for p in pairs.values()),
    'reciprocal_full_greedy_BPE_pairs':sum(all(z['original_actual_greedy']==z['original_correct_BPE'] for z in p.values()) for p in pairs.values()),
    'ordinary4_masked_BPE_loss_sum':sum(ords[(arm,phase,i)]['original_masked_BPE_loss'] for i in range(4)),
    'ordinary4_correct_BPE':sum(ords[(arm,phase,i)]['actual_native_greedy']==ords[(arm,phase,i)]['original_BPE_target'] for i in range(4))
   }
   actual=next(x for x in rows if x['stage']=='AR028G_ORIGINAL_NATIVE_EVAL_SUMMARY'
       and x['arm']==arm and x['phase']==phase)
   for key,value in r.items():
    need(actual[key]==value,'native independent ordinary4 and source ranking '+key)
   summaries[f'{target}/{phase}']=r
 steps={}
 for x in rows:
  if x['stage']!='AR028G_ACTUAL_NATIVE_ORIGINAL_ADAMW':continue
  arm=x['arm']
  need(arm in ('uniform_12_native_steps_correct_BPE','uniform_12_native_steps_wrong_BPE')
   and arm not in steps and x['actual_native_WQ_WK_optimizer_steps']==12
   and x['original_native_BPE_gradient_cases_reused']==24
   and x['step_seeds']==list(range(12)) and x['native_optimizer_lr_q8']==8192
   and x['wd_shift']==20 and x['eps']==16
   and x['optimizer_native']=='apply_research_source_wq_wk_step'
   and x['stale_frozen_gradients_not_fresh_BPTT'] and x['source_writer_not_supervised'],
   'original native 12-step uniform optimizer matches paired updates')
  steps[arm]={
   'native_optimizer_steps':12,
   'native_WQ_changed_coordinates':x['native_original_WQ_changed_coordinates'],
   'native_WK_changed_coordinates':x['native_original_WK_changed_coordinates']}
 need(len(steps)==2,'correct and wrong native 12-step matched control')
 common=prior['arms']
 comparison={}
 for target in ('correct_BPE','wrong_BPE'):
  u=summaries[f'{target}/after']
  p=common[f'paired_12_native_steps_{target}']['after']
  comparison[target]={
   'uniform12_native':u,
   'paired12_native':p,
   'uniform12_optimizer':steps[f'uniform_12_native_steps_{target}'],
   'paired12_optimizer':common[f'paired_12_native_steps_{target}']['native_optimizer'],
   'paired_minus_uniform_actor_TOP1':p['actual_actor_top1']-u['actual_actor_top1'],
   'paired_minus_uniform_reciprocal_actor_TOP1':p['reciprocal_actual_actor_top1']-u['reciprocal_actual_actor_top1'],
   'paired_minus_uniform_true_NTP_loss':p['actual_original_BPE_loss_sum']-u['actual_original_BPE_loss_sum'],
   'paired_minus_uniform_actor_score_margin':p['source_asked_vs_other_shift8_margin_sum']-u['source_asked_vs_other_shift8_margin_sum'],
   'paired_minus_uniform_ordinary4_loss':p['ordinary4_masked_BPE_loss_sum']-u['ordinary4_masked_BPE_loss_sum'],
  }
 result={
  'topology':topo,'native_uniform_raw_sha256':sha(uniform_path),
  'uniform_native_records':len(rows),
  'step_count_and_gradient_mass_matched':True,
  'two_native_gradients_correct_wrong_unchanged_and_source_free':True,
  'comparison':comparison,
  'scientific_limitation':'frozen original next-BPE gradients, not fresh BPTT at every optimizer step; source passage pairing changes AdamW momentum and per-step gradient direction'}
 return result
if __name__=='__main__':
 need(len(sys.argv)==7,'usage step_matched_audit.py original_f1 original_f7 paired_g1 paired_g7 uniform_g1 uniform_g7')
 spec=importlib.util.spec_from_file_location('ar028g_native',str(Path(__file__).with_name('native_audit.py')))
 core=importlib.util.module_from_spec(spec);spec.loader.exec_module(core)
 reports={}
 for i,top in enumerate(('ring1','ring7')):
  prior=core.audit(sys.argv[1+i],sys.argv[3+i],top)
  reports[top]=checks(sys.argv[1+i],sys.argv[3+i],sys.argv[5+i],top,prior)
 print(json.dumps({'schema':'ar028g/step-count-matched-uniform-vs-paired-frozen-original-NTP-gradients/1',
   'status':'PASS',
   'scope':'original native 12 actual AdamW steps under exactly equal signed i64 11264D source-gradient mass, with per-step gradient grouping varied; no new BPTT or source-index teacher',
   'runs':reports},indent=2,sort_keys=True))
