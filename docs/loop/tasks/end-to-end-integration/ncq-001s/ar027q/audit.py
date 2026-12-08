#!/usr/bin/env python3
"""AR027q independently recalculate real native readout dr dot physical actor
values and original integer Q/K scores from saved full 1024D and 64D vectors.
Physical actor writer addresses used only in posthoc grading.
Does not replay BPTT, update parameters or change native source selection.
"""
import json,sys,collections,hashlib,statistics,math
from pathlib import Path
MODEL='672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e'
TOK='a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377'
def require(c,m):
 if not c:raise AssertionError(m)
def round_native(value,shift):
 return (value+(1<<(shift-1)))>>shift
def score64(q,k):
 return max(-(1<<31),min((1<<31)-1,round_native(sum(x*y for x,y in zip(q,k)),18)))
def dot(a,b):return sum(x*y for x,y in zip(a,b))
def run(path,topology):
 raw=Path(path).read_bytes()
 rows=[json.loads(x) for x in raw.splitlines()]
 require(collections.Counter(x['stage'] for x in rows)=={
    'seal':1,'identity_parity':1,'AR027Q_ORIGINAL_PRECENTER':48,
    'AR027Q_PRECENTER_COMPLETE':1},'native 51-row original frozen stage census')
 seal=rows[0]
 require(seal['cross_plane_variant']==topology and
    seal['original_checkpoint_sha256']==MODEL and
    seal['original_tokenizer_sha256']==TOK,'original frozen input hashes')
 require(seal['train_articles']==[0,2,3] and
    seal['strict_articles']==[1,4,5] and
    seal['no_S21_TEST_access'] and seal['no_artifact_promotion'],
    'original TRAIN partition and sealed Test')
 end=rows[-1]
 require(end['topology']==topology and
    end['frozen_checkpoint_unchanged'] and end['source_positions_grading_only']
    and end['S21_TEST_unopened'] and end['no_model_promotion'],'original no-promotion seal')
 cases=[x for x in rows if x['stage']=='AR027Q_ORIGINAL_PRECENTER']
 bycase={}
 for c in cases:
  require(c['article'] in (0,2,3) and
    c['source_addresses_posthoc_grading_only'] and
    c['original_gradients_not_modified'],'TRAIN and oracle veto')
  key=(c['article'],c['reverse'],c['swap'],c['side'],c['wrong_target_control'])
  require(key not in bycase,'24 cases x paired correct/wrong')
  require(c['actual_target_BPE']==(c['other_original_BPE'] if
    c['wrong_target_control'] else c['correct_original_BPE']),'original correct/wrong supervised token')
  require(c['correct_original_BPE']!=c['other_original_BPE'],'nontrivial wrong target')
  probes=c['probes']
  require(len(probes)==1,'one actually active supervised native read per case')
  p=probes[0]
  dim=p['model_dim']
  require(dim==1024 and len(p['dr'])==dim and
    len(p['actor0_value'])==len(p['actor1_value'])==dim,'full 1024D original value gradient')
  require(len(p['query64'])==len(p['actor0_key64'])==len(p['actor1_key64'])==64,
    'actual original full 64D QK')
  assert p['actor0_writer_step']==p['actor0_value_step']-1
  assert p['actor1_writer_step']==p['actor1_value_step']-1
  require(all(w<p['read_step'] for w in
    [p['actor0_writer_step'],p['actor1_writer_step']]),'source physical causality')
  k=p['positive_support']
  assert 1<=k<=len(p['selected_writer_steps'])<=8
  require(len(p['selected_writer_steps'])==len(p['selected_weights_q15']),
    'original forward physical score selection inventory')
  require(all(x>0 for x in p['selected_weights_q15'][:k]) and
    all(x==0 for x in p['selected_weights_q15'][k:]),'native positive sparsemax support')
  raw0=dot(p['dr'],p['actor0_value'])
  raw1=dot(p['dr'],p['actor1_value'])
  require(raw0==p['actor0_raw_dr_dot_value'] and raw1==p['actor1_raw_dr_dot_value'],
    'independent 1024D original dr dot both physical actor U')
  d0=round_native(raw0,15);d1=round_native(raw1,15)
  require(d0==p['actor0_rounded_read_dp'] and
    d1==p['actor1_rounded_read_dp'],'original 15-bit rounded read dp')
  s0=score64(p['query64'],p['actor0_key64'])
  s1=score64(p['query64'],p['actor1_key64'])
  require(s0==p['actor0_qk_score'] and s1==p['actor1_qk_score'],
    'exact original 64D QK physical score')
  bycase[key]={'case':c,'probe':p,'value_difference_raw':raw0-raw1,
    'read_difference':d0-d1,'qk_difference':s0-s1,
    'actor_relative_read_direction':(d0-d1)*(1 if c['side']==0 else -1),
    'value_difference_nonzero':p['actor0_value']!=p['actor1_value']}
 require(len(bycase)==48 and len({k[:4] for k in bycase})==24,'complete 24 paired original inputs')
 count=collections.Counter()
 details=[]
 for key in sorted({k[:4] for k in bycase}):
  c=bycase[key+(False,)];w=bycase[key+(True,)]
  p=c['probe'];q=w['probe']
  require(c['case']['prefix_sha256']==w['case']['prefix_sha256'] and
    p['query64']==q['query64'] and
    p['actor0_key64']==q['actor0_key64'] and
    p['actor1_key64']==q['actor1_key64'] and
    p['actor0_value']==q['actor0_value'] and
    p['actor1_value']==q['actor1_value'],'target cannot change frozen original causal geometry')
  for field in ('positive_support','selected_writer_steps','selected_weights_q15'):
   require(p[field]==q[field],'original forward selection must not change with target')
  right=c['actor_relative_read_direction']
  wrong=w['actor_relative_read_direction']
  item={'article':key[0],'reverse':key[1],'swap':key[2],
   'side':key[3],'native_value_dim':p['model_dim'],
   'source0_writer_step':p['actor0_writer_step'],
   'source1_writer_step':p['actor1_writer_step'],
   'correct_target_read_difference':c['read_difference'],
   'wrong_target_read_difference':w['read_difference'],
   'correct_target_actor_relative_direction':right,
   'wrong_target_actor_relative_direction':wrong,
   'correct_target_actor_aligned':right>0,
   'wrong_target_actor_aligned':wrong>0,
   'correct_to_wrong_reverses_direction':right*wrong<0,
   'correct_original_nextBPE_loss':c['case']['original_BPE_NTP_loss'],
   'wrong_original_nextBPE_loss':w['case']['original_BPE_NTP_loss'],
   'physical_source_score_difference':c['qk_difference'],
   'correct_actor_selected_positive':([
      p['actor0_writer_step'],p['actor1_writer_step']][key[3]]
      in p['selected_writer_steps'][:p['positive_support']]),
   'other_actor_selected_positive':([
      p['actor1_writer_step'],p['actor0_writer_step']][key[3]]
      in p['selected_writer_steps'][:p['positive_support']]),
   'protocol_selected_positive':3 in p['selected_writer_steps'][:p['positive_support']],
   'same_physical_writer_values':True}
  details.append(item)
  count['read_aligned_correct_target']+=int(right>0)
  count['read_aligned_wrong_target']+=int(wrong>0)
  count['read_reverses_correct_to_wrong']+=int(right*wrong<0)
  count['correct_source_positive']+=int(item['correct_actor_selected_positive'])
  count['wrong_source_positive']+=int(item['other_actor_selected_positive'])
  count['protocol_prefix_positive']+=int(item['protocol_selected_positive'])
  count['singleton_positive_support']+=int(p['positive_support']==1)
 pairs=collections.defaultdict(dict)
 for d in details:
  pairs[(d['article'],d['reverse'],d['swap'])][d['side']]=d
 require(len(pairs)==12 and all(set(g)=={0,1} for g in pairs.values()),
    '12 paired actor questions and reciprocal actor queries')
 reciprocal=sum(g[0]['correct_target_read_difference']>0 and
                g[1]['correct_target_read_difference']<0 for g in pairs.values())
 count['paired_reciprocal_precenter_read_directions']=reciprocal
 require(all(x['same_physical_writer_values'] for x in details),
    'original value identity frozen between target controls')
 return {'topology':topology,'sha256':hashlib.sha256(raw).hexdigest(),
    'records':len(rows),'paired_cases':len(details),
    'totals':dict(count),'details':details}
if __name__=='__main__':
 require(len(sys.argv)==3,'usage audit.py ring1-native.jsonl ring7-native.jsonl')
 runs=[run(sys.argv[1],'ring1'),run(sys.argv[2],'ring7')]
 require(runs[0]['totals']['read_aligned_correct_target']==12 and
    runs[1]['totals']['read_aligned_correct_target']==12,
    'frozen original actor value-direction baseline')
 print(json.dumps({'schema':'ar027q/actual-native-precenter-actor-readout-direction/1',
    'status':'PASS','scope':'saved-only independently recomputed full 1024D native dr dot U, exact 64D native QK and signed round shifts; no BPTT replay or source teacher',
    'runs':runs},indent=2,sort_keys=True))
