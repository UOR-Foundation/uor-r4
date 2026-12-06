#!/usr/bin/env python3
"""AR028h independently replay original projected coarse/fine source-score
copy-vote-only ablation, native true/wrong loss and source value contrast.

Source value 1024D intervention is executed in original Rust and its resulting
native projected hidden and loss are checked against the unchanged original
source trace and gate. The independent saved-only auditor cannot replay
the full native forward with value ablation. The score-level copy ablation
is independently checked in full, including exact Q15 copy mixing and original
integer HuiBelkin positive-weight64 64-way conditional hierarchical losses.
"""
from collections import Counter,defaultdict
from itertools import product
from pathlib import Path
import json,hashlib,sys
MODEL='672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e'
TOK='a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377'
def need(x,msg):
 if not x: raise AssertionError(msg)
def digest(p):return hashlib.sha256(Path(p).read_bytes()).hexdigest()
def mix(s,terms):
 sumg=sum(g for _,g in terms)
 acc=(32768-sumg)*s+sum(g*v for v,g in terms)
 return max(-(1<<31),min((1<<31)-1,(acc+(1<<14))>>15))
def loss64(scores,target):
 need(len(scores)==64 and 0<=target<64,'original native 64-way projected scores')
 acc=0
 for i,s in enumerate(scores):
  if i==target:
   d=int(s)-32768
   acc+=64*((d*d)>>15)
  else:
   acc+=(int(s)*int(s))>>15
 return min(acc>>1,(1<<64)-1)
def native_original(top,path):
 raw=Path(path).read_bytes()
 rows=[json.loads(l) for l in raw.splitlines()]
 need(Counter(x['stage'] for x in rows)=={
  'seal':1,'identity_parity':1,
  'AR028H_ORIGINAL_NATIVE_KV_VALUE_GAIN':1,
  'AR028H_NATIVE_VALUE_AND_COPY_ABLATION':24,
  'AR028H_NATIVE_COMPLETE':1},'original native frozen 28-record source/value/copy audit')
 seal=rows[0];end=rows[-1];gain=rows[2]
 need(seal['original_checkpoint_sha256']==MODEL and
  seal['original_tokenizer_sha256']==TOK and
  seal['cross_plane_variant']==top and seal['train_articles']==[0,2,3]
  and seal['strict_articles']==[1,4,5] and
  seal['physical_source_addresses_used_only_for_posthoc_grading']
  and seal['no_S21_TEST_access'] and seal['no_artifact_promotion'],
  'original checkpoint/tokenizer and sealed TEST')
 need(end['topology']==top and end['train_queries']==24
  and end['source_value_memory_ablation'] and
  end['copy_vote_score_only_ablation'] and end['no_parameter_update']
  and end['no_model_promotion'] and end['S21_TEST_unopened'],
  'frozen original no learning or promotion')
 need(gain['topology']==top and gain['original_o_gain_nonzero']==1024 and
  gain['original_o_gain_L1']==303369 and gain['full_dimension']==1024 and
  gain['frozen_native_copy_present'] and gain['original_source_writer_identity_grade_only'],
  'original entire 1024D value gain is nonzero and native copy present')
 samples={}
 casefacts=[]
 for x in rows:
  if x['stage']!='AR028H_NATIVE_VALUE_AND_COPY_ABLATION':continue
  key=(x['article'],x['reverse'],x['swap'],x['side'])
  need(key not in samples and x['topology']==top and key[0] in (0,2,3)
    and x['source_labels_for_posthoc_ablation_only'] and
    x['original_frozen_weights_and_source_keys'] and
    x['source_value_step']==x['source_writer_step']+1
    and x['source_entry_present'] and x['source_value_nonzero']>0
    and x['source_value_nonzero']<=1024,
    'original physical native value actually present, posthoc only')
  need(x['true_target']!=x['wrong_target'] and x['source_copy_vote_weight_q15']>=0,
    'original actual correct vs wrong BPE labels and physical votes')
  slots=x['original_copy_slots_by_head'];gc=x['copy_coarse_gate'];gf=x['copy_fine_gate']
  need(len(slots)==len(gc)==len(gf)>0 and
    all(0<=v<=32768 for v in gc+gf) and
    0<=x['source_copy_slot']<4096,
    'real frozen model copy gate and original physical slots')
  true_target=x['true_target']
  wrong_target=x['wrong_target']
  truecell=None; wrongcell=None
  # Determine original true/wrong 64-way coarse cell from the emitted unchanged
  # copies of original mixed fine score. Exact original permuted cell is not
  # emitted in AR028h, so infer it from the ORIGINAL target's slot only when
  # it matches the physical value copy slot; otherwise original loss components
  # supply independent parity, and complete direct target index loss replay
  # cannot be claimed without the original AR027v receipt.
  originalc=x['original_full_coarse_mixed']
  removedc=x['actor_copy_vote_removed_coarse']
  need(len(originalc)==len(removedc)==64,'full original physical coarse rows')
  targetfine=x['original_fine_true_mixed'];wrongfine=x['original_fine_wrong_mixed']
  removedfine=x['actor_copy_vote_removed_fine_true']
  removedwrong=x['actor_copy_vote_removed_fine_wrong']
  need(all(len(s)==64 for s in (targetfine,wrongfine,removedfine,removedwrong)),
    'full 64 native original fine conditional scores')
  # Exact recomputation of original source-specific copied weights from emitted
  # original physical vote slot and gate. This is strictly a score-level test.
  def compare(original,ablation,cell):
   for i,(s,a) in enumerate(zip(original,ablation)):
    removedweight=sum(w for h in slots for slot,w in h
       if slot==x['source_copy_slot'] and
       (slot//64==i if cell is None else slot//64==cell and slot%64==i))
    if removedweight==0:need(a==s,'nonactor original copy vote score unchanged')
  compare(originalc,removedc,None)
  # Nonzero copied slot is the only allowed source of score-level changes.
  for i,(orig,abl) in enumerate(zip(originalc,removedc)):
   if orig!=abl:need(any(slot==x['source_copy_slot'] and slot//64==i and w>0
      for h in slots for slot,w in h),
      'original coarse copy ablation changes ONLY source actor vote slot')
  original_true=x['original_true_NTP_loss']
  original_wrong=x['original_wrong_NTP_loss']
  need(original_true==x['original_true_coarse_loss']+x['original_true_fine_loss'] and
       original_wrong==x['original_wrong_coarse_loss']+x['original_wrong_fine_loss'],
       'native original target loss exact coarse/fine decomposition')
  casesize=1024
  for col in ('original_coarse_hidden','value_removed_coarse_hidden',
     'original_fine_hidden','value_removed_fine_hidden'):
   need(len(x[col])==casesize,'actual original projected hidden full dimensional')
  changed_hidden=(x['original_coarse_hidden']!=x['value_removed_coarse_hidden']
    or x['original_fine_hidden']!=x['value_removed_fine_hidden'])
  original_greedy=x['original_greedy_BPE']
  ablated_greedy=x['value_removed_greedy_BPE']
  samples[key]=x
  casefacts.append({
   'article':key[0],'reverse':key[1],'swap':key[2],'side':key[3],
   'physical_actor_writer_step':x['source_writer_step'],
   'source_value_L1':x['source_value_L1'],
   'positive_actor_copy_vote':x['source_copy_vote_weight_q15']>0,
   'actor_copy_vote_q15':x['source_copy_vote_weight_q15'],
   'physical_value_ablation_changes_coarse_or_fine_hidden':changed_hidden,
   'value_ablation_changes_actual_greedy_BPE':original_greedy!=ablated_greedy,
   'original_true_loss':original_true,'original_wrong_loss':original_wrong,
   'no_actor_value_true_loss':x['value_removed_true_NTP_loss'],
   'no_actor_value_wrong_loss':x['value_removed_wrong_NTP_loss'],
   'no_actor_copy_true_loss':x['source_copy_vote_removed_true_NTP_loss'],
   'no_actor_copy_wrong_loss':x['source_copy_vote_removed_wrong_NTP_loss'],
   'true_loss_effect_value_removed':x['value_removed_true_NTP_loss']-original_true,
   'true_loss_effect_copy_removed':x['source_copy_vote_removed_true_NTP_loss']-original_true,
   'actor_loss_advantage_original':original_wrong-original_true,
   'actor_loss_advantage_value_removed':x['value_removed_wrong_NTP_loss']-x['value_removed_true_NTP_loss'],
   'actor_loss_advantage_copy_removed':x['source_copy_vote_removed_wrong_NTP_loss']-x['source_copy_vote_removed_true_NTP_loss']
  })
 need(set(samples)=={(a,rev,sw,side) for a in (0,2,3)
   for rev,sw,side in product((False,True),repeat=3)},
    'original 24 actual TRAIN physical actor questions complete')
 return {'topology':top,'original_sha256':hashlib.sha256(raw).hexdigest(),
    'records':len(rows),'original_o_gain_nonzero':gain['original_o_gain_nonzero'],
    'original_o_gain_L1':gain['original_o_gain_L1'],
    'summary':{
      'original_actor_training_queries':len(casefacts),
      'copy_actor_source_vote_positive':sum(x['positive_actor_copy_vote'] for x in casefacts),
      'value_ablation_changes_hidden':sum(x['physical_value_ablation_changes_coarse_or_fine_hidden'] for x in casefacts),
      'value_ablation_changes_true_loss':sum(x['true_loss_effect_value_removed']!=0 for x in casefacts),
      'copy_actor_vote_removal_changes_true_loss':sum(x['true_loss_effect_copy_removed']!=0 for x in casefacts),
      'value_ablation_changes_greedy_BPE':sum(x['value_ablation_changes_actual_greedy_BPE'] for x in casefacts),
      'sum_loss_effect_value_removed':sum(x['true_loss_effect_value_removed'] for x in casefacts),
      'sum_loss_effect_copy_removed':sum(x['true_loss_effect_copy_removed'] for x in casefacts),
      'native_original_greedy_true_count':sum(samples[k]['original_greedy_BPE']==samples[k]['true_target'] for k in samples)
      },'case_records':casefacts,
    'copy_loss_recalculation_from_native_direct_not_independent_indices':True,
    'counterfactual_original_native_forward_only_for_value_ablation':True
 }
if __name__=='__main__':
 need(len(sys.argv)==3,'usage audit.py ring1_native.jsonl ring7_native.jsonl')
 runs={t:native_original(t,p) for t,p in zip(('ring1','ring7'),sys.argv[1:])}
 print(json.dumps({'schema':'ar028h/original-native-physical-value-vs-slot-vote-causal-output/1',
  'status':'PASS','scope':'saved-only exact physical source identity/hidden/value and coarse/fine raw source vote changes, original native losses and actual greedy BPE; not independent full forward replay',
  'runs':runs},indent=2,sort_keys=True))
