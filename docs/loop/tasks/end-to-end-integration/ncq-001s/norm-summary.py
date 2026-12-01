#!/usr/bin/env python3
"""Frozen checkpoint NCQ-001S.4 geometric key norm / direction audit."""
import json, statistics, sys
rows=[json.loads(s) for s in open(sys.argv[1], encoding='utf8')]
assert len(rows)==32 and len({r['id'] for r in rows})==32
for cohort in ['fit','held','all']:
    sides=[z for p in rows if cohort=='all' or p['cohort']==cohort for z in p['sides']]
    assert len(sides)==(64 if cohort=='all' else 32)
    assert all(z['parity'] for z in sides)
    print(json.dumps({
        'cohort':cohort,
        'sides':len(sides),
        'winner_step4':sum(z['best_step']==4 for z in sides),
        'winner_step5':sum(z['best_step']==5 for z in sides),
        'winner_larger_key_norm':sum(int(z['best_key_norm2'])>int(z['gold_key_norm2']) for z in sides),
        'winner_better_query_alignment':sum(z['best_cosine']>z['gold_cosine'] for z in sides),
        'median_key_norm_ratio':statistics.median((int(z['best_key_norm2'])/int(z['gold_key_norm2']))**.5 for z in sides),
        'median_winner_cosine':statistics.median(z['best_cosine'] for z in sides),
        'median_gold_cosine':statistics.median(z['gold_cosine'] for z in sides),
        'median_cosine_gap':statistics.median(z['best_cosine']-z['gold_cosine'] for z in sides),
        'median_gold_magnitude_rank':statistics.median(z['gold_key_magnitude_rank'] for z in sides),
        'median_gold_score_rank':statistics.median(z['rank'] for z in sides),
    },sort_keys=True))
