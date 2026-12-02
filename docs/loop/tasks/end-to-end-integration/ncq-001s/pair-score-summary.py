#!/usr/bin/env python3
"""Strict prospective-shape, historical-population paired-query source rank diagnostic."""
import json
import statistics
import sys

rows = [json.loads(line) for line in open(sys.argv[1], encoding='utf-8')]
assert len(rows) == 32 and len({row['id'] for row in rows}) == 32
for cohort in ('fit', 'held', 'all'):
    pairs = [r for r in rows if cohort == 'all' or r['cohort'] == cohort]
    assert len(pairs) == (32 if cohort == 'all' else 16)
    assert all(r['fixed_keys'] == r['a']['common_count'] == r['b']['common_count'] for r in pairs)
    assert all(r['query_l1'] > 0 for r in pairs)
    assert all(r['a_gold_rank_under_own'] == r['a']['rank_own_fixed'] for r in pairs)
    assert all(r['b_gold_rank_under_own'] == r['b']['rank_own_fixed'] for r in pairs)
    a_promoted = sum(r['a_gold_rank_under_own'] < r['a_gold_rank_under_partner'] for r in pairs)
    b_promoted = sum(r['b_gold_rank_under_own'] < r['b_gold_rank_under_partner'] for r in pairs)
    paired_rank_promoted = sum(r['a_gold_rank_under_own'] < r['a_gold_rank_under_partner'] and r['b_gold_rank_under_own'] < r['b_gold_rank_under_partner'] for r in pairs)
    paired_raw_reciprocal = sum(r['a']['margin_own_vs_partner'] > 0 and r['b']['margin_own_vs_partner'] > 0 for r in pairs)
    paired_score_gain = sum(r['a_gold_score_gain'] > 0 and r['b_gold_score_gain'] > 0 for r in pairs)
    result = {
        'cohort': cohort,
        'pairs': len(pairs),
        'sides': len(pairs)*2,
        'question_queries_distinct': sum(r['query_l1']>0 for r in pairs),
        'own_answer_rank_promoted_under_own_question_A':a_promoted,
        'own_answer_rank_promoted_under_own_question_B':b_promoted,
        'both_answer_ranks_promoted':paired_rank_promoted,
        'both_answer_score_gains_positive':paired_score_gain,
        'reciprocal_answer_vs_partner_positive':paired_raw_reciprocal,
        'query_pair_contrast_positive':sum(r['query_conditioned_pair_contrast'] > 0 for r in pairs),
        'query_pair_contrast_negative':sum(r['query_conditioned_pair_contrast'] < 0 for r in pairs),
        'query_pair_contrast_zero':sum(r['query_conditioned_pair_contrast'] == 0 for r in pairs),
        'median_query_pair_contrast':statistics.median(r['query_conditioned_pair_contrast'] for r in pairs),
        'median_own_answer_fixed_source_rank': statistics.median([r[role]['rank_own_fixed'] for r in pairs for role in ('a','b')]),
        'own_answer_top8_fixed':sum(r[role]['rank_own_fixed']<=8 for r in pairs for role in ('a','b')),
        'own_answer_top8_native':sum(r[role]['rank_own_native']<=8 for r in pairs for role in ('a','b')),
        'own_answer_positive_native_sparse_support':sum(r[role]['gold_sparse_support']>0 for r in pairs for role in ('a','b')),
        'same_fixed_source_winner':sum(r['a']['fixed_best_step']==r['b']['fixed_best_step'] for r in pairs),
        'both_fixed_winners_step4':sum(r['a']['fixed_best_step']==4 and r['b']['fixed_best_step']==4 for r in pairs),
        'median_query_l1':statistics.median(r['query_l1'] for r in pairs),
        'fixed_source_count_median':statistics.median(r['fixed_keys'] for r in pairs),
    }
    print(json.dumps(result, sort_keys=True))
