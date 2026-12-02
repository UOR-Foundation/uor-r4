#!/usr/bin/env python3
"""Summarize frozen native NCQ-001S.2 causal-prefix diagnostics."""
import json
import sys

rows = [json.loads(line) for line in open(sys.argv[1], encoding='utf8')]
assert len(rows) == 32, 'expected 32 original SQuAD question pairs'
for cohort in ('fit', 'held'):
    pairs = [row for row in rows if row['cohort'] == cohort]
    assert len(pairs) == 16, cohort
    sides = [s for pair in pairs for s in pair['sides']]
    assert len(sides) == 32 and all('margin' in s for s in sides), cohort
    print(json.dumps({
        'cohort': cohort,
        'pairs': len(pairs),
        'sides': len(sides),
        'nonzero_carry': sum(row['carry_l1'] > 0 for row in pairs),
        'nonzero_shift': sum(row['shift_l1'] > 0 for row in pairs),
        'nonzero_coarse': sum(row['coarse_l1'] > 0 for row in pairs),
        'nonzero_fine': sum(row['fine_l1'] > 0 for row in pairs),
        'gold_margin_positive': sum(s['margin'] > 0 for s in sides),
        'reciprocal_pairs': sum(all(s['margin'] > 0 for s in row['sides']) for row in pairs),
        'gold_sparse_positive': sum(s['gold_support'] > 0 for s in sides),
        'partner_sparse_positive': sum(s['partner_support'] > 0 for s in sides),
        'opening_correct': sum(s['opening_correct'] for s in sides),
        'opening_correct_without_gold_support': sum(s['opening_correct'] and s['gold_support'] == 0 for s in sides),
    }, sort_keys=True))
