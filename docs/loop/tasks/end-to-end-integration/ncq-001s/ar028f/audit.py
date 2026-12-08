#!/usr/bin/env python3
"""AR028f independent frozen original native BPE parameter gradient/update audit.

Reconstructs complete 11,264-D WQ/WK batch original next-BPE gradients from 24
individually observed native gradients per correct/wrong arm, then checks all
original quantized WQ/WK actual AdamW parameter deltas and their integer inner
products. Checks zero-gradient AdamW update as a decay/rounding control; audits
original source TOP1, score margin, actual BPE, ordinary4 before/after. This is
a saved-only audit, NOT independent native optimizer/BPTT/forward execution.
"""
from pathlib import Path
from collections import Counter,defaultdict
from itertools import product
import json,hashlib,math,statistics,sys
MODEL='672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e'
TOK='a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377'
ARMS=('shift8_lr8192_correct_BPE','shift8_lr8192_wrong_BPE')
SCORE_SHIFT=8
def need(cond,msg):
 if not cond:raise AssertionError(msg)
def digest(path):return hashlib.sha256(Path(path).read_bytes()).hexdigest()
def dot(a,b):
 need(len(a)==len(b),'vector length parity')
 return sum(int(x)*int(y) for x,y in zip(a,b))
def norm(a):return math.isqrt(dot(a,a))
def cos(a,b):
 prod=dot(a,b)
 aa=dot(a,a);bb=dot(b,b)
 return prod/math.sqrt(aa*bb) if aa>0 and bb>0 else None
def summary_vector(g,delta,zero):
 need(len(g)==len(delta)==len(zero)==11264,'native complete WQ/WK 11264D each')
 return {
  'n':len(g),
  'gradient_nonzero':sum(z!=0 for z in g),
  'update_nonzero':sum(z!=0 for z in delta),
  'zero_grad_update_nonzero':sum(z!=0 for z in zero),
  'gradient_L1':sum(abs(z) for z in g),
  'update_L1':sum(abs(z) for z in delta),
  'zero_grad_update_L1':sum(abs(z) for z in zero),
  'gradient_dot_actual_native_update':dot(g,delta),
  'gradient_cos_actual_native_update':cos(g,delta),
  'native_update_cos_zero_grad_update':cos(delta,zero),
  'corrected_update_minus_zero_grad_L1':sum(abs(d-z) for d,z in zip(delta,zero)),
  'gradient_dot_native_update_minus_zero':dot(g,[d-z for d,z in zip(delta,zero)]),
  'gradient_cos_native_update_minus_zero':cos(g,[d-z for d,z in zip(delta,zero)]),
  'gradient_update_descent_coordinates':sum(x*y<0 for x,y in zip(g,delta)),
  'gradient_update_ascent_coordinates':sum(x*y>0 for x,y in zip(g,delta)),
  'gradient_update_noninformative_coordinates':sum(x*y==0 for x,y in zip(g,delta))
 }
def audit(path,top):
 raw=Path(path).read_bytes()
 rows=[json.loads(x) for x in raw.splitlines()]
 stage=Counter(x['stage'] for x in rows)
 expected={
  'seal':1,'identity_parity':1,
  'AR028F_ORIGINAL_NATIVE_EVAL_CASE':24*5,
  'AR028F_ORIGINAL_NATIVE_ORDINARY4':4*5,
  'AR028F_ORIGINAL_NATIVE_EVAL_SUMMARY':5,
  'AR028F_PER_CASE_REAL_NATIVE_PARAM_GRAD':48,
  'AR028F_REAL_NATIVE_PARAM_UPDATE_VECTORS':2,
  'AR028F_REAL_NATIVE_WQ_WK_UPDATE':2,
  'AR028F_NATIVE_ZERO_GRAD_ADAMW_CONTROL':1,
  'AR028F_COMPLETE':1,
  'AR028F_RESEARCH_ONLY_FROZEN':1}
 need(stage==expected,f'actual native complete research census {stage}')
 seal=rows[0];end=rows[-2];frozen=rows[-1]
 need(seal['cross_plane_variant']==top and
   seal['original_checkpoint_sha256']==MODEL and
   seal['original_tokenizer_sha256']==TOK and
   seal['train_articles']==[0,2,3] and seal['strict_articles']==[1,4,5]
   and seal['no_S21_TEST_access'] and seal['no_artifact_promotion']
   and seal['physical_source_addresses_used_only_for_posthoc_grading'],
   'pinned original native model/tokenizer and sealed S21')
 need(end['topology']==top and
   end['matched_original_BPE_learning_arms']==2 and
   end['actual_native_BPTT_calls']==48 and
   end['original_frozen_checkpoint_unchanged'] and
   end['original_native_score_shift_reset'] and
   end['original_heldout_S21_TEST_unopened'] and
   end['no_model_promotion'] and frozen['original_checkpoint_unchanged']
   and frozen['S21_TEST_unopened'] and frozen['no_model_promotion'],
   'original frozen model and research-only no promotion exit')
 gradient={}
 for x in rows:
  if x['stage']!='AR028F_PER_CASE_REAL_NATIVE_PARAM_GRAD':continue
  arm=x['arm']
  k=(arm,x['article'],x['reverse'],x['swap'],x['side'])
  need(k not in gradient and arm in ARMS and x['topology']==top and
   x['article'] in (0,2,3) and x['native_real_BPE_only'] and
   x['physical_writer_label_NOT_used_in_gradient'],
   'original BPE-only per case gradient and no gold source')
  need(len(x['WQ_param_gradient_i64'])==len(x['WK_param_gradient_i64'])==11264,
   'original native full WQ/WK gradient arrays')
  gradient[k]=x
 expected_keys={(arm,a,rev,swap,side) for arm in ARMS
   for a in (0,2,3) for rev,swap,side in product((False,True),repeat=3)}
 need(set(gradient)==expected_keys,'complete 48 original true/wrong BPE 11264D gradient vectors')
 updates={}
 for x in rows:
  if x['stage']!='AR028F_REAL_NATIVE_PARAM_UPDATE_VECTORS':continue
  arm=x['arm']
  need(arm in ARMS and arm not in updates and x['topology']==top and
    x['lr_q8']==8192 and x['source_labels_NOT_in_optimizer'] and
    x['actual_native_AdamW_step'],'native original signed optimizer update')
  for tag in ('WQ','WK'):
   g=x[f'{tag}_batch_grad_i64'];d=x[f'{tag}_native_update_i64']
   need(len(g)==len(d)==11264 and
      dot(g,d)==int(x[f'original_{tag}_gradient_dot_native_update']),
      'exact original native gradient/update signed integer dot')
   expected_batch=[0]*11264
   for key,z in gradient.items():
    if key[0]!=arm:continue
    for i,v in enumerate(z[f'{tag}_param_gradient_i64']):
     expected_batch[i]+=int(v)
   need(g==expected_batch,f'original actual 24-case WQ/WK gradient aggregation {tag}')
  updates[arm]=x
 need(set(updates)==set(ARMS),'two actual native correct/wrong WQ/WK updates')
 zero=next(x for x in rows if x['stage']=='AR028F_NATIVE_ZERO_GRAD_ADAMW_CONTROL')
 need(zero['topology']==top and zero['lr_q8']==8192 and
   zero['score_shift']==8 and zero['no_original_BPE_gradient']
   and zero['no_source_label'],'actual native zero-gradient optimizer control')
 for tag in ('WQ','WK'):
  need(len(zero[f'{tag}_zero_gradient_update_i64'])==11264,
    'native original full zero-gradient AdamW parameter changes')
 ev={}
 for x in rows:
  if x['stage']!='AR028F_ORIGINAL_NATIVE_EVAL_CASE':continue
  k=(x['arm'],x['phase'],x['article'],x['reverse'],x['swap'],x['side'])
  need(k not in ev and x['topology']==top and x['article'] in (0,2,3)
    and x['score_shift']==8 and x['source_grading_only']
    and x['actual_original_native_output'],'native training-only posthoc source evaluation')
  writer=x['source_writer_step'];other=x['other_writer_step']
  picked=x['native_selected_writer_steps'];weight=x['native_selected_weights_q15']
  support=x['native_positive_support']
  need(writer!=other and
    1<=support<=len(picked)==len(weight)<=8 and
    picked[0]==x['native_first_selected_writer_step']
    and all(v>0 for v in weight[:support])
    and all(v==0 for v in weight[support:]),
    'original native Q15 positive source support')
  need(x['native_requested_actor_top1']==(writer==picked[0]) and
    x['native_other_actor_top1']==(other==picked[0]) and
    x['asked_actor_source_positive']==(writer in picked[:support]) and
    x['later_presented_source']==(writer>other),
    'physical writer selected TOP1 and causal correct/other source')
  ev[k]=x
 phases={(arm,phase) for arm in ARMS for phase in ('before','after')}
 phases.add(('shift8_lr8192_zero_grad','after'))
 need(set((k[0],k[1]) for k in ev)==phases,'actual correct/wrong/zero evaluation phases')
 for arm,phase in phases:
  subset={k[2:] for k in ev if (k[0],k[1])==(arm,phase)}
  need(subset=={(a,rev,swap,side) for a in (0,2,3)
       for rev,swap,side in product((False,True),repeat=3)},
       'all original 24 actor pairs per evaluation')
 for a,rev,swap,side in product((0,2,3),(False,True),(False,True),(0,1)):
  c=ev[('shift8_lr8192_correct_BPE','before',a,rev,swap,side)]
  w=ev[('shift8_lr8192_wrong_BPE','before',a,rev,swap,side)]
  for field in ('prefix_sha256','original_correct_BPE','original_actual_greedy',
    'actual_masked_original_BPE_loss','source_writer_step','other_writer_step',
    'actual_actor_minus_other_shift8_competition_margin',
    'native_first_selected_writer_step','native_selected_weights_q15'):
   need(c[field]==w[field],'identical original frozen before-state correct/wrong BPE')
 ords={}
 for x in rows:
  if x['stage']!='AR028F_ORIGINAL_NATIVE_ORDINARY4':continue
  k=(x['arm'],x['phase'],x['ordinary_index'])
  need(k not in ords and x['ordinary_index'] in range(4)
   and x['control_is_not_sealed_S21'] and x['topology']==top
   and x['score_shift']==8,'ordinary4 not S21')
  ords[k]=x
 need(set(ords)=={(arm,phase,i) for arm,phase in phases for i in range(4)},
   'every correct/wrong/zero original ordinary4 control')
 summaries={}
 for x in rows:
  if x['stage']!='AR028F_ORIGINAL_NATIVE_EVAL_SUMMARY':continue
  k=(x['arm'],x['phase'])
  need(k in phases and k not in summaries and x['actor_cases']==24 and
    x['original_NTP_and_source_labels_posthoc_only'],'original native eval summary census')
  cases=[ev[(k[0],k[1],a,rev,sw,side)] for a in (0,2,3)
      for rev,sw,side in product((False,True),repeat=3)]
  bypair=defaultdict(dict)
  for v in cases:bypair[(v['article'],v['reverse'],v['swap'])][v['side']]=v
  actual={
    'actor_cases':24,
    'actual_original_BPE_loss_sum':sum(r['actual_masked_original_BPE_loss'] for r in cases),
    'correct_greedy_BPE':sum(r['original_actual_greedy']==r['original_correct_BPE'] for r in cases),
    'actual_actor_top1':sum(r['native_requested_actor_top1'] for r in cases),
    'actual_other_actor_top1':sum(r['native_other_actor_top1'] for r in cases),
    'source_asked_vs_other_shift8_margin_sum':sum(r['actual_actor_minus_other_shift8_competition_margin'] for r in cases),
    'actual_actor_source_positive':sum(r['asked_actor_source_positive'] for r in cases),
    'reciprocal_actual_actor_top1':sum(all(r['native_requested_actor_top1'] for r in pair.values()) for pair in bypair.values()),
    'reciprocal_full_greedy_BPE_pairs':sum(all(r['original_actual_greedy']==r['original_correct_BPE']
       for r in pair.values()) for pair in bypair.values()),
    'ordinary4_masked_BPE_loss_sum':sum(ords[(k[0],k[1],i)]['original_masked_BPE_loss'] for i in range(4))
  }
  for fld,val in actual.items():need(x[fld]==val,'original native aggregate verifies all independent cases '+fld)
  summaries[f'{k[0]}/{k[1]}']=actual
 need(set(summaries)=={f'{arm}/{phase}' for arm,phase in phases},
   'all original 5 evaluations and native summaries')
 updates_stats={}
 for arm,rec in updates.items():
  updates_stats[arm]={}
  for tag in ('WQ','WK'):
   g=rec[f'{tag}_batch_grad_i64'];d=rec[f'{tag}_native_update_i64']
   z=zero[f'{tag}_zero_gradient_update_i64']
   updates_stats[arm][tag]=summary_vector(g,d,z)
  case_pairs={}
  for a,rev,swap,side in product((0,2,3),(False,True),(False,True),(0,1)):
   c=gradient[(arm,a,rev,swap,side)]
   case_pairs[(a,rev,swap,side)]={
     'WQ_per_example_gradient_L1':sum(abs(v) for v in c['WQ_param_gradient_i64']),
     'WK_per_example_gradient_L1':sum(abs(v) for v in c['WK_param_gradient_i64'])}
  updates_stats[arm]['gradients_24_case_L1']={
    'WQ_nonzero_cases':sum(x['WQ_per_example_gradient_L1']>0 for x in case_pairs.values()),
    'WK_nonzero_cases':sum(x['WK_per_example_gradient_L1']>0 for x in case_pairs.values())}
 grads_c=updates['shift8_lr8192_correct_BPE']
 grads_w=updates['shift8_lr8192_wrong_BPE']
 grad_diff={}
 for tag in ('WQ','WK'):
  a=grads_c[f'{tag}_batch_grad_i64'];b=grads_w[f'{tag}_batch_grad_i64']
  relative_difference=(2*math.sqrt(sum((x-y)*(x-y) for x,y in zip(a,b)))/
    math.sqrt(sum((x+y)*(x+y) for x,y in zip(a,b))))
  grad_diff[tag]={
   'correct_wrong_batch_gradient_relative_difference_vs_mean':relative_difference,
   'correct_wrong_batch_gradient_cosine':cos(a,b),
   'correct_wrong_batch_gradient_dot':dot(a,b),
   'correct_wrong_batch_gradient_difference_L1':sum(abs(x-y) for x,y in zip(a,b)),
   'correct_wrong_batch_gradient_sign_opposition_count':sum(x*y<0 for x,y in zip(a,b)),
   'correct_wrong_native_update_difference_L1':sum(
      abs(x-y) for x,y in zip(
        grads_c[f'{tag}_native_update_i64'],grads_w[f'{tag}_native_update_i64']))
  }
 # Individual per-prefix true/wrong WQ/WK gradient similarity:
 per_case=[]
 for a,rev,swap,side in product((0,2,3),(False,True),(False,True),(0,1)):
  c=gradient[('shift8_lr8192_correct_BPE',a,rev,swap,side)]
  w=gradient[('shift8_lr8192_wrong_BPE',a,rev,swap,side)]
  e={'article':a,'reverse':rev,'swap':swap,'side':side,
     'correct_BPE':c['target_BPE'],'wrong_BPE':w['target_BPE']}
  need(e['correct_BPE']!=e['wrong_BPE'],'genuinely different original BPE targets')
  for tag in ('WQ','WK'):
   g=c[f'{tag}_param_gradient_i64'];h=w[f'{tag}_param_gradient_i64']
   e[f'{tag}_correct_wrong_cosine']=cos(g,h)
   e[f'{tag}_correct_wrong_gradient_difference_L1']=sum(abs(x-y) for x,y in zip(g,h))
  per_case.append(e)
 for tag in ('WQ','WK'):
  vals=[x[f'{tag}_correct_wrong_cosine'] for x in per_case]
  need(all(v is not None for v in vals),'all 24 native parameter gradient directions nonzero')
  grad_diff[tag]['matched_24_train_case_cosine_median']=statistics.median(vals)
  grad_diff[tag]['matched_24_train_case_cosine_min']=min(vals)
  grad_diff[tag]['matched_24_train_case_cosine_max']=max(vals)
 b=summaries['shift8_lr8192_correct_BPE/before']
 c=summaries['shift8_lr8192_correct_BPE/after']
 w=summaries['shift8_lr8192_wrong_BPE/after']
 z=summaries['shift8_lr8192_zero_grad/after']
 need(b['actual_original_BPE_loss_sum']==(45110765 if top=='ring1' else 46063347)
  and c['actual_original_BPE_loss_sum']==(43723455 if top=='ring1' else 44406965)
  and w['actual_original_BPE_loss_sum']==(43725758 if top=='ring1' else 44408719),
  'exact source native AR028b/e full original BPE loss checkpoint regression')
 return {
  'topology':top,'raw_native_sha256':digest(path),'record_count':len(rows),
  'native_original_BPTT_calls':48,
  'updates':updates_stats,'correct_wrong_gradient_comparison':grad_diff,
  'per_case_gradient_similarity':per_case,
  'native_eval_summaries':summaries,
  'parameter_update_direction_vs_source_margin':{
    'correct_actor_relative_margin_change':c['source_asked_vs_other_shift8_margin_sum']-b['source_asked_vs_other_shift8_margin_sum'],
    'wrong_actor_relative_margin_change':w['source_asked_vs_other_shift8_margin_sum']-b['source_asked_vs_other_shift8_margin_sum'],
    'zero_grad_actor_relative_margin_change':z['source_asked_vs_other_shift8_margin_sum']-b['source_asked_vs_other_shift8_margin_sum'],
    'correct_minus_wrong_margin_change':c['source_asked_vs_other_shift8_margin_sum']-w['source_asked_vs_other_shift8_margin_sum'],
    'correct_actual_TOP1':c['actual_actor_top1'],
    'wrong_actual_TOP1':w['actual_actor_top1'],
    'correct_actual_generated_BPE':c['correct_greedy_BPE'],
    'wrong_actual_generated_BPE':w['correct_greedy_BPE'],
    'correct_actual_ordinary4_loss':c['ordinary4_masked_BPE_loss_sum'],
    'original_shift0_baseline_ordinary4_loss':5223808 if top=='ring1' else 5226209
  },
  'disposition':'RETAIN_ONLY_NO_PROMOTION',
  'frozen_original_checkpoint_untouched':True,
  'independent_rust_optimizer_not_reexecuted':True
 }
if __name__=='__main__':
 need(len(sys.argv)==3,'usage audit.py native-ring1.jsonl native-ring7.jsonl')
 runs={top:audit(path,top) for top,path in zip(('ring1','ring7'),sys.argv[1:])}
 print(json.dumps({'schema':'ar028f/original-native-parameter-gradient-quantized-optimizer/1',
  'status':'PASS','scope':'independent exact 11264D parameter gradient aggregation and native optimizer signed parameter deltas; original source score margin, greedy, ordinary4; no optimizer/BPTT reexecution',
  'runs':runs},indent=2,sort_keys=True))
