#!/usr/bin/env python3
"""Recompute the NCQ-001S.8 frozen native provenance and alignment summaries."""
import json
import statistics
import sys

rows = [json.loads(line) for line in open(sys.argv[1], encoding='utf-8')]
assert len(rows) == 64 and len({row['id'] for row in rows}) == 64
assert all(row['frame'] == [0, 55, 2728, 28] for row in rows)
assert all(row['same_first_content_key'] for row in rows)
assert len({row['original']['key4_fingerprint'] for row in rows}) == 1
assert all(row['first_token_original'] != row['first_token_replaced'] for row in rows)
assert all(row['original']['key4_first_content'] and row['replacement']['key4_first_content'] for row in rows)
for cohort in ('fit', 'held', 'all'):
    r = [x for x in rows if x['cohort'] == cohort or cohort == 'all']
    assert len(r) == (64 if cohort == 'all' else 32)
    unchanged_gold = [x for x in r if not x['gold_content_altered']]
    record = {
        'cohort': cohort,
        'rows': len(r),
        'same_first_key': sum(x['same_first_content_key'] for x in r),
        'different_key5': sum(x['key5_l1'] > 0 for x in r),
        'first_carry_changed': sum(x['first_carry_l1'] > 0 for x in r),
        'first_query_changed': sum(x['first_query_l1'] > 0 for x in r),
        'last_query_changed': sum(x['last_query_l1'] > 0 for x in r),
        'original_step4_wins': sum(x['original']['winner_step'] == 4 for x in r),
        'replacement_step4_wins': sum(x['replacement']['winner_step'] == 4 for x in r),
        'replacement_step5_wins': sum(x['replacement']['winner_step'] == 5 for x in r),
        'replacement_key4_scores_positive': sum(x['replacement']['key4_score'] > 0 for x in r),
        'original_key4_cosine_median': statistics.median(x['original']['key4_cos'] for x in r),
        'replacement_key4_cosine_median': statistics.median(x['replacement']['key4_cos'] for x in r),
        'original_key5_cosine_median': statistics.median(x['original']['key5_cos'] for x in r),
        'replacement_key5_cosine_median': statistics.median(x['replacement']['key5_cos'] for x in r),
        'median_key5_change_l1': statistics.median(x['key5_l1'] for x in r),
        'gold_token_altered_count': len(r) - len(unchanged_gold),
        'gold_still_same_count': len(unchanged_gold),
        'unchanged_gold_top8_original': sum(x['original']['gold_rank'] <= 8 for x in unchanged_gold),
        'unchanged_gold_top8_replacement': sum(x['replacement']['gold_rank'] <= 8 for x in unchanged_gold),
    }
    print(json.dumps(record, sort_keys=True))
