#!/usr/bin/env python3
"""S25 frozen native assignment/order factorial, no fresh model or held-out TEST."""
import json,math,hashlib,statistics,pathlib
from collections import Counter
base=pathlib.Path(__file__).resolve().parent
raw=(base/'evidence/native56.jsonl').read_bytes()
rows=[json.loads(s) for s in raw.splitlines()]
STAGES=('question_after_actor','question_after_mark','question_assistant_end')
MODES=('n_source_actor_n','n_writer_n','q_writer_k_native','q_writer_k_cos','q_writer_q')
assert len(rows)==7*2*2*2==56
first_writer_invariant=0
last_token_ties=0
for article in range(7):
 for reversed in (False,True):
  four=rows[(article*2+int(reversed))*4:(article*2+int(reversed))*4+4]
  assert [(v['swapped_assignment'],v['side']) for v in four]==[(False,0),(False,1),(True,0),(True,1)]
  for a in four:
   assert (a['article'],a['reversed'])==(article,reversed)
   assert a['split']=='train_exposed_counterfactual'
   assert a['source_key_lag_parity'] and a['native_score_top8_sparsemax_parity']
   assert a['same_final_subtoken'] and isinstance(a['same_final_subtoken_id'],int)
   assert len(a['writers'])==2
   assert a['native_gold_margin']==a['writers'][a['side']]['native_source_score']-a['writers'][1-a['side']]['native_source_score']
   assert a['native_gold_preferred']==(a['native_gold_margin']>0)
   assert a['native_full_memory_top8_gold']==(a['writers'][a['side']]['full_memory_rank']<=8)
   assert a['query_actor_bpe_len']==a['writers'][a['side']]['actor_bpe_len']
   assert a['query_actor_end_step']<a['question_mark_step']<a['assistant_end_step']
   for k in STAGES:
    assert all(len(a[k][p])==64 for p in ('n','q','k'))
   for w in a['writers']:
    assert w['source_actor_end_step']<w['writer_step']<w['source_value_step']==w['writer_step']+1
    assert w['full_memory_rank']>=1 and w['native_sparse_weight']>=0
    assert all(len(w[phase][p])==64 for phase in ('source_actor_end','writer') for p in ('n','q','k'))
   last_token_ties+=1
  for offset in (0,2):
   a,b=four[offset:offset+2]
   for side in (0,1):
    assert a['writers'][side]['actor']==b['writers'][side]['actor']
    assert a['writers'][side]['writer']==b['writers'][side]['writer']
    assert a['writers'][side]['source_actor_end']==b['writers'][side]['source_actor_end']
  first_side=1 if reversed else 0
  assert four[0]['writers'][first_side]['writer']==four[2]['writers'][first_side]['writer']
  assert four[0]['writers'][first_side]['source_token_id']!=four[2]['writers'][first_side]['source_token_id']
  assert four[0]['writers'][0]['value']==four[2]['writers'][1]['value']
  assert four[0]['writers'][1]['value']==four[2]['writers'][0]['value']
  first_writer_invariant+=1
assert (last_token_ties,first_writer_invariant)==(56,14)
def dot(a,b):return sum(x*y for x,y in zip(a,b))
def cos(a,b):
 n=dot(a,a)*dot(b,b)
 return 0. if not n else dot(a,b)/math.sqrt(n)
def score(r,stage,mode,writer_side):
 q=r[stage];w=r['writers'][writer_side]
 if mode=='n_source_actor_n':a,b=q['n'],w['source_actor_end']['n']
 elif mode=='n_writer_n':a,b=q['n'],w['writer']['n']
 elif mode in ('q_writer_k_native','q_writer_k_cos'):a,b=q['q'],w['writer']['k']
 elif mode=='q_writer_q':a,b=q['q'],w['writer']['q']
 else:raise AssertionError(mode)
 if mode=='q_writer_k_native':return (dot(a,b)+(1<<17))>>18
 return cos(a,b)
for r in rows:
 assert score(r,'question_assistant_end','q_writer_k_native',r['side'])-score(r,'question_assistant_end','q_writer_k_native',1-r['side'])==r['native_gold_margin']
for stage in STAGES:
 for mode in MODES:
  margins=[]
  for r in rows:
   g=score(r,stage,mode,r['side'])
   w=score(r,stage,mode,1-r['side'])
   if mode!='q_writer_k_native':assert -1.000001<=g<=1.000001 and -1.000001<=w<=1.000001
   margins.append(g-w)
  pair=[margins[i]>0 and margins[i+1]>0 for i in range(0,56,2)]
  D=[margins[i]+margins[i+1] for i in range(0,56,2)]
  B=[abs(margins[i]-margins[i+1]) for i in range(0,56,2)]
  payload={
   'stage':stage,'mode':mode,'articles':7,'factorial_condition_pairs':28,'native_prompts':56,
   'single_question_correct':sum(v>0 for v in margins),
   'reciprocal_condition_pairs':sum(pair),
   'all_four_conditions_articles':sum(all(pair[j] for j in range(i*4,(i+1)*4)) for i in range(7)),
   'positive_discriminative_sum':sum(d>0 for d in D),
   'median_discriminative_sum':statistics.median(D),
   'median_abs_bias':statistics.median(B)
  }
  print(json.dumps(payload,sort_keys=True))
print(json.dumps({
 'schema':'ncq001s25/1','native_prompt_count':56,'source_order_and_assignment_pairs':28,
 'factorial_article_count':7,'same_final_bpe_token_tie_prompts':last_token_ties,
 'first_fact_pre_value_writer_key_causal_invariance_contexts':first_writer_invariant,
 'native_pairwise_gold_positive':sum(r['native_gold_preferred'] for r in rows),
 'gold_in_full_native_top8':sum(r['native_full_memory_top8_gold'] for r in rows),
 'gold_positive_native_sparse_mass':sum(r['writers'][r['side']]['native_sparse_weight']>0 for r in rows),
 'model_updated':False,'train_or_optimizer':False,'prospective_test_opened':False,
 'sha256':hashlib.sha256(raw).hexdigest()
},sort_keys=True))
