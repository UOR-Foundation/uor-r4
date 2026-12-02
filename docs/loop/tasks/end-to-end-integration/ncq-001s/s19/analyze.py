#!/usr/bin/env python3
"""S19 read-only validation against prior S18b native results; no replay or fitting."""
import json,statistics,pathlib,math
p=pathlib.Path(__file__).resolve().parent
rows=[json.loads(l) for l in (p/'evidence/projection.jsonl').read_text().splitlines()]
s18=[json.loads(l) for fn in ['preflight.jsonl','test.jsonl'] for l in (p.parent/'s18b/evidence'/fn).read_text().splitlines()]
assert len(rows)==len(s18)==10
assert [x['article'] for x in rows]==[x['article'] for x in s18]==list(range(10))
names=['native_wk','cosine_wk','same_context_wq']
for x,y in zip(rows,s18):
 assert x['split']==y['split'] and len(x['conditions'])==len(y['conditions'])==2
 for z,ref in zip(x['conditions'],y['conditions']):
  assert z['source_order_reversed']==ref['reversed']
  assert z['key_equals_prior_wk_count']==z['source_token_count']
  assert z['prior_wq_equals_wk_count']<=z['source_token_count']
  assert z['source_token_count']>8
  assert math.isfinite(z['mean_cosine_prior_wq_vs_wk'])
  assert -1.0<=z['mean_cosine_prior_wq_vs_wk']<=1.0
  assert len(z['modes'])==3 and [m['mode'] for m in z['modes']]==names
  a,b=[m for m in z['modes'] if m['mode']=='native_wk'][0],ref['trace']['stages'][5]
  assert a['A_gold_rank']==b['A_gold_rank'] and a['B_gold_rank']==b['B_gold_rank']
  assert a['reciprocal']==b['both_reciprocal']
  assert a['both_top8']==b['both_gold_top8']
  assert a['A_margin']==b['A_margin_gold_minus_other'] and a['B_margin']==b['B_margin_gold_minus_other']
  for m in z['modes']:
   assert m['population']==z['source_token_count']
   assert m['reciprocal']==(m['A_positive'] and m['B_positive'])
   assert m['both_top8']==(m['A_gold_rank']<=8 and m['B_gold_rank']<=8)
   assert m['paired_positive']==(m['paired_contrast']>0)
for cohort in ['train','dev','test','all']:
 group=rows if cohort=='all' else [r for r in rows if r['split']==cohort]
 assert len(group)=={'train':6,'dev':2,'test':2,'all':10}[cohort]
 c=[z for r in group for z in r['conditions']]
 for mode in names:
  metrics=[next(m for m in z['modes'] if m['mode']==mode) for z in c]
  print(json.dumps({
   'cohort':cohort,'source_orders':len(c),'mode':mode,
   'reciprocal':sum(m['reciprocal'] for m in metrics),
   'both_top8':sum(m['both_top8'] for m in metrics),
   'rank1_A':sum(m['A_gold_rank']==1 for m in metrics),
   'rank1_B':sum(m['B_gold_rank']==1 for m in metrics),
   'paired_positive':sum(m['paired_positive'] for m in metrics),
   'median_rank_A':statistics.median(m['A_gold_rank'] for m in metrics),
   'median_rank_B':statistics.median(m['B_gold_rank'] for m in metrics),
   'mean_context_wq_vs_wk_cosine':statistics.mean(z['mean_cosine_prior_wq_vs_wk'] for z in c),
   'full_key_provenance_count':sum(z['key_equals_prior_wk_count'] for z in c),
   'exact_wq_wk_key_matches':sum(z['prior_wq_equals_wk_count'] for z in c)
  },sort_keys=True))
