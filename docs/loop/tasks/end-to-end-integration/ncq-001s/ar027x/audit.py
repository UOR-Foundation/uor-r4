#!/usr/bin/env python3
"""AR027x independent ORIGINAL native three-way projected-output copy ablation.

Exact saved-only Python checks original AR027v raw/mixed 64-way scores,
original AR027w raw/mixed loss, AR027x raw/gate-only/actual-votes loss,
copy selected slots and coarse/fine Q15 gates, original HuiBelkin64 kernel.
No forward/BPTT replay, no source-address supervision or model intervention.
"""
from pathlib import Path
from collections import Counter
import hashlib,json,sys
MODEL='672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e'
TOK='a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377'
def need(v,m):
 if not v:raise AssertionError(m)
def digest(p):return hashlib.sha256(Path(p).read_bytes()).hexdigest()
def shift(x,s):return (int(x)+(1<<(s-1)))>>s
def mix(raw,copy,gates):
 need(len(copy)==len(gates),'matching head copy and Q15 gate')
 acc=(32768-sum(gates))*int(raw)+sum(int(c)*int(g) for c,g in zip(copy,gates))
 return max(-(1<<31),min((1<<31)-1,shift(acc,15)))
def loss64(score,t):
 need(len(score)==64 and 0<=t<64,'original 64-way head scores')
 acc=0
 for k,v in enumerate(score):
  if k==t:
   d=int(v)-32768
   acc+=64*((d*d)>>15)
  else:
   acc+=(int(v)*int(v))>>15
 return min(acc>>1,(1<<64)-1)
def original_receipts(path,topo,stage):
 rows=[json.loads(l) for l in Path(path).read_bytes().splitlines()]
 if stage=='AR027V_ORIGINAL_PROJECTED':
  counts={'seal':1,'identity_parity':1,stage:24,'AR027V_COMPLETE':1}
 elif stage=='AR027W_ORIGINAL_RUST_HEAD_LOSS_ABLATION':
  counts={'seal':1,stage:24,'AR027W_ABLATION_COMPLETE':1}
 else:
  counts={'seal':1,stage:24,'AR027X_THREE_WAY_COMPLETE':1}
 need(Counter(r['stage'] for r in rows)==counts,stage+' original native row census')
 seal=rows[0]
 need(seal['original_checkpoint_sha256']==MODEL
  and seal['original_tokenizer_sha256']==TOK
  and seal['cross_plane_variant']==topo
  and seal['train_articles']==[0,2,3]
  and seal['strict_articles']==[1,4,5]
  and seal['no_S21_TEST_access'] and seal['no_artifact_promotion'],
  'original no-source-teacher TRAIN-only receipt')
 key=lambda x:(x['article'],x['reverse'],x['swap'],x['side'])
 result={}
 for r in rows:
  if r['stage']!=stage:continue
  k=key(r)
  need(k not in result and k[0] in (0,2,3),'unique actual original TRAIN actor case')
  need(r['topology']==topo,'original native ring')
  result[k]=r
 need(len(result)==24,'24 original actor question cases')
 return rows,result
def audit(pathv,pathw,pathx,topo):
 rv,old=original_receipts(pathv,topo,'AR027V_ORIGINAL_PROJECTED')
 rw,prior=original_receipts(pathw,topo,'AR027W_ORIGINAL_RUST_HEAD_LOSS_ABLATION')
 rx,native=original_receipts(pathx,topo,'AR027X_THREE_WAY_NATIVE_SCORE_ABLATION')
 end=rx[-1]
 need(end['topology']==topo
   and end['original_AR027v_sha256']==digest(pathv)
   and end['original_AR027w_sha256']==digest(pathw)
   and end['actual_original_loss_kind']=='HuiBelkinRescaledSquare { pos_weight_k: 64 }'
   and end['native_original_64way_loss_kernel']=='butterfly_rotor::loss_and_grad_64'
   and end['original_TRAIN_cases']==24 and end['S21_TEST_unopened']
   and end['no_model_promotion'] and end['frozen_model_unchanged'],
   'Rust frozen input hash identity actual 64way loss kernel and exit')
 details=[]
 metric=Counter()
 for key,x in sorted(native.items()):
  v=old[key];prior_w=prior[key]
  need(x['score_ablation_only_not_new_inference'] and
   x['source_labels_posthoc_grading_only'] and
   x['original_v_w_source_loss_parity'] and
   v['source_labels_posthoc_only'] and
   v['original_forward_and_BPTT_unchanged'],
   'actual original research-only score ablation')
  tc=x['original_true_coarse_cell']
  wc=x['original_wrong_coarse_cell']
  tf=x['original_true_fine_slot']
  wf=x['original_wrong_fine_slot']
  need(tc!=wc and 0<=tc<64 and 0<=wc<64
   and 0<=tf<64 and 0<=wf<64,'different original coarse target cells')
  need(x['original_true_target']==v['true_target']==prior_w['true_target']
   and x['original_wrong_target']==v['wrong_target']==prior_w['wrong_target']
   and (tc,wc,tf,wf)==
       (v['true_coarse_cell'],v['wrong_coarse_cell'],v['true_fine_slot'],v['wrong_fine_slot']),
       'true/wrong original original BPE and permuted hierarchy slots')
  rawc=x['raw_original_projected_coarse_scores']
  rawt=x['raw_original_projected_true_fine_scores']
  raww=x['raw_original_projected_wrong_fine_scores']
  gc=x['gate_only_attenuated_coarse_scores']
  gt=x['gate_only_attenuated_true_fine_scores']
  gw=x['gate_only_attenuated_wrong_fine_scores']
  mc=x['original_mixed_coarse_scores']
  mt=x['original_mixed_true_fine_scores']
  mw=x['original_mixed_wrong_fine_scores']
  need(all(len(s)==64 for s in (rawc,rawt,raww,gc,gt,gw,mc,mt,mw)),
       'original 64-way score arrays all complete')
  need((rawc,rawt,raww,mc,mt,mw)==(
   v['native_original_full_coarse_raw'],
   v['native_original_true_cell_fine_raw'],
   v['native_original_wrong_cell_fine_raw'],
   v['native_original_full_coarse_mixed'],
   v['native_original_true_cell_fine_mixed'],
   v['native_original_wrong_cell_fine_mixed']),
   'unchanged original projected raw and original actual copy-mixed scores')
  cg=x['copy_coarse_gates'];fg=x['copy_fine_gates']
  need(cg==v['native_copy_coarse_gates_q15']
    and fg==v['native_copy_fine_gates_q15'],
    'original coarse/fine copy gates exact, independently')
  need(x['copy_source_slots']==v['native_copy_slots_by_head'],
       'original physical source vote slots exact')
  n=len(cg)
  need(0<n==len(fg)==len(x['copy_source_slots'])
    and all(0<=g<=32768 for g in cg+fg),'native original copy gate bounds')
  slots=x['copy_source_slots']
  expected_c=[[0]*64 for _ in range(n)]
  expected_t=[[0]*64 for _ in range(n)]
  expected_w=[[0]*64 for _ in range(n)]
  for h in range(n):
   for slot,weight in slots[h]:
    need(0<=slot<4096 and 0<=weight<=32768,'original 4096-slot BPE copy vote')
    expected_c[h][slot//64]+=weight
    if slot//64==tc:expected_t[h][slot%64]+=weight
    if slot//64==wc:expected_w[h][slot%64]+=weight
  need(expected_c==v['native_copy_coarse_by_head']
   and expected_t==v['native_copy_true_cell_fine_by_head']
   and expected_w==v['native_copy_wrong_cell_fine_by_head'],
   'original physical source copy vote distributions exact')
  expected_gate_c=[mix(s,[0]*n,cg) for s in rawc]
  expected_gate_t=[mix(s,[0]*n,fg) for s in rawt]
  expected_gate_w=[mix(s,[0]*n,fg) for s in raww]
  need((gc,gt,gw)==(expected_gate_c,expected_gate_t,expected_gate_w),
   'independent zero-vote Q15 coarse/fine gate attenuation 64x3 exact')
  expected_mixed_c=[mix(s,[expected_c[h][i] for h in range(n)],cg)
    for i,s in enumerate(rawc)]
  expected_mixed_t=[mix(s,[expected_t[h][i] for h in range(n)],fg)
    for i,s in enumerate(rawt)]
  expected_mixed_w=[mix(s,[expected_w[h][i] for h in range(n)],fg)
    for i,s in enumerate(raww)]
  need((mc,mt,mw)==(expected_mixed_c,expected_mixed_t,expected_mixed_w),
    'independent actual original native copy vote Q15 mix parity')
  for name,arrs in [
    ('raw_component_losses',(rawc,rawt,raww)),
    ('gate_only_component_losses',(gc,gt,gw)),
    ('original_mixed_component_losses',(mc,mt,mw))]:
   c,t,w=arrs
   expected=[loss64(c,tc),loss64(t,tf),loss64(c,wc),loss64(w,wf)]
   need(x[name]==expected,'independent ORIGINAL HuiBelkin loss64 exact '+name)
  raw_losses=x['raw_component_losses']
  gate_losses=x['gate_only_component_losses']
  mixed_losses=x['original_mixed_component_losses']
  need(raw_losses==[prior_w['counterfactual_raw_true_coarse'],
      prior_w['counterfactual_raw_true_fine'],
      prior_w['counterfactual_raw_wrong_coarse'],
      prior_w['counterfactual_raw_wrong_fine']],
      'AR027w original Rust raw four components exact')
  need(mixed_losses==[v['native_true_coarse_loss'],v['native_true_fine_loss'],
      v['native_wrong_coarse_loss'],v['native_wrong_fine_loss']],
      'AR027v original mixed four component losses exact')
  advantage=lambda vals:vals[2]+vals[3]-vals[0]-vals[1]
  aa,ab,ac=map(advantage,(raw_losses,gate_losses,mixed_losses))
  ga=ab-aa
  ve=ac-ab
  total=ac-aa
  need((str(aa),str(ab),str(ac),str(ga),str(ve),str(total))==
    tuple(x[k] for k in
    ('raw_wrong_minus_true_advantage',
     'gate_only_wrong_minus_true_advantage',
     'original_wrong_minus_true_advantage',
     'gate_attenuation_effect_on_advantage',
     'actual_source_votes_effect_on_advantage',
     'total_copy_effect_on_advantage')),
     'all original native Rust three-arm margin identities exact')
  need(total==int(prior_w['copy_effect_on_advantage'])
      and aa==int(prior_w['no_output_copy_wrong_minus_true_advantage'])
      and ac==int(prior_w['original_wrong_minus_true_advantage']),
      'AR027w exact independently recomputed two-arm control')
  need(x['original_greedy_true_BPE']==
       (v['native_original_greedy_BPE']==v['true_target']),
       'real original greedy output unchanged')
  metric['native_cases']+=1
  metric['raw_true_better']+=int(aa>0)
  metric['gate_only_true_better']+=int(ab>0)
  metric['original_true_better']+=int(ac>0)
  metric['gate_improves_advantage']+=int(ga>0)
  metric['gate_hurts_advantage']+=int(ga<0)
  metric['gate_neutral_advantage']+=int(ga==0)
  metric['votes_improve_advantage']+=int(ve>0)
  metric['votes_hurt_advantage']+=int(ve<0)
  metric['votes_neutral_advantage']+=int(ve==0)
  metric['vote_effect_sum']+=ve
  metric['gate_effect_sum']+=ga
  metric['total_copy_effect_sum']+=total
  metric['native_greedy_true_BPE']+=int(x['original_greedy_true_BPE'])
  metric['source_vote_true']+=int(any(slot==v['true_slot'] and weight>0 for head in slots for slot,weight in head))
  metric['source_vote_wrong']+=int(any(slot==v['wrong_slot'] and weight>0 for head in slots for slot,weight in head))
  details.append({
    'article':key[0],'reverse':key[1],'swap':key[2],'side':key[3],
    'true_BPE':v['true_target'],'wrong_BPE':v['wrong_target'],
    'raw_advantage':aa,'gate_only_advantage':ab,'original_mixed_advantage':ac,
    'gate_effect_on_advantage':ga,'actual_votes_effect_on_advantage':ve,
    'total_copy_effect':total,
    'raw_component_losses':raw_losses,'gate_only_component_losses':gate_losses,
    'original_mixed_component_losses':mixed_losses,
    'native_copy_coarse_gates':cg,'native_copy_fine_gates':fg,
    'correct_token_source_copy_vote':any(slot==v['true_slot'] and weight>0 for head in slots for slot,weight in head),
    'original_greedy_true_BPE':x['original_greedy_true_BPE']
  })
 return {
    'topology':topo,'original_AR027v_sha256':digest(pathv),
    'original_AR027w_sha256':digest(pathw),'native_AR027x_sha256':digest(pathx),
    'counts':dict(metric),'cases':details,
    'by_article':{str(a):{
     'n':sum(x['article']==a for x in details),
     'gate_effect_total':sum(x['gate_effect_on_advantage'] for x in details if x['article']==a),
     'source_votes_effect_total':sum(x['actual_votes_effect_on_advantage'] for x in details if x['article']==a),
     'source_vote_nonzero':sum(x['actual_votes_effect_on_advantage']!=0 for x in details if x['article']==a)
     } for a in (0,2,3)},
    'counterfactual_not_full_no_copy_inference':True
 }
if __name__=='__main__':
 need(len(sys.argv)==7,'usage audit.py original-v-ring1 v-ring7 prior-w-ring1 w-ring7 native-x-ring1 x-ring7')
 result={}
 for i,topo in enumerate(('ring1','ring7')):
  result[topo]=audit(sys.argv[1+i],sys.argv[3+i],sys.argv[5+i],topo)
 print(json.dumps({'schema':'ar027x/original-native-copy-gate-vs-vote-ablation/1',
  'status':'PASS',
  'scope':'independent saved-only original complete coarse+fine copy slots, exact Q15 gate mix and HuiBelkinRescaledSquare k64 loss, same raw scores and original projected hidden; not full model forward/BPTT or counterfactual greedy',
  'runs':result},sort_keys=True,indent=2))
