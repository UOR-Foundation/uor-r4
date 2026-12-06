#!/usr/bin/env python3
"""AR027p original native paired correct/wrong next-BPE read/copy gradient audit.
Saved-only exact integer dp and dz independent reconstruction; physical source
addresses posthoc only. No inference or BPTT replay.
"""
import collections,hashlib,json,statistics,sys
from pathlib import Path
MODEL='672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e'
TOK='a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377'
def require(test,message):
 if not test:raise AssertionError(message)
def run(path,topo):
 raw=Path(path).read_bytes()
 rows=[json.loads(line) for line in raw.splitlines()]
 require(collections.Counter(x['stage'] for x in rows)=={
   'AR027P_PAIRED_ORIGINAL_BPE_CREDIT':48,
   'seal':1,'identity_parity':1,'AR027P_PAIRED_CREDIT_COMPLETE':1},
   'native original paired stage census')
 seal=rows[0]
 require(seal['cross_plane_variant']==topo
   and seal['original_checkpoint_sha256']==MODEL
   and seal['original_tokenizer_sha256']==TOK,'original frozen identities')
 require(seal['train_articles']==[0,2,3] and seal['strict_articles']==[1,4,5]
   and seal['no_S21_TEST_access'] and seal['no_artifact_promotion'],
   'original TRAIN partition no sealed test')
 require(rows[-1]['frozen_original_model_unchanged']
   and rows[-1]['S21_TEST_unopened'] and rows[-1]['no_model_promotion'],
   'original frozen final seal')
 cases=[r for r in rows if r['stage']=='AR027P_PAIRED_ORIGINAL_BPE_CREDIT']
 paired={}
 totals=collections.Counter()
 for c in cases:
  require(c['physical_source_addresses_posthoc_grade_only'] and c['native_original_BPTT_only'],
          'original masked BPE no source oracle')
  require(c['target_original_BPE']==(c['other_actor_original_BPE']
          if c['wrong_target_control'] else c['correct_original_BPE']),
          'matched original correct versus deliberately wrong BPE target')
  require(c['correct_original_BPE']!=c['other_actor_original_BPE'],
          'wrong target is actually different')
  require(c['source_actor0_writer_step']==c['source_actor0_value_step']-1
          and c['source_actor1_writer_step']==c['source_actor1_value_step']-1,
          'immutable physical writer lag posthoc')
  key=(c['article'],c['reverse'],c['swap'],c['side'])
  require(c['article'] in (0,2,3),'no strict article used')
  require((key,c['wrong_target_control']) not in paired,'unique original BPE target condition')
  group=[]
  final_steps=[]
  for step in c['steps']:
   if step['final_supervised']:final_steps.append(step['read_step'])
   for h in step['original_read_copy_heads']:
    require(h['read_step']==step['read_step'],'real original read step')
    n=h['selected_count'];k=h['positive_support']
    require(1<=k<=n<=8,'topk and native positive support bounds')
    require(len(h['writer_steps'])==len(h['selected_weights_q15'])==n,
            'physical source selection inventory')
    require(all(w<h['read_step'] for w in h['writer_steps']),'causal writer key earlier than read')
    require(all(w>0 for w in h['selected_weights_q15'][:k]) and
            all(w==0 for w in h['selected_weights_q15'][k:]),'exact positive native support')
    rd,copy,dp,dz=(h[x] for x in ('read_dp','copy_dp','combined_dp','centered_dz'))
    require(len(rd)==len(copy)==len(dp)==len(dz)==k,'dp arrays restricted to original positive support')
    require([rd[i]+copy[i] for i in range(k)]==dp,'native read plus copy exact integer addition')
    mean=sum(dp)//k
    require([x-mean for x in dp]==dz,'native floor-centering exact integer reconstruction')
    require(not h['copy_cursor_nonempty'] or all(v==0 for v in copy),
            'original advancing cursor disables selected copy credit')
    require(h['copy_grad_present'] or all(v==0 for v in copy),
            'copy credit only if native gradient present')
    require(h['dr_nonzero']>=0,'original readout')
    if h['dr_nonzero']>0:
     require(step['final_supervised'],'original loss credit arrives at supervised step')
     group.append(h)
     totals['active_original_dr']+=1
     totals['nonzero_read_dp']+=int(any(rd))
     totals['nonzero_copy_dp']+=int(any(copy))
     totals['nonzero_combined_dp']+=int(any(dp))
     totals['nonzero_centered_dz']+=int(any(dz))
     totals['single_support']+=int(k==1)
  require(len(final_steps)==1 and len(group)==1,'one supervised step, one active original read head')
  paired[(key,c['wrong_target_control'])]=(c,group[0],final_steps[0])
 require(len({k for k,wrong in paired})==24 and len(paired)==48,'original 24 paired cases times two BPE targets')
 diffs=collections.Counter()
 details=[]
 losses={False:0,True:0}
 for key in sorted({key for key,wrong in paired}):
  corr,cp,cf=paired[(key,False)]
  wrong,wp,wf=paired[(key,True)]
  require(corr['original_input_prefix_sha256']==wrong['original_input_prefix_sha256']
    and corr['side']==wrong['side'] and cf==wf,
    'same exact native input and supervised position regardless of target')
  for invariant in ('writer_steps','selected_weights_q15','positive_support','copy_gate_q15'):
   require(cp[invariant]==wp[invariant],
           'target cannot change original physical selection before NTP loss: '+invariant)
  require(cp['copy_cursor_nonempty']==wp['copy_cursor_nonempty']
    and cp['copy_grad_present']==wp['copy_grad_present'],
    'frozen copy architecture')
  losses[False]+=corr['original_BPE_NTP_loss']
  losses[True]+=wrong['original_BPE_NTP_loss']
  d={
   'article':key[0],'reverse':key[1],'swap':key[2],'side':key[3],
   'physical_target_source_writer_step':
       [corr['source_actor0_writer_step'],corr['source_actor1_writer_step']][key[3]],
   'physical_other_source_writer_step':
       [corr['source_actor1_writer_step'],corr['source_actor0_writer_step']][key[3]],
   'active_read_step':cf,'physical_writer_steps':cp['writer_steps'],
   'native_positive_support':cp['positive_support'],
   'correct_original_BPE':corr['correct_original_BPE'],
   'wrong_original_BPE':wrong['target_original_BPE'],
   'original_correct_NTP_loss':corr['original_BPE_NTP_loss'],
   'original_wrong_NTP_loss':wrong['original_BPE_NTP_loss'],
   'correct_read_dp':cp['read_dp'],'wrong_read_dp':wp['read_dp'],
   'correct_copy_dp':cp['copy_dp'],'wrong_copy_dp':wp['copy_dp'],
   'correct_combined_dp':cp['combined_dp'],'wrong_combined_dp':wp['combined_dp'],
   'correct_centered_dz':cp['centered_dz'],'wrong_centered_dz':wp['centered_dz'],
   'read_dp_changes_under_target':cp['read_dp']!=wp['read_dp'],
   'copy_dp_changes_under_target':cp['copy_dp']!=wp['copy_dp'],
   'centered_dz_changes_under_target':cp['centered_dz']!=wp['centered_dz'],
   'target_source_in_positive_support':[
       corr['source_actor0_writer_step'],corr['source_actor1_writer_step']][key[3]]
       in cp['writer_steps'][:cp['positive_support']],
   'other_actor_source_in_positive_support':[
       corr['source_actor1_writer_step'],corr['source_actor0_writer_step']][key[3]]
       in cp['writer_steps'][:cp['positive_support']],
   'protocol_prefix_in_positive_support':3 in cp['writer_steps'][:cp['positive_support']]
  }
  diffs['read_dp_changed']+=int(d['read_dp_changes_under_target'])
  diffs['copy_dp_changed']+=int(d['copy_dp_changes_under_target'])
  diffs['dz_changed']+=int(d['centered_dz_changes_under_target'])
  diffs['positive_support_k1']+=int(cp['positive_support']==1)
  diffs['target_actor_positive']+=int(d['target_source_in_positive_support'])
  diffs['other_actor_positive']+=int(d['other_actor_source_in_positive_support'])
  diffs['protocol_prefix_positive']+=int(d['protocol_prefix_in_positive_support'])
  details.append(d)
 return {'topology':topo,'sha256':hashlib.sha256(raw).hexdigest(),
   'records':len(rows),'paired_cases':24,
   'true_original_next_BPE_loss_correct':losses[False],
   'true_original_next_BPE_loss_wrong':losses[True],
   'target_condition_counts':dict(totals),
   'paired_target_diff_counts':dict(diffs),'paired_details':details}
if __name__=='__main__':
 require(len(sys.argv)==3,'usage audit.py original-ring1 original-ring7')
 runs=[run(sys.argv[1],'ring1'),run(sys.argv[2],'ring7')]
 require(runs[0]['paired_target_diff_counts']['dz_changed']==5
   and runs[1]['paired_target_diff_counts'].get('dz_changed',0)==0,
   'original topology differential native result')
 print(json.dumps({'schema':'ar027p/paired-correct-wrong-original-NTP-credit/1',
   'status':'PASS','scope':'saved-only independently reconstructed original integer read/copy dp and centered dz, causal writer binding and target invariance; not model BPTT replay',
   'runs':runs},indent=2,sort_keys=True))
