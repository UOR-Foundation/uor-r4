#!/usr/bin/env python3
"""AR028k independent saved-only original native 64D source competition audit.

Replays *all* original Q18 dot scores, key-norm balanced score, causal
neighbor-key displacement, source-agnostic top8 tie order and exact integer
Q15 sparsemax from actual physical 64D keys and query on all 96 per-ring
case/mode observations. Independently recomputes original HuiBelkin 64-way
true/wrong coarse/fine next-BPE losses and known AR028j shift0 baseline.
Does not rerun full native forward or use writer labels to choose sources.
"""
from pathlib import Path
from collections import Counter,defaultdict
from itertools import product
import math,json,hashlib,sys
MODEL='672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e'
TOK='a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377'
I32MIN=-(1<<31)
I32MAX=(1<<31)-1
def need(x,msg):
 if not x:raise AssertionError(msg)
def clamp32(v):return max(I32MIN,min(I32MAX,v))
def rnd(v,n):return (int(v)+(1<<(n-1)))>>n
def truncdiv(v,d):
 need(d>0,'positive divisor')
 return (abs(v)//d)*(1 if v>=0 else -1)
def dot(q,k):
 need(len(q)==len(k)==64,'true 64D query/key')
 return sum(int(a)*int(b) for a,b in zip(q,k))
def native_score(mode,q,k,prev):
 raw=clamp32(rnd(dot(q,k),18))
 if mode==0:return raw
 if mode==1:return rnd(raw,8)
 if mode==2:
  norm=max(1,math.isqrt(sum(int(x)**2 for x in k)))
  n=clamp32(truncdiv(raw*32768,norm))
  return rnd(n,8)
 if mode==3:
  p=prev if prev is not None else [0]*64
  num=dot(q,[int(a)-int(b) for a,b in zip(k,p)])
  return rnd(clamp32(rnd(num,18)),8)
 raise AssertionError('only four preregistered scoring modes')
def sparsemax(z):
 need(z,'top8 not empty')
 support=1
 support_sum=int(z[0])
 running=0
 for i,zi in enumerate(z):
  running+=int(zi)
  if 32768+(i+1)*int(zi)>running:
   support=i+1
   support_sum=running
 tau=(support_sum-32768)//support
 return [max(0,int(s)-tau) for s in z]
def loss64(scores,target):
 need(len(scores)==64 and 0<=target<64,'original 64-way target')
 acc=0
 for i,s in enumerate(scores):
  if i==target:
   d=int(s)-32768
   acc+=64*((d*d)>>15)
  else:acc+=(int(s)*int(s))>>15
 return min(acc>>1,(1<<64)-1)
def digest(path):return hashlib.sha256(Path(path).read_bytes()).hexdigest()
def run(path,prior,topology):
 rows=[json.loads(l) for l in Path(path).read_bytes().splitlines()]
 need(Counter(r['stage'] for r in rows)=={
  'seal':1,'identity_parity':1,'AR028K_NATIVE_SOURCE_CASE':96,
  'AR028K_NATIVE_ORDINARY4':16,'AR028K_NATIVE_MODE_SUMMARY':4,
  'AR028K_NATIVE_COMPLETE':1},'original 119-record stage census')
 seal=rows[0];end=rows[-1]
 need(seal['cross_plane_variant']==topology and
   seal['original_checkpoint_sha256']==MODEL and
   seal['original_tokenizer_sha256']==TOK and
   seal['train_articles']==[0,2,3] and seal['strict_articles']==[1,4,5]
   and seal['no_S21_TEST_access'] and seal['no_artifact_promotion']
   and seal['physical_source_addresses_used_only_for_posthoc_grading'],
   'original frozen checkpoint, TRAIN and sealed TEST')
 need(end['topology']==topology and end['mode_count']==4
  and end['native_actor_queries_per_mode']==24 and
  end['research_modes_reset'] and end['original_checkpoint_untouched']
  and end['S21_TEST_unopened'] and end['no_training_or_promotion'],
  'native no-promotion and score-mode reset')
 old=[json.loads(l) for l in Path(prior).read_bytes().splitlines()]
 baseline={(x['article'],x['reverse'],x['swap'],x['side']):x
   for x in old if x['stage']=='AR028J_ORIGINAL_NATIVE_COMBINED_READ'}
 need(len(baseline)==24,'prior frozen original 24 actor cases')
 cases={}
 headcount=Counter()
 category_source_rows=[]
 for r in rows:
  if r['stage']!='AR028K_NATIVE_SOURCE_CASE':continue
  key=(r['mode'],r['article'],r['reverse'],r['swap'],r['side'])
  need(key not in cases and
    r['mode'] in (0,1,2,3) and r['article'] in (0,2,3)
    and r['topology']==topology and r['source_labels_posthoc_only']
    and r['true_BPE']!=r['wrong_BPE'],
    'mode/case and opposite target evidence')
  need(r['protocol_entry_step']==4 and
       r['asked_source_entry_step']!=r['other_actor_entry_step'] and
       r['asked_source_entry_step']>=4 and
       r['other_actor_entry_step']>=4,
       'source physical causal steps strictly only posthoc')
  tc=r['true_target_slot']//64
  tf=r['true_target_slot']%64
  wc=r['wrong_target_slot']//64
  wf=r['wrong_target_slot']%64
  coarse=r['mixed_coarse_scores']
  need(r['true_target_slot']//64==tc and
    loss64(coarse,tc)==r['true_original_coarse_loss'] and
    loss64(coarse,wc)==r['wrong_original_coarse_loss'] and
    loss64(r['mixed_true_fine_scores'],tf)==r['true_original_fine_loss'] and
    loss64(r['mixed_wrong_fine_scores'],wf)==r['wrong_original_fine_loss'] and
    r['true_original_coarse_loss']+r['true_original_fine_loss']==r['true_original_NTP_loss'] and
    r['wrong_original_coarse_loss']+r['wrong_original_fine_loss']==r['wrong_original_NTP_loss'],
    'independently calculated original hierarchical true/wrong HuiBelkin loss')
  heads=r['native_heads']
  need(len(heads)>=1,'at least head 0')
  headcount[len(heads)]+=1
  for h,hd in enumerate(heads):
   need(hd['head']==h,'correct native head ordering')
   q=hd['query64'];keys=hd['candidate_key64']
   entries=hd['candidate_entry_indices']
   steps=hd['candidate_entry_steps']
   raw=hd['candidate_raw_q18_score']
   actual=hd['candidate_competition_score']
   need(len(q)==64 and len(keys)==len(entries)==len(steps)==len(raw)==len(actual)
    and len(keys)>0 and entries==list(range(entries[0],entries[-1]+1))
    and all(len(k)==64 for k in keys),
    'full actual Q64 and contiguous candidate physical K64 arrays')
   computed_raw=[clamp32(rnd(dot(q,k),18)) for k in keys]
   need(computed_raw==raw,'all original actual Q18 query x key dot scores')
   recalc=[native_score(r['mode'],q,k,keys[i-1] if i else None)
      for i,k in enumerate(keys)]
   need(recalc==actual,'all original geometric mode source competition scores')
   order=sorted(range(len(actual)),key=lambda i:(-actual[i],i))[:8]
   exp_pick=[entries[i] for i in order]
   z=[actual[i] for i in order]
   p=sparsemax(z)
   need(exp_pick==hd['selected_entry_indices'] and
     z==hd['selected_competition_scores'] and
     p==hd['selected_Q15_weight'] and
     hd['selected_entry_steps']==[steps[i] for i in order],
     'original actual deterministic top8 and exact Q15 sparsemax')
   categories=[0,0,0,0]
   for i,w in zip(order,p):
    if w<=0:continue
    st=steps[i]
    k=0 if st==r['asked_source_entry_step'] else 1 if st==r['other_actor_entry_step'] else 2 if st==4 else 3
    categories[k]+=w
   labels=('asked','other_actor','protocol','other_prefix')
   need(all(hd['posthoc_category_mass_Q15'][label]==categories[i]
      for i,label in enumerate(labels)),
      'actual physical source Q15 weights posthoc categories')
   if h==0:
    need(r['requested_actor_positive_Q15']==(categories[0]>0)
      and r['requested_actor_TOP1']==(hd['selected_entry_steps'][0]==r['asked_source_entry_step'])
      and r['protocol_TOP1']==(hd['selected_entry_steps'][0]==4),
      'actual requested actor positive and top1 physical writer on head0')
    category_source_rows.append({
      'topology':topology,'mode':r['mode'],'article':r['article'],
      'reverse':r['reverse'],'swap':r['swap'],'side':r['side'],
      'asked_Q15':categories[0],'other_actor_Q15':categories[1],
      'protocol_Q15':categories[2],'other_prefix_Q15':categories[3],
      'physical_head0_first_writer_step':hd['selected_entry_steps'][0]-1,
      'actual_greedy_BPE':r['native_greedy_BPE'],
      'true_BPE':r['true_BPE'],'original_true_NTP_loss':r['true_original_NTP_loss']
    })
  if r['mode']==0:
   prev=baseline[(r['article'],r['reverse'],r['swap'],r['side'])]['variants'][0]
   need(r['native_greedy_BPE']==prev['original_greedy_BPE']
     and r['true_original_NTP_loss']==prev['original_true_NTP_loss']
     and r['wrong_original_NTP_loss']==prev['original_wrong_NTP_loss'],
     'frozen original AR028j per-case exact BPE/greedy regression')
  cases[key]=r
 expected={(m,a,rev,sw,side) for m in range(4) for a in (0,2,3)
    for rev,sw,side in product((False,True),repeat=3)}
 need(set(cases)==expected,'four arms x 24 factorial TRAIN cases')
 ordinary={}
 for r in rows:
  if r['stage']!='AR028K_NATIVE_ORDINARY4':continue
  k=(r['mode'],r['index'])
  need(k not in ordinary and r['mode'] in range(4) and
    r['index'] in range(4) and r['not_S21_TEST'],
    'ordinary4 nonsealed case count')
  ordinary[k]=r
 need(len(ordinary)==16,'all 16 ordinary4 source experiments')
 summaries={}
 for m in range(4):
  per=[cases[(m,a,rev,sw,side)] for a in (0,2,3)
     for rev,sw,side in product((False,True),repeat=3)]
  paired=defaultdict(dict)
  for x in per:paired[(x['article'],x['reverse'],x['swap'])][x['side']]=x
  need(len(paired)==12 and all(set(pair)=={0,1} for pair in paired.values()),
    'all 12 original reciprocal passage actor questions')
  one=[r for r in category_source_rows if r['mode']==m]
  actual={
    'cases':24,'reciprocal_pairs':12,
    'asked_positive':sum(x['requested_actor_positive_Q15'] for x in per),
    'asked_TOP1':sum(x['requested_actor_TOP1'] for x in per),
    'protocol_TOP1':sum(x['protocol_TOP1'] for x in per),
    'Q15_mass_asked':sum(x['asked_Q15'] for x in one),
    'Q15_mass_other_actor':sum(x['other_actor_Q15'] for x in one),
    'Q15_mass_protocol':sum(x['protocol_Q15'] for x in one),
    'Q15_mass_other_prefix':sum(x['other_prefix_Q15'] for x in one),
    'reciprocal_asked_TOP1':sum(all(z['requested_actor_TOP1'] for z in x.values()) for x in paired.values()),
    'native_correct_greedy_BPE':sum(x['native_greedy_BPE']==x['true_BPE'] for x in per),
    'reciprocal_correct_greedy_BPE':sum(all(z['native_greedy_BPE']==z['true_BPE'] for z in x.values()) for x in paired.values()),
    'native_true_NTP_sum':sum(x['true_original_NTP_loss'] for x in per),
    'native_wrong_NTP_sum':sum(x['wrong_original_NTP_loss'] for x in per),
    'ordinary4_loss':sum(ordinary[m,j]['native_true_BPE_loss'] for j in range(4)),
    'ordinary4_correct':sum(ordinary[m,j]['actual_greedy']==ordinary[m,j]['target'] for j in range(4))}
  reported=next(x for x in rows if x['stage']=='AR028K_NATIVE_MODE_SUMMARY' and x['mode']==m)
  for k,value in actual.items():
   need(reported[k]==value,'native original independent full case aggregate '+k)
  need(reported['zero_training_original_model'],'original model trained? prohibited')
  summaries[str(m)]=actual
 need(summaries['0']['native_true_NTP_sum']==
    (49551202 if topology=='ring1' else 50434738)
   and summaries['0']['ordinary4_loss']==(5223808 if topology=='ring1' else 5226209)
   and summaries['0']['asked_positive']==(2 if topology=='ring1' else 0),
   'unmodified original original next-BPE and source category baseline')
 need(summaries['1']['native_true_NTP_sum']==
   (45110765 if topology=='ring1' else 46063347),
   'original frozen shift8 native target-loss reference')
 gates={}
 for m in (1,2,3):
  x=summaries[str(m)]
  gates[str(m)]={
   'reciprocal_asked_actor_TOP1_at_least_two':x['reciprocal_asked_TOP1']>=2,
   'complete_reciprocal_generated_BPE':x['reciprocal_correct_greedy_BPE']>=1,
   'any_correct_original_BPE':x['native_correct_greedy_BPE']>=1,
   'ordinary4_nondegradation':x['ordinary4_loss']<=summaries['0']['ordinary4_loss']}
 return {'topology':topology,'actual_raw_native_sha256':digest(path),
   'original_prior_AR028j_sha256':digest(prior),
   'record_count':len(rows),'original_frozen_source_head_count_frequency':dict(headcount),
   'native_score_summaries':summaries,
   'frozen_research_gates':gates,
   'disposition':'RETAIN_ONLY_NO_PROMOTION',
   'case_level_source_weights':category_source_rows}
if __name__=='__main__':
 need(len(sys.argv)==5,'usage audit.py native1 native7 previous_j1 previous_j7')
 runs={}
 for i,top in enumerate(('ring1','ring7')):
  runs[top]=run(sys.argv[1+i],sys.argv[3+i],top)
 print(json.dumps({'schema':'ar028k/native-geometric-source-competition-full-integer-audit/1',
  'status':'PASS',
  'scope':'native original 64D all source Q18, keynorm, causal displacement, deterministic top8, Q15 sparsemax, projected 64-way BPE loss and original greedy parity. No independent full forward',
  'runs':runs},indent=2,sort_keys=True))
