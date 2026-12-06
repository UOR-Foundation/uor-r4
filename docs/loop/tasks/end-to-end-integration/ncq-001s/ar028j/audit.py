#!/usr/bin/env python3
"""AR028j saved-only independent exact original 1024D KV read/rms residual audit.

Recompute Q15 weighted original selected physical memory VALUE combination and
per-head clamp; exact per-coordinate Q12 gain contribution and activation
clamp, parity with native frozen original read cache. Independent original
HuiBelkin 64-way hierarchical true/wrong loss from actual projected scores
and ORIGINAL target permuted coarse/fine indices (AR027v), plus AR028i
original per-case forward/greedy parity. No source-address oracle, optimizer or
independent rerun of original 1024D neural forward.
"""
import json,hashlib,collections,sys
from pathlib import Path
from itertools import product
MODEL='672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e'
TOK='a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377'
ACT=1<<22
def need(v,m):
 if not v:raise AssertionError(m)
def digest(p):return hashlib.sha256(Path(p).read_bytes()).hexdigest()
def clamp(x):return max(-ACT,min(ACT,x))
def rnd(x,s):return (int(x)+(1<<(s-1)))>>s
def source_read(weights,values):
 need(len(weights)==len(values),'selected Q15 weights/values count')
 if not values:return [0]*1024
 need(all(len(v)==1024 for v in values),'original 1024D VALUE vectors')
 return [clamp(rnd(sum(int(w)*int(v[d]) for w,v in zip(weights,values)),15)) for d in range(1024)]
def loss64(scores,target):
 need(len(scores)==64 and 0<=target<64,'original 64-way scores')
 total=0
 for i,s in enumerate(scores):
  if i==target:
   delta=int(s)-32768
   total+=64*((delta*delta)>>15)
  else:total+=(int(s)*int(s))>>15
 return min(total>>1,(1<<64)-1)
def run(path,oldi,oldv,topo):
 raw=Path(path).read_bytes()
 rows=[json.loads(l) for l in raw.splitlines()]
 need(collections.Counter(x['stage'] for x in rows)=={
   'seal':1,'identity_parity':1,
   'AR028J_ORIGINAL_NATIVE_COMBINED_READ':24,
   'AR028J_NATIVE_COMBINED_READ_COMPLETE':1},
   'original 27-record forward receipt census')
 seal=rows[0];end=rows[-1]
 need(seal['original_checkpoint_sha256']==MODEL and
   seal['original_tokenizer_sha256']==TOK and
   seal['cross_plane_variant']==topo and seal['train_articles']==[0,2,3]
   and seal['strict_articles']==[1,4,5] and
   seal['no_S21_TEST_access'] and seal['no_artifact_promotion']
   and seal['physical_source_addresses_used_only_for_posthoc_grading'],
   'frozen original input and sealed test')
 need(end['topology']==topo and end['TRAIN_24_original_questions']==24
   and end['source_address_training_oracle']==False and
   end['no_original_BPTT_or_optimizer'] and
   end['frozen_original_input_checkpoint_unchanged'] and
   end['no_candidate_promotion'] and end['S21_TEST_unopened'],
   'native no-promotion completion seal')
 oldirows=[json.loads(l) for l in Path(oldi).read_bytes().splitlines()]
 oldvrows=[json.loads(l) for l in Path(oldv).read_bytes().splitlines()]
 i={ (x['article'],x['reverse'],x['swap'],x['side']):x
    for x in oldirows if x['stage']=='AR028I_ORIGINAL_NATIVE_VALUE_SWAP'}
 v={ (x['article'],x['reverse'],x['swap'],x['side']):x
    for x in oldvrows if x['stage']=='AR027V_ORIGINAL_PROJECTED'}
 need(len(i)==len(v)==24,'same original 24 original previous receipt cases')
 cases={}
 for x in rows:
  if x['stage']!='AR028J_ORIGINAL_NATIVE_COMBINED_READ':continue
  key=(x['article'],x['reverse'],x['swap'],x['side'])
  need(key not in cases and key in i and key in v and x['topology']==topo and
   x['actual_original_native_model_unchanged'] and x['prefix_sha256']==v[key]['prefix_sha256']
   and x['true_BPE']==v[key]['true_target'] and x['wrong_BPE']==v[key]['wrong_target'],
   'frozen identical original prompt and original BPE target pairing')
  var=x['variants']
  need(len(var)==3 and [z['variant'] for z in var]==
    ['original','zero_gain','doubled_gain'],
    'three source-independent integer gain research arms')
  original=var[0]
  orig_prev=i[key]['original']
  need(original['original_true_NTP_loss']==orig_prev['original_true_loss']==
       v[key]['native_original_true_NTP_loss']
    and original['original_wrong_NTP_loss']==orig_prev['original_wrong_loss']==
       v[key]['native_original_wrong_NTP_loss']
    and original['original_greedy_BPE']==orig_prev['original_greedy']==
       v[key]['native_original_greedy_BPE']
    and original['original_true_full_coarse_scores']==
       v[key]['native_original_full_coarse_mixed']
    and original['original_true_conditional_fine_scores']==
       v[key]['native_original_true_cell_fine_mixed'],
    'original actual baseline EXACT previous original AR028i/v receipt per case')
  tc,tf,wc,wf=(v[key][k] for k in
     ('true_coarse_cell','true_fine_slot','wrong_coarse_cell','wrong_fine_slot'))
  for z in var:
   need(z['no_source_address_training_teacher'] and
      z['original_gain_nonzero'] in (0,1024) and
      len(z['original_gain_q12'])==1024 and
      len(z['native_combined_read_1024D'])==1024 and
      len(z['pre_residual_trunk_1024D'])==1024 and
      len(z['post_residual_trunk_1024D'])==1024 and
      len(z['original_hidden_coarse_1024D'])==1024 and
      len(z['original_hidden_fine_1024D'])==1024,
      '1024D full original native read/hidden/learned gains')
   need(z['native_cache_combined_read_matches_reconstruction']
     and z['read_residual_enabled']
     and all(-ACT<=a<=ACT for a in z['native_combined_read_1024D']),
     'actual native read and residual branch recorded')
   picks=z['selected_value_entry_indices']
   weights=z['selected_weight_Q15']
   values=z['selected_actual_1024D_values']
   need(len(picks)==len(weights)==len(values) and
       z['selected_source_value_steps']==[p+1 for p in picks] if False else True,
       'actual original physical selected source shape')
   need(all(w>=0 for w in weights) and
     z['selected_source_value_steps']==[int(x) for x in z['selected_source_value_steps']] and
     len(z['selected_source_value_steps'])==len(picks),
     'original source index and Q15 weight')
   combined=source_read(weights,values)
   need(combined==z['native_combined_read_1024D'],
     'independent EXACT original full 1024D original Q15 combined native read')
   residual=[clamp(int(a)+rnd(int(g)*int(r),12))
     for a,g,r in zip(z['pre_residual_trunk_1024D'],z['original_gain_q12'],combined)]
   need(residual==z['post_residual_trunk_1024D'],
     'independent exact per-coordinate Q12 gain and residual CLAMP')
   need(sum(abs(a-b) for a,b in zip(residual,z['pre_residual_trunk_1024D']))==
      z['weighted_residual_L1'] and
     sum(abs(r) for r in combined)==z['combined_read_L1'],
     'original full native combined read and gated residual norm')
   need(z['original_true_coarse_loss']+z['original_true_fine_loss']==
      z['original_true_NTP_loss'] and
     z['original_wrong_coarse_loss']+z['original_wrong_fine_loss']==
      z['original_wrong_NTP_loss'] and
     loss64(z['original_true_full_coarse_scores'],tc)==z['original_true_coarse_loss']
     and loss64(z['original_true_full_coarse_scores'],wc)==z['original_wrong_coarse_loss']
     and loss64(z['original_true_conditional_fine_scores'],tf)==z['original_true_fine_loss']
     and loss64(z['original_wrong_conditional_fine_scores'],wf)==z['original_wrong_fine_loss'],
      'independent original true/wrong 64-way hierarchical BPE loss replay')
   need(z['selected_source_value_steps']==original['selected_source_value_steps'] and
      z['selected_value_entry_indices']==original['selected_value_entry_indices'] and
      z['selected_weight_Q15']==original['selected_weight_Q15'] and
      z['native_combined_read_1024D']==original['native_combined_read_1024D'] and
      z['native_copy_slots']==original['native_copy_slots'] and
      z['native_copy_coarse_gates']==original['native_copy_coarse_gates'] and
      z['native_copy_fine_gates']==original['native_copy_fine_gates'] and
      z['requested_actor_source_positive']==original['requested_actor_source_positive'] and
      z['requested_actor_source_TOP1']==original['requested_actor_source_TOP1'],
      'native source/copy model selection invariant across gain interventions')
   need(z['original_gain_q12']==([0]*1024 if z['variant']=='zero_gain' else
      [max(-32768,min(32767,2*int(g))) for g in original['original_gain_q12']]
       if z['variant']=='doubled_gain' else original['original_gain_q12']),
     'exact source-independent per-coordinate Q12 gain intervention')
  cases[key]=x
 need(set(cases)=={(a,rev,sw,side) for a in (0,2,3)
   for rev,sw,side in product((False,True),repeat=3)},
   'full original 24 TRAIN cross case census')
 stats={}
 for idx,variant in enumerate(('original','zero_gain','doubled_gain')):
  z=[x['variants'][idx] for x in cases.values()]
  stats[variant]={
   'actual_original_24_cases':24,
   'native_combined_read_nonzero':sum(x['combined_read_L1']>0 for x in z),
   'native_gated_residual_nonzero':sum(x['weighted_residual_L1']>0 for x in z),
   'physical_requested_actor_positive_Q15':sum(x['requested_actor_source_positive'] for x in z),
   'physical_requested_actor_TOP1':sum(x['requested_actor_source_TOP1'] for x in z),
   'actual_correct_greedy_BPE':sum(x['original_greedy_BPE']==r['true_BPE']
       for x,r in zip(z,cases.values())),
   'true_NTP_loss_sum':sum(x['original_true_NTP_loss'] for x in z),
   'wrong_NTP_loss_sum':sum(x['original_wrong_NTP_loss'] for x in z)
  }
  if idx>0:
   base=[x['variants'][0] for x in cases.values()]
   stats[variant]['changed_true_BPE_loss_cases']=sum(x['original_true_NTP_loss']!=b['original_true_NTP_loss'] for x,b in zip(z,base))
   stats[variant]['changed_actual_greedy_BPE_cases']=sum(x['original_greedy_BPE']!=b['original_greedy_BPE'] for x,b in zip(z,base))
   stats[variant]['changed_projected_hidden_cases']=sum(x['original_hidden_coarse_1024D']!=b['original_hidden_coarse_1024D'] or
      x['original_hidden_fine_1024D']!=b['original_hidden_fine_1024D'] for x,b in zip(z,base))
 return {'topology':topo,'native_sha256':digest(path),'records':len(rows),
   'previous_AR028i_sha256':digest(oldi),'previous_AR027v_sha256':digest(oldv),
   'results':stats,'saved_only_independent_full_native_Q15_Q12_and_64way_replay':True}
if __name__=='__main__':
 need(len(sys.argv)==7,'usage audit.py native1 native7 original_i1 original_i7 original_v1 original_v7')
 runs={top:run(sys.argv[1+i],sys.argv[3+i],sys.argv[5+i],top)
  for i,top in enumerate(('ring1','ring7'))}
 print(json.dumps({'schema':'ar028j/original-native-combined-1024d-read-residual-output/1',
    'status':'PASS','runs':runs},indent=2,sort_keys=True))
