#!/usr/bin/env python3
"""Independent saved-only actual native AR028n WQ/WK gradient and actor-source audit.

Reconstruct exact original 24-case true/wrong 11264D BPE batch gradient and
counterfactual true-minus-wrong vector. Verify real native optimizer signed
parameter delta/dot, per-case physical key score and Q15 sparsemax/actual
first selected writer, original 24 TRAIN native NTP/greedy/ordinary4 outcomes
and bit-exact replay of original AR028f true/wrong 1-step WQ/WK updates.

Separately verify full direct finite original i16 parameter direction when
original frozen parameter export is supplied. No independent neural forward.
"""
from collections import Counter,defaultdict
from pathlib import Path
from itertools import product
import hashlib,json,sys,math
MODEL='672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e'
TOK='a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377'
ARMS=(
 'adam_true_original_BPE','adam_wrong_original_BPE',
 'adam_counterfactual_true_minus_wrong','adam_counterfactual_wrong_minus_true',
 'direct_descent_contrast_max16LSB','direct_ascent_contrast_max16LSB')
ALL=('frozen_shift8',)+ARMS
def need(ok,why):
 if not ok:raise AssertionError(why)
def hashf(p):return hashlib.sha256(Path(p).read_bytes()).hexdigest()
def dot(a,b):
 need(len(a)==len(b),'original vector dimensions')
 return sum(int(x)*int(y) for x,y in zip(a,b))
def kv_score(q,k):return max(-(1<<31),min((1<<31)-1,(dot(q,k)+(1<<17))>>18))
def round8(s):return (int(s)+(1<<7))>>8
def flatten_grad(x,tag):return [int(v) for v in x[f'{tag}_param_gradient_i64']]
def get_source(older,topo):
 data=[json.loads(l) for l in Path(older).read_bytes().splitlines()]
 need(Counter(x['stage'] for x in data)=={
  'seal':1,'identity_parity':1,'AR028F_PER_CASE_REAL_NATIVE_PARAM_GRAD':48,
  'AR028F_REAL_NATIVE_PARAM_UPDATE_VECTORS':2,
  'AR028F_NATIVE_ZERO_GRAD_ADAMW_CONTROL':1,
  'AR028F_ORIGINAL_NATIVE_EVAL_CASE':120,
  'AR028F_ORIGINAL_NATIVE_ORDINARY4':20,
  'AR028F_ORIGINAL_NATIVE_EVAL_SUMMARY':5,
  'AR028F_REAL_NATIVE_WQ_WK_UPDATE':2,
  'AR028F_COMPLETE':1,'AR028F_RESEARCH_ONLY_FROZEN':1},
  'original AR028f complete real native 202-record source')
 seal=data[0]
 need(seal['cross_plane_variant']==topo and
  seal['original_checkpoint_sha256']==MODEL and
  seal['original_tokenizer_sha256']==TOK and
  seal['train_articles']==[0,2,3] and seal['strict_articles']==[1,4,5]
  and seal['no_S21_TEST_access'] and seal['no_artifact_promotion'],
  'frozen original UORBFY04 and sealed original TEST')
 original={}
 nativebatch={}
 ref={}
 for x in data:
  if x['stage']=='AR028F_PER_CASE_REAL_NATIVE_PARAM_GRAD':
   k=(x['arm'].endswith('wrong_BPE'),x['article'],x['reverse'],x['swap'],x['side'])
   need(k not in original and x['physical_writer_label_NOT_used_in_gradient'] and
     x['native_real_BPE_only'],'source original BPE, no source address teacher')
   original[k]=x
  if x['stage']=='AR028F_REAL_NATIVE_PARAM_UPDATE_VECTORS':
   nativebatch[x['arm'].endswith('wrong_BPE')]=x
  if x['stage']=='AR028F_ORIGINAL_NATIVE_EVAL_CASE':
   ref[(x['arm'],x['phase'],x['article'],x['reverse'],x['swap'],x['side'])]=x
 need(len(original)==48 and len(nativebatch)==2,'all source native 24 correct and wrong BPE cases')
 result={}
 for wrong in (False,True):
  z=[original[(wrong,a,rev,sw,side)] for a in (0,2,3)
     for rev,sw,side in product((False,True),repeat=3)]
  result[wrong]={}
  for projection in ('WQ','WK'):
   vec=[0]*11264
   for example in z:
    g=flatten_grad(example,projection)
    need(len(g)==11264,'complete original native 11264D BPE parameter gradients')
    for j,v in enumerate(g):vec[j]+=v
   native=nativebatch[wrong][f'{projection}_batch_grad_i64']
   need(vec==native,'exact original native batch gradient re-sum')
   result[wrong][projection]=vec
 return data,result,ref
def actual(path,source_path,param_path,topo):
 old,grad,ref=get_source(source_path,topo)
 cases=[json.loads(l) for l in Path(path).read_bytes().splitlines()]
 expected={'seal':1,'identity_parity':1,
  'AR028N_FROZEN_FULL_PARAMETER_GRADIENT_PARITY':1,
  'AR028N_ORIGINAL_NATIVE_EVAL_CASE':7*24,
  'AR028N_ORIGINAL_NATIVE_ORDINARY4':7*4,
  'AR028N_ORIGINAL_NATIVE_EVAL_SUMMARY':7,
  'AR028N_ACTUAL_NATIVE_PARAMETER_STEP':6,
  'AR028N_ORIGINAL_NATIVE_COMPLETE':1}
 need(Counter(x['stage'] for x in cases)==expected,
   'AR028n real native 213-record original WQ/WK source transport census')
 seal=cases[0];end=cases[-1]
 need(seal['original_checkpoint_sha256']==MODEL and
    seal['original_tokenizer_sha256']==TOK and
    seal['cross_plane_variant']==topo and
    seal['train_articles']==[0,2,3] and
    seal['strict_articles']==[1,4,5] and
    seal['no_S21_TEST_access'] and seal['no_artifact_promotion'],
    'original frozen native model, target and sealed test')
 need(end['topology']==topo and
    end['original_frozen_BPTT_cases_reused']==48 and
    end['genuine_native_AdamW_single_steps']==4 and
    end['direct_signed_16LSB_parameter_interventions']==2 and
    end['original_research_score_shift_reset'] and
    end['S21_TEST_unopened'] and end['no_model_checkpoint_promotion'],
    'original end source frozen and research score shift reset')
 pair=next(x for x in cases if x['stage']=='AR028N_FROZEN_FULL_PARAMETER_GRADIENT_PARITY')
 need(pair['topology']==topo and
    pair['actual_native_original_AR028F_source_SHA256']==hashf(source_path)
    and pair['native_original_BPTT_cases_reused']==48 and
    pair['full_WQ_gradient_dimension']==11264 and
    pair['full_WK_gradient_dimension']==11264 and
    pair['contrast_is_counterfactual_original_BPE_true_minus_wrong'] and
    pair['physical_actor_labels_never_enter_native_gradient'],
    'original true-minus-wrong explicit untrained contrast and actual frozen source')
 contrasts={}
 for projection in ('WQ','WK'):
  true=grad[False][projection];wrong=grad[True][projection]
  c=[x-y for x,y in zip(true,wrong)]
  need(c==pair[f'contrast_{projection}_gradient_i64'] and
    dot(true,true)==int(pair[f'true_{projection}_grad_norm_sq']) and
    dot(wrong,wrong)==int(pair[f'wrong_{projection}_grad_norm_sq']) and
    dot(true,wrong)==int(pair[f'true_dot_wrong_{projection}']),
    'exact native original full 11264D true and wrong BPE gradient contrast')
  contrasts[projection]=c
 # Exact signed actual source WQ/WK parameter delta per arm.
 steps={}
 for x in cases:
  if x['stage']!='AR028N_ACTUAL_NATIVE_PARAMETER_STEP':continue
  name=x['arm']
  need(name in ARMS and name not in steps and
     x['topology']==topo and x['source_identity_not_in_any_update'],
     'source labels strictly not involved in any optimizer/intervention')
  isadam=name.startswith('adam_')
  need(x['genuine_original_native_WQWK_AdamW']==isadam and
    x['native_optimizer_steps']==(1 if isadam else 0) and
    x['native_optimizer_lr_q8']==(8192 if isadam else 0) and
    x['native_optimizer_wd_shift']==(20 if isadam else 0) and
    x['native_optimizer_eps']==(16 if isadam else 0) and
    x['direct_max_parameter_LSB']==(0 if isadam else 16) and
    x['research_direct_finite_parameter_sensitivity']==(not isadam),
    'native original genuine AdamW versus explicitly finite sensitivity arm')
  base={
   'adam_true_original_BPE':{p:grad[False][p] for p in ('WQ','WK')},
   'adam_wrong_original_BPE':{p:grad[True][p] for p in ('WQ','WK')},
   'adam_counterfactual_true_minus_wrong':contrasts,
   'adam_counterfactual_wrong_minus_true':{p:[-v for v in contrasts[p]] for p in ('WQ','WK')},
   'direct_descent_contrast_max16LSB':contrasts,
   'direct_ascent_contrast_max16LSB':contrasts}[name]
  for projection in ('WQ','WK'):
   d=x[f'native_{projection}_parameter_delta_i64']
   g=base[projection]
   need(len(d)==len(g)==11264 and
      sum(v!=0 for v in d)==x[f'actual_{projection}_changed_coordinates'] and
      dot(g,d)==int(x[f'original_{projection}_gradient_dot_update']),
      'native full optimizer/direct delta and original native sign dot exact')
   if not isadam:
    need(all(abs(v)<=16 for v in d),'bounded direct integer parameter step')
  steps[name]=x
 need(set(steps)==set(ARMS),'all 6 native WQ/WK research-only update arms')
 # A direct bounded intervention can be independently calculated exactly if
 # a separate original frozen WQ/WK parameter export is supplied.
 params=None
 if param_path is not None:
  paramsdata=[json.loads(x) for x in Path(param_path).read_bytes().splitlines()]
  need(len(paramsdata)==3 and
      paramsdata[0]['stage']=='seal' and
      paramsdata[1]['stage']=='identity_parity' and
      paramsdata[2]['stage']=='AR028N_FROZEN_NATIVE_PARAMETER_ARRAYS'
      and paramsdata[2]['topology']==topo and
      paramsdata[2]['original_checkpoint_SHA256']==MODEL and
      paramsdata[2]['original_tokenizer_SHA256']==TOK and
      paramsdata[2]['actual_original_parameter_shape_11264_each']
      and paramsdata[2]['source_labels_never_enter_export'],
      'real original native frozen model full original WQ/WK i16 arrays')
  params=paramsdata[2]
  for proj in ('WQ','WK'):
   weights=params[f'original_{proj}_i16']
   gradraw=contrasts[proj]
   maxi=max(abs(v) for v in gradraw) or 1
   need(len(weights)==len(gradraw)==11264,'original frozen param shape')
   for name,sgn in (('direct_descent_contrast_max16LSB',-1),
                    ('direct_ascent_contrast_max16LSB',1)):
    # exact signed integer truncation toward zero, no floating arithmetic
    expect=[]
    for w,g in zip(weights,gradraw):
     step=sgn*g*16
     native_delta=(abs(step)//maxi)*(1 if step>=0 else -1)
     actual=max(-32768,min(32767,w+native_delta))-w
     expect.append(actual)
    need(expect==steps[name][f'native_{proj}_parameter_delta_i64'],
      'independent exact original i16 finite signed normalized parameter intervention')
 response={}
 originals={}
 for x in cases:
  if x['stage']!='AR028N_ORIGINAL_NATIVE_EVAL_CASE':continue
  key=(x['arm'],x['phase'],x['article'],x['reverse'],x['swap'],x['side'])
  need(key not in originals and x['arm'] in ALL
    and x['phase']==('before' if x['arm']=='frozen_shift8' else 'after')
    and x['topology']==topo and x['score_shift']==8
    and x['article'] in (0,2,3)
    and x['source_grading_only'] and x['actual_original_native_output'],
    'original native TRAIN case and read-only physical source posthoc grade')
  q=x['original_final_query64']
  asked=x['physical_requested_key64']
  other=x['physical_other_actor_key64']
  protocol=x['physical_protocol_key64']
  need(all(len(v)==64 for v in (q,asked,other,protocol)),
    'full actual original 64D native query/source keys retained')
  margin=kv_score(q,asked)-kv_score(q,other)
  pmargin=kv_score(q,asked)-kv_score(q,protocol)
  shift_margin=round8(kv_score(q,asked))-round8(kv_score(q,other))
  shift_protocol=round8(kv_score(q,asked))-round8(kv_score(q,protocol))
  need(margin==x['original_actor_minus_other_raw_Q18_score_margin'] and
    pmargin==x['original_actor_minus_protocol_raw_Q18_score_margin'] and
    shift_margin==x['actual_actor_minus_other_shift8_competition_margin'] and
    shift_protocol==x['actual_actor_minus_protocol_shift8_competition_margin'],
    'independent exact original causal Q18 score and shifted actor margins')
  selected=x['native_selected_writer_steps'];weights=x['native_selected_weights_q15']
  support=x['native_positive_support']
  writer=x['source_writer_step'];otherwriter=x['other_writer_step']
  need(len(selected)==len(weights)<=8 and
    1<=support<=len(weights) and
    all(v>0 for v in weights[:support]) and
    all(v==0 for v in weights[support:]) and
    x['native_first_selected_writer_step']==selected[0] and
    x['native_requested_actor_top1']==(writer==selected[0]) and
    x['native_other_actor_top1']==(otherwriter==selected[0]) and
    x['asked_actor_source_positive']==(writer in selected[:support]),
    'original physical selected writer and true native Q15 sparsemax positive support')
  if x['arm'] in ('frozen_shift8','adam_true_original_BPE','adam_wrong_original_BPE'):
   basename={
    'frozen_shift8':('shift8_lr8192_correct_BPE','before'),
    'adam_true_original_BPE':('shift8_lr8192_correct_BPE','after'),
    'adam_wrong_original_BPE':('shift8_lr8192_wrong_BPE','after')}[x['arm']]
   old=ref[(basename[0],basename[1],x['article'],x['reverse'],x['swap'],x['side'])]
   for field in ('prefix_sha256','original_correct_BPE','original_actual_greedy',
      'actual_masked_original_BPE_loss','native_first_selected_writer_step',
      'native_selected_writer_steps','native_selected_weights_q15',
      'actual_actor_minus_other_shift8_competition_margin'):
    need(old[field]==x[field],
      'BIT-EXACT real original native one-step optimizer per-case prior AR028f parity '+field)
  originals[key]=x
 need(len(originals)==7*24,'every full frozen/6-updates original question')
 ordinary={}
 for x in cases:
  if x['stage']!='AR028N_ORIGINAL_NATIVE_ORDINARY4':continue
  k=(x['arm'],x['ordinary_index'])
  need(k not in ordinary and x['arm'] in ALL and
    x['ordinary_index'] in range(4) and
    x['control_is_not_sealed_S21'] and x['score_shift']==8,
    'complete ordinary4 original BPE last-token controls')
  ordinary[k]=x
 need(len(ordinary)==28,'all 7 arms times original ordinary4 cases')
 summaries={}
 for arm in ALL:
  phase='before' if arm=='frozen_shift8' else 'after'
  cur=[originals[(arm,phase,a,rev,sw,side)]
    for a in (0,2,3) for rev,sw,side in product((False,True),repeat=3)]
  paired=defaultdict(dict)
  for c in cur:paired[(c['article'],c['reverse'],c['swap'])][c['side']]=c
  need(len(paired)==12 and all(set(p)=={0,1} for p in paired.values()),
    'native 12 reciprocal original actor factual passages')
  calc={
   'actor_cases':24,
   'actual_original_BPE_loss_sum':sum(x['actual_masked_original_BPE_loss'] for x in cur),
   'correct_greedy_BPE':sum(x['original_actual_greedy']==x['original_correct_BPE'] for x in cur),
   'later_presented_correct_greedy_BPE':sum(x['later_presented_source'] and
       x['original_actual_greedy']==x['original_correct_BPE'] for x in cur),
   'actual_actor_source_positive':sum(x['asked_actor_source_positive'] for x in cur),
   'actual_actor_top1':sum(x['native_requested_actor_top1'] for x in cur),
   'source_asked_vs_other_shift8_margin_sum':sum(x['actual_actor_minus_other_shift8_competition_margin'] for x in cur),
   'actual_other_actor_top1':sum(x['native_other_actor_top1'] for x in cur),
   'reciprocal_actual_actor_top1':sum(all(z['native_requested_actor_top1'] for z in p.values()) for p in paired.values()),
   'positive_support_singleton':sum(x['native_positive_support']==1 for x in cur),
   'reciprocal_physical_actor_source_positive':sum(all(z['asked_actor_source_positive'] for z in p.values()) for p in paired.values()),
   'reciprocal_full_greedy_BPE_pairs':sum(all(z['original_actual_greedy']==z['original_correct_BPE'] for z in p.values()) for p in paired.values()),
   'ordinary4_masked_BPE_loss_sum':sum(ordinary[arm,i]['original_masked_BPE_loss'] for i in range(4)),
   'ordinary4_correct_BPE':sum(ordinary[arm,i]['actual_native_greedy']==ordinary[arm,i]['original_BPE_target'] for i in range(4)),
  }
  reported=next(x for x in cases if x['stage']=='AR028N_ORIGINAL_NATIVE_EVAL_SUMMARY'
    and x['arm']==arm and x['phase']==phase)
  for field,val in calc.items():
   need(reported[field]==val,'native per-case exact independent original score/greedy/ordinary aggregate '+field)
  summaries[arm]=calc
 need(summaries['frozen_shift8']['actual_original_BPE_loss_sum']==
   (45110765 if topo=='ring1' else 46063347) and
   summaries['adam_true_original_BPE']['actual_original_BPE_loss_sum']==
   (43723455 if topo=='ring1' else 44406965),
   'exact native original AR028f reproducibility pinned earlier verified experiment')
 guard={}
 for arm in ARMS:
  x=summaries[arm]
  guard[arm]={
   'two_correct_reciprocal_source_pairs':x['reciprocal_actual_actor_top1']>=2,
   'later_presented_correct_generated_BPE':x['later_presented_correct_greedy_BPE']>=1,
   'complete_generated_reciprocal_pair':x['reciprocal_full_greedy_BPE_pairs']>=1,
   'original_ordinary4_nondegradation':x['ordinary4_masked_BPE_loss_sum']<=
      (5223808 if topo=='ring1' else 5226209)}
 return {'topology':topo,'native_raw_sha256':hashf(path),
   'original_BPTT_sha256':hashf(source_path),
   'original_parameter_export_sha256':hashf(param_path) if param_path else None,
   'records':len(cases),
   'frozen_gradient_rederivation_and_counterfactual_contrast_exact':True,
   'direct_signed_parameter_direction_exactly_reconstructed':params is not None,
   'summaries':summaries,'gates':guard,
   'actual_native_parameter_updates':{
      arm:{'operator':x['operator'],'WQ_changed':x['actual_WQ_changed_coordinates'],
           'WK_changed':x['actual_WK_changed_coordinates'],
           'WQ_gradient_dot_update':x['original_WQ_gradient_dot_update'],
           'WK_gradient_dot_update':x['original_WK_gradient_dot_update']}
      for arm,x in steps.items()},
   'no_source_index_training_or_model_promotion':True}
if __name__=='__main__':
 need(len(sys.argv)==7,'usage audit.py new_ring1 new_ring7 old_f1 old_f7 param1 param7')
 reports={}
 for i,t in enumerate(('ring1','ring7')):
  reports[t]=actual(sys.argv[1+i],sys.argv[3+i],None if sys.argv[5+i]=='-' else sys.argv[5+i],t)
 print(json.dumps({'schema':'ar028n/actual-native-WQWK-parameter-gradient-transport/1',
  'status':'PASS','scope':'full real 11264D original WQWK batch gradient, counterfactual true-wrong, actual native parameter deltas, original complete source-QK margin/greedy and ordinary4; saved-only, no independent optimizer neural forward',
  'runs':reports},indent=2,sort_keys=True))
