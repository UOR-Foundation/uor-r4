#!/usr/bin/env python3
"""S20: strict offline receipt validator. No native execution, fitting or reopened TEST."""
import json, pathlib, statistics, hashlib
root=pathlib.Path(__file__).resolve().parent
e=root/'evidence'
rows=[json.loads(s) for s in (e/'source-credit.jsonl').read_text().splitlines()]
assert len(rows)==40
reference=[json.loads(s) for filename in ('preflight.jsonl','test.jsonl')
           for s in (root.parent/'s18b/evidence'/filename).read_text().splitlines()]
assert len(reference)==10
assert [(x['article'],x['order_reversed'],x['side']) for x in rows]==[
 (i,reversed,side) for i in range(10) for reversed in (False,True) for side in (0,1)]
for row in rows:
 i=row['article'];ref=reference[i]
 assert row['cohort']==('train' if i<6 else 'dev' if i<8 else 'exposed-test')
 assert row['frozen_source_label_exposure']=='previously exposed s18b'
 assert row['all_source_key_lag_parity'] and row['native_top8_and_sparsemax_parity']
 assert row['native_reverse_sequence_gradient_parity']
 assert row['swapped_label_changes_query_adjoint']
 assert row['no_source_label_has_zero_projection_gradients']
 assert row['label_exchange_changes_gold']
 assert row['source_candidate_count']>=8
 assert row['gold_key_preceding_step']==row['original_gold_step']-1
 assert row['correct_label_loss']>=0 and row['exchanged_label_loss']>=0
 assert row['source_query_gradient_l1']>=0 and row['source_key_gradient_l1']>=0
 assert row['source_key_lag_adjoint_l1']>=0
 assert row['correct_label_has_nonzero_butterfly_query_gradient']==(int(row['native_butterfly_query_parameter_gradient_l1'])>0)
 assert row['correct_label_has_nonzero_butterfly_key_gradient']==(int(row['native_butterfly_key_parameter_gradient_l1'])>0)
 assert row['original_active_support_count']>=1
 assert row['gold_entry']!=row['rival_entry']
 condition=ref['conditions'][int(row['order_reversed'])]
 trace=condition['trace']
 assert row['original_gold_step']==trace['gold_A_step' if row['side']==0 else 'gold_B_step']
 # S18b stage ranks were among passage-only keys. S20 gold_native_top8
 # is among the complete native history (including question/marker entries).
 # Those two candidate populations are intentionally NOT interchangeable.
 assert trace['stages'][5]['A_gold_rank' if row['side']==0 else 'B_gold_rank']>=1
for cohort in ['train','dev','exposed-test','all']:
 subset=rows if cohort=='all' else [r for r in rows if r['cohort']==cohort]
 assert len(subset)=={'train':24,'dev':8,'exposed-test':8,'all':40}[cohort]
 out={
  'cohort':cohort,'native_prompts':len(subset),
  'original_source_entry_count':sum(r['source_candidate_count'] for r in subset),
  'original_gold_outside_top8':sum(not r['gold_native_top8'] for r in subset),
  'original_gold_outside_active_sparse_support':sum(not r['gold_native_active_support'] for r in subset),
  'positive_source_hinge_loss':sum(r['correct_label_loss']>0 for r in subset),
  'correct_label_nonzero_query_projection_grad':sum(r['correct_label_has_nonzero_butterfly_query_gradient'] for r in subset),
  'correct_label_nonzero_key_projection_grad':sum(r['correct_label_has_nonzero_butterfly_key_gradient'] for r in subset),
  'native_reverse_sequence_matches_reference_grad':sum(r['native_reverse_sequence_gradient_parity'] for r in subset),
  'no_source_label_zero_projection_gradient':sum(r['no_source_label_has_zero_projection_gradients'] for r in subset),
  'exchanged_label_changes_source_query_gradient':sum(r['swapped_label_changes_query_adjoint'] for r in subset),
  'exchanged_label_changes_hinge_loss':sum(r['correct_label_loss']!=r['exchanged_label_loss'] for r in subset),
  'median_correct_source_hinge':statistics.median(r['correct_label_loss'] for r in subset),
  'median_butterfly_WQ_grad_L1':str(statistics.median(int(r['native_butterfly_query_parameter_gradient_l1']) for r in subset)),
  'median_butterfly_WK_grad_L1':str(statistics.median(int(r['native_butterfly_key_parameter_gradient_l1']) for r in subset)),
  'all_original_KV_score_top8_sparsemax_parity':sum(r['native_top8_and_sparsemax_parity'] for r in subset),
  'model_updated':False,
  'optimizer_executed':False,
  'population':'historically exposed S18b synthetic'
 }
 print(json.dumps(out,sort_keys=True))
