#!/usr/bin/env python3
"""AR027v real native original two-stage projected output head audit.

Independently recomputes all full 1024D original head dot products and exact
coarse/fine copy mixing (native original Q15, including distinct fine gate).
This is a saved-receipt audit, not native model forward/BPTT reexecution.
"""
from collections import Counter,defaultdict
from pathlib import Path
import hashlib,json,statistics,sys
MODEL='672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e'
TOKEN='a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377'
def need(v,m):
 if not v:raise AssertionError(m)
def native_shift(x,shift):
 return (int(x)+(1<<(shift-1)))>>shift
def native_mix(raw,copies,gates):
 need(len(copies)==len(gates),'per-head copy/gate dimension')
 a=(32768-sum(int(g) for g in gates))*int(raw)
 a+=sum(int(c)*int(g) for c,g in zip(copies,gates))
 return max(-(1<<31),min((1<<31)-1,native_shift(a,15)))
def audit(path,topo):
 raw=Path(path).read_bytes()
 rows=[json.loads(l) for l in raw.splitlines()]
 need(Counter(x['stage'] for x in rows)=={
  'seal':1,'identity_parity':1,'AR027V_ORIGINAL_PROJECTED':24,'AR027V_COMPLETE':1},
  'real original native 27-row census')
 seal=rows[0];last=rows[-1]
 need(seal['original_checkpoint_sha256']==MODEL
  and seal['original_tokenizer_sha256']==TOKEN
  and seal['cross_plane_variant']==topo
  and seal['train_articles']==[0,2,3]
  and seal['strict_articles']==[1,4,5]
  and seal['no_S21_TEST_access'] and seal['no_artifact_promotion'],
  'original frozen checkpoint/tokenizer and sealed partition')
 need(last['topology']==topo
  and last['real_original_24_TRAIN_cases']==24
  and last['frozen_checkpoint_unchanged']
  and last['no_model_promotion'] and last['S21_TEST_unopened'],
  'original native final no promotion seal')
 data=[r for r in rows if r['stage']=='AR027V_ORIGINAL_PROJECTED']
 need(len({(r['article'],r['reverse'],r['swap'],r['side']) for r in data})==24,
  '24 original TRAIN actor cases')
 summary=Counter()
 details=[]
 for x in data:
  need(x['article'] in (0,2,3)
   and x['source_labels_posthoc_only']
   and x['original_forward_and_BPTT_unchanged'],
   'no source oracle or new model')
  need(x['true_target']!=x['wrong_target']
   and x['source_writer_steps']==[v-1 for v in x['source_value_steps']],
   'distinct BPE target and physical writer causal lag')
  need(len(x['original_hidden_coarse'])==len(x['original_hidden_fine'])==1024,
   'actual original projected 1024D head vectors')
  st=x['true_slot'];sw=x['wrong_slot']
  tc=x['true_coarse_cell'];wc=x['wrong_coarse_cell']
  tf=x['true_fine_slot'];wf=x['wrong_fine_slot']
  need(tc==st//64 and tf==st%64
   and wc==sw//64 and wf==sw%64
   and x['same_coarse_cell']==(tc==wc),
   'true actual 64x64 original permuted output slot geometry')
  gates_c=x['native_copy_coarse_gates_q15']
  gates_f=x['native_copy_fine_gates_q15']
  copies=x['native_copy_slots_by_head']
  coarse_head=x['native_copy_coarse_by_head']
  fine_true=x['native_copy_true_cell_fine_by_head']
  fine_wrong=x['native_copy_wrong_cell_fine_by_head']
  rawc=x['native_original_full_coarse_raw']
  mixedc=x['native_original_full_coarse_mixed']
  rawft=x['native_original_true_cell_fine_raw']
  rawfw=x['native_original_wrong_cell_fine_raw']
  mixft=x['native_original_true_cell_fine_mixed']
  mixfw=x['native_original_wrong_cell_fine_mixed']
  need(len(rawc)==len(mixedc)==64
   and len(rawft)==len(rawfw)==len(mixft)==len(mixfw)==64,
   'original 64-cell coarse and target-conditioned fine head scores')
  need(x['native_copy_present'],'original copy votes must exist')
  need(0<len(gates_c)==len(gates_f)==len(copies)
   ==len(coarse_head)==len(fine_true)==len(fine_wrong),
   'real copy head count matching all gate and vote arrays')
  need(all(0<=int(g)<=32768 for g in gates_c+gates_f),'native Q15 copy gates')
  for h,slots in enumerate(copies):
   need(len(coarse_head[h])==len(fine_true[h])==len(fine_wrong[h])==64,
    '64 original copy scores per head')
   fromslot=[0]*64
   fromfine_t=[0]*64
   fromfine_w=[0]*64
   for slot,weight in slots:
    need(0<=slot<4096 and weight>=0,
     'original native copy slot is valid, non-negative')
    fromslot[slot//64]+=weight
    if slot//64==tc:fromfine_t[slot%64]+=weight
    if slot//64==wc:fromfine_w[slot%64]+=weight
   need(fromslot==coarse_head[h]
    and fromfine_t==fine_true[h]
    and fromfine_w==fine_wrong[h],
    'original copy coarse+fine votes EXACT replay from raw selected slots')
  computed_c=[native_mix(s,[coarse_head[h][i] for h in range(len(copies))],
    gates_c) for i,s in enumerate(rawc)]
  need(computed_c==mixedc,
   'all 64 actual original native coarse head copy-mixed scores exact replay')
  computed_ft=[native_mix(s,[fine_true[h][i] for h in range(len(copies))],
    gates_f) for i,s in enumerate(rawft)]
  computed_fw=[native_mix(s,[fine_wrong[h][i] for h in range(len(copies))],
    gates_f) for i,s in enumerate(rawfw)]
  need(computed_ft==mixft and computed_fw==mixfw,
   '64 actual original native fine head copy-mixed scores exact replay for BOTH target cells')
  need(x['native_original_true_NTP_loss']==
    x['native_true_coarse_loss']+x['native_true_fine_loss']
    and x['native_original_wrong_NTP_loss']==
    x['native_wrong_coarse_loss']+x['native_wrong_fine_loss'],
    'original masked coarse+fine next BPE loss identity')
  # Original greedy readout applies an admissibility filter. Without the
  # complete original vocab_inv/admissibility masks, the saved-only auditor
  # does not claim the max coarse cell equals the actual allowed winner.
  need(0<=x['native_original_greedy_coarse_cell']<64,
   'original greedy coarse cell within native head')
  need(0<=x['native_original_greedy_BPE']<4096,
   'original greedy BPE token within native vocab')
  fine_greedy=x['native_original_greedy_fine_scores']
  need(len(fine_greedy)==64,'original generated fine cell scores 64D')
  actual_true_coarse_margin=mixedc[tc]-mixedc[wc]
  raw_coarse_margin=rawc[tc]-rawc[wc]
  actual_fine_margin=mixft[tf]-mixfw[wf]
  raw_fine_margin=rawft[tf]-rawfw[wf]
  copy_coarse_contribution=actual_true_coarse_margin-raw_coarse_margin
  copy_fine_contribution=actual_fine_margin-raw_fine_margin
  original_true_wins=x['native_original_true_NTP_loss']<x['native_original_wrong_NTP_loss']
  summary['native_train_cases']+=1
  summary['same_coarse_cell']+=int(tc==wc)
  summary['true_loss_better']+=int(original_true_wins)
  summary['original_greedy_true_BPE']+=int(
   x['native_original_greedy_BPE']==x['true_target'])
  summary['true_native_coarse_score_better']+=int(actual_true_coarse_margin>0)
  summary['true_native_target_conditioned_fine_score_better']+=int(actual_fine_margin>0)
  summary['coarse_copy_delta_helps_true_relative_margin']+=int(
   copy_coarse_contribution>0)
  summary['fine_copy_delta_helps_true_relative_margin']+=int(
   copy_fine_contribution>0)
  summary['coarse_copy_delta_hurts_true_relative_margin']+=int(
   copy_coarse_contribution<0)
  summary['fine_copy_delta_hurts_true_relative_margin']+=int(
   copy_fine_contribution<0)
  summary['coarse_fine_gate_differ']+=int(gates_c!=gates_f)
  summary['copy_votes_on_true_slot']+=int(any(slot==st and weight>0
   for slots in copies for slot,weight in slots))
  summary['copy_votes_on_wrong_slot']+=int(any(slot==sw and weight>0
   for slots in copies for slot,weight in slots))
  details.append({
   'article':x['article'],'reverse':x['reverse'],'swap':x['swap'],'side':x['side'],
   'true_target':x['true_target'],'wrong_target':x['wrong_target'],
   'true_slot':st,'wrong_slot':sw,'same_coarse_cell':tc==wc,
   'original_native_copy_coarse_gates':gates_c,
   'original_native_copy_fine_gates':gates_f,
   'original_true_coarse_mixed_margin':actual_true_coarse_margin,
   'original_true_fine_mixed_margin_across_two_cells':actual_fine_margin,
   'original_true_coarse_raw_margin':raw_coarse_margin,
   'original_true_fine_raw_margin_across_two_cells':raw_fine_margin,
   'actual_minus_raw_coarse_margin':copy_coarse_contribution,
   'actual_minus_raw_fine_margin':copy_fine_contribution,
   'original_true_NTP_loss':x['native_original_true_NTP_loss'],
   'original_wrong_NTP_loss':x['native_original_wrong_NTP_loss'],
   'original_greedy_BPE':x['native_original_greedy_BPE'],
   'true_loss_better':original_true_wins
  })
 return {'topology':topo,'raw_sha256':hashlib.sha256(raw).hexdigest(),
  'original_native_records':len(rows),'counts':dict(summary),
  'details':details,
  'limitations':'Different coarse cells: fine score comparison is descriptive across separately conditioned original fine distributions; NOT a direct global logit margin. No reproduction of hidden projection from pre-projection trunk or loss kernel.'}
if __name__=='__main__':
 need(len(sys.argv)==3,'usage audit.py ring1-original.jsonl ring7-original.jsonl')
 runs={t:audit(p,t) for p,t in zip(sys.argv[1:],('ring1','ring7'))}
 print(json.dumps({'schema':'ar027v/native-hierarchical-head-copy/1',
   'status':'PASS',
   'scope':'Independent native raw copy slots -> coarse/fine votes and exact Q15 mix from saved actual original projected head scores; no full original hidden projection/BPTT or hierarchical loss-kernel replay',
   'runs':runs},indent=2,sort_keys=True))
