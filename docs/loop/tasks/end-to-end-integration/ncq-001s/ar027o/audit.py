#!/usr/bin/env python3
"""Saved original-native Q15 read/copy derivative and timing audit.
Independently replays exact dp addition and original centered dz arithmetic.
Does not rebuild original native forward model or BPTT.
"""
import json,collections,hashlib,sys
from pathlib import Path
MODEL='672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e'
TOKEN='a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377'
def need(v,msg):
 if not v:raise AssertionError(msg)
def run(path,topo):
 raw=Path(path).read_bytes()
 rows=[json.loads(s) for s in raw.splitlines()]
 census=collections.Counter(x['stage'] for x in rows)
 need(census=={'AR027F_ORIGINAL_NATIVE_CREDIT_TRACE':96,
   'seal':1,'identity_parity':1,'angular_finite_difference_probe':1,
   'AR027F_TRACE_COMPLETE':1},'frozen native stage census')
 seal=rows[0]
 need(seal['original_checkpoint_sha256']==MODEL and seal['original_tokenizer_sha256']==TOKEN
      and seal['cross_plane_variant']==topo,'frozen original input hashes and topology')
 need(seal['train_articles']==[0,2,3] and seal['strict_articles']==[1,4,5]
      and seal['no_S21_TEST_access'],'partition and no sealed TEST')
 need(rows[-1]['frozen_model_unchanged'] and rows[-1]['no_model_promotion'],'original no promotion')
 cases=[x for x in rows if x['stage']=='AR027F_ORIGINAL_NATIVE_CREDIT_TRACE'
  and x['arm']=='conditioned_upstream_original_BPE_train']
 need(len(cases)==24,'24 original TRAIN actor questions')
 need(len({(x['article'],x['reverse'],x['swap'],x['side']) for x in cases})==24,'24 unique original TRAIN actor questions')
 count=collections.Counter()
 cases_out=[]
 for case in cases:
  supervised=[s['step'] for s in case['trace_rows'] if s['final_supervised']]
  # Original mask has exactly one original NTP supervised position.
  need(len(supervised)==1,'exactly one supervised next-BPE loss position')
  final=supervised[0]
  local=collections.Counter()
  for step in case['trace_rows']:
   headrows=step['o_copy_read_timing']
   need(len(headrows)==step['score_groups_processed'],'native read-head census')
   for head in headrows:
    t=head['read_step']
    need(t==step['step'],'cached original forward read step matches backward')
    k=head['positive_support']
    n=head['selected_count']
    need(0<k<=n<=8,'fixed top-k and native sparsemax positive support')
    need(len(head['writer_steps'])==n and len(head['selected_weights_q15'])==n,'native selected writer positions and weights')
    need(all(w<t for w in head['writer_steps']),'physical writer keys causal')
    need(all(w>0 for w in head['selected_weights_q15'][:k]) and
         all(w==0 for w in head['selected_weights_q15'][k:]),'native positive sparsemax weights')
    rd,cp,dp,dz=(head[nm] for nm in ('read_dp','copy_dp','combined_dp','centered_dz'))
    need(len(rd)==len(cp)==len(dp)==len(dz)==k,'original dp arrays restricted to derivative support k')
    need(all(rd[i]+cp[i]==dp[i] for i in range(k)),'independent read plus copy exact identity')
    mean=sum(dp)//k
    need([v-mean for v in dp]==dz,'independent integer floor-mean center')
    need(head['dr_nonzero']>=0,'source trace support')
    need(not head['copy_cursor_nonempty'] or all(v==0 for v in cp),'cursor suppresses copy credit')
    need(head['copy_grad_present'] or all(v==0 for v in cp),'copy absent means no copy gradient')
    need(step['final_supervised'] or t<=final,'causal read and final supervised step')
    count['read_heads']+=1
    local['read_heads']+=1
    if head['dr_nonzero']:
     count['active_dr_groups']+=1
     local['active_dr_groups']+=1
     need(t==final,'readout active only at supervised token step in these original cases')
    if any(rd):count['nonzero_read_dp_groups']+=1;local['nonzero_read_dp_groups']+=1
    if any(cp):count['nonzero_copy_dp_groups']+=1;local['nonzero_copy_dp_groups']+=1
    if any(dp):count['nonzero_combined_dp_groups']+=1;local['nonzero_combined_dp_groups']+=1
    if any(dz):
     count['nonzero_dz_groups']+=1
     count['nonzero_dz_entries']+=sum(v!=0 for v in dz)
     local['nonzero_dz_groups']+=1
     need(k>1,'singleton center impossible nonzero dz')
    if head['copy_cursor_nonempty']:count['nonempty_cursor_groups']+=1
    if head['copy_grad_present']:count['copy_gradient_present_groups']+=1
    if k==1 and any(dp):
     count['nonzero_singleton_dp_groups']+=1
     need(not any(dz),'singleton wipes native score credit')
    if k>1 and any(dp):
     count['active_competing_groups']+=1
   need(sum(sum(v!=0 for v in h['centered_dz']) for h in headrows)==step['dz_nonzero'],
        'native original per-step dz count equals replay')
   need(sum(sum(v!=0 for v in h['combined_dp']) for h in headrows)==step['combined_dp_nonzero'],
        'native per-step dp count equals replay')
  cases_out.append({'article':case['article'],'reverse':case['reverse'],'swap':case['swap'],
       'side':case['side'],'final_supervised_step':final,'counts':dict(local)})
 return {'topology':topo,'sha256':hashlib.sha256(raw).hexdigest(),
  'records':len(rows),'TRAIN_cases':len(cases),
  'totals':dict(count),'cases':cases_out}
if __name__=='__main__':
 need(len(sys.argv)==3,'usage audit.py original-ring1 original-ring7')
 runs=[run(sys.argv[1],'ring1'),run(sys.argv[2],'ring7')]
 need(runs[0]['totals']['nonzero_dz_groups']==5 and runs[1]['totals'].get('nonzero_dz_groups',0)==0,
      'expected differential original frozen source competition')
 print(json.dumps({'schema':'ar027o/native-copy-read-gradient-timing/1',
   'status':'PASS','scope':'saved original native dp/copy/center replay and causal forward read timing; no BPTT reexecution',
   'runs':runs},indent=2,sort_keys=True))
