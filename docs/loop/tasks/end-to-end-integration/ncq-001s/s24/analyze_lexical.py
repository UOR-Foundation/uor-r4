#!/usr/bin/env python3
"""Posthoc lexical-token confound, paired with the frozen S24 original native rows."""
import json,hashlib,pathlib,collections
root=pathlib.Path(__file__).resolve().parent
native=[json.loads(x) for x in (root/'evidence/native72.jsonl').read_text().splitlines()]
raw=(root/'evidence/lexical-control.jsonl').read_bytes()
lex=[json.loads(x) for x in raw.splitlines()]
assert len(native)==len(lex)==72
for x,y in zip(native,lex):
 for key in ('article','reversed','side'):
  assert x[key]==y[key]
 assert x['writers'][x['side']]['actor']==y['source_actor']
 assert x['writers'][1-x['side']]['actor']==y['other_actor']
 assert x['query_actor_bpe_len']==len(y['question_actor_token_ids'])
 assert x['writers'][x['side']]['actor_bpe_len']==len(y['source_actor_token_ids'])
 assert x['writers'][1-x['side']]['actor_bpe_len']==len(y['other_actor_token_ids'])
 assert y['question_actor_token_ids']==y['source_actor_token_ids']
 assert y['last_token_matches_own_source']
 assert y['last_token_ties_competing_source']==(y['question_final_actor_token']==y['other_source_actor_final_token'])
 assert y['unique_last_token_identifies_own_actor']==(y['question_final_actor_token']!=y['other_source_actor_final_token'])
 assert y['no_native_model_forward']
per_order=[all(r['unique_last_token_identifies_own_actor'] for r in lex[i:i+2]) for i in range(0,72,2)]
assert len(per_order)==36
per_article=[per_order[i] and per_order[i+1] for i in range(0,36,2)]
print(json.dumps({'schema':'ncq001s24L/1','lexical_actor_queries':len(lex),
 'source_and_question_full_bpe_span_identical':sum(r['entire_token_span_identical'] for r in lex),
 'source_and_question_final_bpe_token_identical':sum(r['last_token_matches_own_source'] for r in lex),
 'final_token_ambiguous_with_competing_actor':sum(r['last_token_ties_competing_source'] for r in lex),
 'literal_last_token_classifies_actor':sum(r['unique_last_token_identifies_own_actor'] for r in lex),
 'literal_last_token_reciprocal_order_pairs':sum(per_order),
 'literal_last_token_both_orders_articles':sum(per_article),
 'correct_native_geometry_not_proven':True,'posthoc_exploratory':True,
 'raw_sha256':hashlib.sha256(raw).hexdigest()},sort_keys=True))
