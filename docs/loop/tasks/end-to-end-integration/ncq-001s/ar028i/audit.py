#!/usr/bin/env python3
"""AR028i independently audit real original native 1024D physical VALUE swap,
two source-independent copy gate arms and original per-case AR028h parity.

Recalculate original 64-way HuiBelkin weighted-square loss for both original
true/wrong target conditional coarse/fine scores using frozen AR027v target
indices. Does NOT rerun full original causal forward or AdamW.
"""
import json,hashlib,sys,collections,statistics
from pathlib import Path
from itertools import product
MODEL="672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
TOK="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
def need(cond,msg):
 if not cond:raise AssertionError(msg)
def digest(p):return hashlib.sha256(Path(p).read_bytes()).hexdigest()
def loss64(scores,target):
 need(len(scores)==64 and isinstance(target,int) and 0<=target<64,'original two-stage 64way scores')
 loss=0
 for i,s in enumerate(scores):
  if i==target:
   d=int(s)-32768
   loss+=64*((d*d)>>15)
  else:
   loss+=(int(s)*int(s))>>15
 return min(loss>>1,(1<<64)-1)
def once(native_path,old_h_path,old_v_path,top):
 rows=[json.loads(l) for l in Path(native_path).read_bytes().splitlines()]
 census=collections.Counter(x['stage'] for x in rows)
 need(census=={'seal':1,'identity_parity':1,'AR028I_ORIGINAL_NATIVE_VALUE_SWAP':24,
    'AR028I_ORIGINAL_NATIVE_SWAP_COMPLETE':1},'native original ring 27-record census')
 seal,end=rows[0],rows[-1]
 need(seal['cross_plane_variant']==top and seal['original_checkpoint_sha256']==MODEL
  and seal['original_tokenizer_sha256']==TOK and seal['train_articles']==[0,2,3]
  and seal['strict_articles']==[1,4,5] and
  seal['no_S21_TEST_access'] and seal['no_artifact_promotion'] and
  seal['physical_source_addresses_used_only_for_posthoc_grading'],
  'original frozen checkpoint and test split')
 need(end['topology']==top and end['original_train_questions']==24 and
  end['two_original_actor_value_branches_per_case'] and
  end['native_original_copy_gate_disabled_diagnostic'] and
  end['original_frozen_bytes_pinned_at_main_input'] and
  end['no_BPTT_no_optimizer'] and end['S21_TEST_unopened'] and end['no_model_promotion'],
  'original no-promotion seal')
 hrows=[json.loads(l) for l in Path(old_h_path).read_bytes().splitlines()]
 vrows=[json.loads(l) for l in Path(old_v_path).read_bytes().splitlines()]
 h={ (x['article'],x['reverse'],x['swap'],x['side']):x for x in hrows
     if x['stage']=='AR028H_NATIVE_VALUE_AND_COPY_ABLATION'}
 v={ (x['article'],x['reverse'],x['swap'],x['side']):x for x in vrows
     if x['stage']=='AR027V_ORIGINAL_PROJECTED'}
 need(len(h)==len(v)==24,'24 original AR028h and AR027v physical cases')
 original={}
 for x in rows:
  if x['stage']!='AR028I_ORIGINAL_NATIVE_VALUE_SWAP':continue
  key=(x['article'],x['reverse'],x['swap'],x['side'])
  need(key not in original and key in h and key in v and
    x['topology']==top and x['original_bpe_only_no_model_promotion'],
    'original native source-swap case')
  need(x['true_BPE']==h[key]['true_target']==v[key]['true_target']
    and x['wrong_BPE']==h[key]['wrong_target']==v[key]['wrong_target']
    and x['prefix_sha256']==v[key]['prefix_sha256'],
    'exact original true/wrong BPE same immutable TRAIN prefix')
  actual=x['original'];disabled=x['copy_disabled']
  need(not actual['copy_disabled'] and disabled['copy_disabled'] and
    actual['copy_mode']=='original_copy_enabled' and
    disabled['copy_mode']=='copy_disabled',
    'separately identified original and copy-disabled branches')
  for r in (actual,disabled):
   need(r['topology']==top if 'topology' in r else True,'topology consistent')
   need(r['article']==x['article'] and r['reverse']==x['reverse'] and
    r['swap']==x['swap'] and r['side']==x['side'] and
    r['source_value_step']==h[key]['source_value_step'],
    'case and actual source address')
   need(r['read_keys_unchanged'] and r['read_source_tokens_unchanged']
     and r['read_copy_votes_unchanged'] and r['posthoc_source_intervention_only']
     and r['original_o_gain_nonzero']==1024 and
     r['source_value_step'] in (r['writer_step0']+1,r['writer_step1']+1) and
     r['other_value_step'] in (r['writer_step0']+1,r['writer_step1']+1) and
     r['source_value_step']!=r['other_value_step'] and
     r['source_entry0']!=r['source_entry1'] and r['actor_value_L1_difference']>0,
     'exact real actor causal memory and 1024D source difference')
   need(r['coarse_hidden_L1_delta']==sum(abs(a-b) for a,b in zip(
       r['original_hidden_coarse'],r['swapped_hidden_coarse'])) and
       r['fine_hidden_L1_delta']==sum(abs(a-b) for a,b in zip(
       r['original_hidden_fine'],r['swapped_hidden_fine'])),
     'independent entire 1024D coarse/fine hidden difference')
   need(all(len(r[f])==1024 for f in (
       'original_hidden_coarse','swapped_hidden_coarse',
       'original_hidden_fine','swapped_hidden_fine')),
     'complete original actual projected 1024D hidden vectors')
   tc,tf,wc,wf=(v[key][field] for field in
      ('true_coarse_cell','true_fine_slot','wrong_coarse_cell','wrong_fine_slot'))
   for prefix in ('original','swapped'):
    coarse=r[f'{prefix}_true_coarse_scores']
    truefine=r[f'{prefix}_true_fine_scores']
    wrongfine=r[f'{prefix}_wrong_fine_scores']
    need(loss64(coarse,tc)==r[f'{prefix}_true_coarse_loss']
      and loss64(truefine,tf)==r[f'{prefix}_true_fine_loss']
      and loss64(coarse,wc)==r[f'{prefix}_wrong_coarse_loss']
      and loss64(wrongfine,wf)==r[f'{prefix}_wrong_fine_loss']
      and r[f'{prefix}_true_coarse_loss']+r[f'{prefix}_true_fine_loss']==r[f'{prefix}_true_loss']
      and r[f'{prefix}_wrong_coarse_loss']+r[f'{prefix}_wrong_fine_loss']==r[f'{prefix}_wrong_loss'],
      'independent original exact signed integer HuiBelkin 64-way coarse/fine true/wrong BPE losses')
  need(actual['original_true_loss']==h[key]['original_true_NTP_loss']==
    v[key]['native_original_true_NTP_loss'] and
    actual['original_wrong_loss']==h[key]['original_wrong_NTP_loss']==
    v[key]['native_original_wrong_NTP_loss'] and
    actual['original_greedy']==h[key]['original_greedy_BPE']==
    v[key]['native_original_greedy_BPE'],
    'original native full forward frozen per-case exact parity with AR028h/v')
  need(actual['original_true_coarse_scores']==v[key]['native_original_full_coarse_mixed'] and
   actual['original_true_fine_scores']==v[key]['native_original_true_cell_fine_mixed'] and
   actual['original_wrong_fine_scores']==v[key]['native_original_wrong_cell_fine_mixed'],
   'original native projected coarse/fine complete score parity')
  # The copied gates are expected to be zero in the isolated control, while
  # selected writer keys and tokens and swapped causal values remain fixed.
  need(all(g==0 for g in disabled['original_copy_coarse_gates']+
      disabled['original_copy_fine_gates']),
   'disabled copy gates exactly all zero')
  need(actual['original_copy_slots']==disabled['original_copy_slots'],
    'copy-disable diagnostic does not change actual source selection')
  need(actual['actor_value_L1_difference']==disabled['actor_value_L1_difference'],
    'the exact same native physical actor value swap is used in both branches')
  need(actual['original_greedy']==x['original']['original_greedy'] and
    disabled['original_greedy']==x['copy_disabled']['original_greedy'],
    'actual native greedy output distinct modes')
  original[key]=x
 need(set(original)=={(a,rev,sw,side) for a in (0,2,3)
     for rev,sw,side in product((False,True),repeat=3)},
     'full original 24 source-value-swapped actor TRAIN cases')
 result={}
 for mode in ('original','copy_disabled'):
  z=[x[mode] for x in original.values()]
  result[mode]={
    'causal_actor_value_swap_hidden_changed':sum(x['coarse_hidden_L1_delta']!=0 or
      x['fine_hidden_L1_delta']!=0 for x in z),
    'causal_actor_value_swap_true_BPE_loss_changed':sum(x['original_true_loss']!=x['swapped_true_loss'] for x in z),
    'causal_actor_value_swap_wrong_BPE_loss_changed':sum(x['original_wrong_loss']!=x['swapped_wrong_loss'] for x in z),
    'causal_actor_value_swap_actual_greedy_changed':sum(x['original_greedy']!=x['swapped_greedy'] for x in z),
    'original_native_correct_greedy_BPE':sum(zx[mode]['original_greedy']==zx['true_BPE'] for zx in original.values()),
    'aggregate_original_true_loss':sum(x['original_true_loss'] for x in z),
    'aggregate_swapped_true_loss':sum(x['swapped_true_loss'] for x in z),
    'true_loss_swap_effect':sum(x['swapped_true_loss']-x['original_true_loss'] for x in z),
    'aggregate_original_wrong_loss':sum(x['original_wrong_loss'] for x in z),
    'aggregate_swapped_wrong_loss':sum(x['swapped_wrong_loss'] for x in z),
    'original_actor_true_loss_better_than_wrong_count':sum(x['original_true_loss']<x['original_wrong_loss'] for x in z),
    'swapped_actor_true_loss_better_than_wrong_count':sum(x['swapped_true_loss']<x['swapped_wrong_loss'] for x in z),
    'source_actor0_copied_slot_positive':sum(x['source0_copy_q15']>0 for x in z),
    'source_actor1_copied_slot_positive':sum(x['source1_copy_q15']>0 for x in z)
  }
  changed=[]
  for key in sorted(original):
   x=original[key][mode]
   if x['original_true_loss']!=x['swapped_true_loss'] or x['original_greedy']!=x['swapped_greedy']:
    changed.append({'article':key[0],'reverse':key[1],'swap':key[2],'side':key[3],
      'true_loss_effect':x['swapped_true_loss']-x['original_true_loss'],
      'wrong_loss_effect':x['swapped_wrong_loss']-x['original_wrong_loss'],
      'original_greedy':x['original_greedy'],'swapped_greedy':x['swapped_greedy'],
      'coarse_hidden_delta_L1':x['coarse_hidden_L1_delta'],
      'fine_hidden_delta_L1':x['fine_hidden_L1_delta']})
  result[mode]['changed_cases']=changed
 return {'topology':top,'native_original_source_sha256':digest(native_path),
   'AR028h_source_sha256':digest(old_h_path),'AR027v_source_sha256':digest(old_v_path),
   'native_original_train_questions':24,
   'copy_mode_result':result,'original_source_labels_posthoc_only':True,
   'independent_64way_loss_kernel_saved_only':True,
   'native_forward_not_replayed_by_Python':True,
   'model_not_promoted':True}
if __name__=='__main__':
 need(len(sys.argv)==7,'usage audit.py native1 native7 prior_h1 prior_h7 prior_v1 prior_v7')
 runs={}
 for i,top in enumerate(('ring1','ring7')):
  runs[top]=once(sys.argv[1+i],sys.argv[3+i],sys.argv[5+i],top)
 print(json.dumps({'schema':'ar028i/actual-original-native-actor-value-swap-and-copy-disabled-output/1',
   'status':'PASS','runs':runs},indent=2,sort_keys=True))
