#!/usr/bin/env python3
"""Deterministically summarize NCQ-001S.11 oracle-key capacity diagnostics."""
import json,statistics,sys
r=[json.loads(s) for s in open(sys.argv[1],encoding='utf8')]
assert len(r)==32 and len({x['id'] for x in r})==32
for cohort in ['fit','held','all']:
 p=[x for x in r if cohort=='all' or x['cohort']==cohort];s=[x[side] for x in p for side in ('a','b')];assert len(s)==(64 if cohort=='all' else 32)
 assert all(x['partner_same_key']==False and x['key_l1_partner']>0 for x in s)
 assert all(x['exact_duplicate_keys']>=1 and x['cosine_oracle_rank']>=1 for x in s)
 print(json.dumps({
 'cohort':cohort,'sides':len(s),'unique_gold_keys':sum(x['exact_duplicate_keys']==1 for x in s),
 'distinct_partner_keys':sum(not x['partner_same_key'] for x in s),
 'cosine_oracle_rank1':sum(x['cosine_oracle_rank']==1 for x in s),
 'self_dot_oracle_rank1':sum(x['self_dot_oracle_rank']==1 for x in s),
 'self_dot_oracle_top8':sum(x['self_dot_oracle_rank']<=8 for x in s),
 'frozen_learned_query_top8':sum(x['learned_query_rank']<=8 for x in s),
 'median_learned_query_rank':statistics.median(x['learned_query_rank'] for x in s),
 'median_self_dot_oracle_rank':statistics.median(x['self_dot_oracle_rank'] for x in s),
 'minimum_oracle_cosine_margin':min(x['cosine_margin'] for x in s),
 'median_oracle_cosine_margin':statistics.median(x['cosine_margin'] for x in s),
 'median_shared_source_keys':statistics.median(x['population'] for x in s)
 },sort_keys=True))
