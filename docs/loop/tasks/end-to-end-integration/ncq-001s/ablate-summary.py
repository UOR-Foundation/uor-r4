#!/usr/bin/env python3
"""NCQ-001S.9 strictly count full-population frozen-key ablation results."""
import json,statistics,collections,sys
rows=[json.loads(x) for x in open(sys.argv[1],encoding='utf8')]
assert len(rows)==32 and len({r['id'] for r in rows})==32
for cohort in ('fit','held','all'):
    sides=[x for r in rows if cohort=='all' or r['cohort']==cohort for x in r['sides']]
    assert len(sides)==(64 if cohort=='all' else 32)
    assert all(x['native_weight_parity'] for x in sides)
    admitted=[x for x in sides if not x['gold_is_frame']]
    assert len(admitted)==(63 if cohort=='all' else 32 if cohort=='fit' else 31)
    assert all(x['gold_rank_ablate']==x['gold_rank_native']-1 if x['native_best_step']==4 else x['gold_rank_ablate'] in (x['gold_rank_native'], x['gold_rank_native']-1) for x in admitted)
    print(json.dumps({
        'cohort':cohort,'sides':len(sides),'gold_eligible':len(admitted),
        'gold_was_removed':len(sides)-len(admitted),
        'native_top8':sum(x['gold_rank_native']<=8 for x in admitted),
        'ablate_top8':sum(x['gold_rank_ablate']<=8 for x in admitted),
        'native_positive_support':sum(x['gold_support_native']>0 for x in admitted),
        'ablate_positive_support':sum(x['gold_support_ablate']>0 for x in admitted),
        'native_median_rank':statistics.median(x['gold_rank_native'] for x in admitted),
        'ablate_median_rank':statistics.median(x['gold_rank_ablate'] for x in admitted),
        'replacement_winners_top10':collections.Counter(x['ablate_best_step'] for x in sides).most_common(10),
        'replacement_step5_wins':sum(x['ablate_best_step']==5 for x in sides),
        'replacement_early_step_le8':sum(x['ablate_winner_is_early'] for x in sides),
        'ablate_gold_rank1':sum(x['gold_rank_ablate']==1 for x in admitted),
    },sort_keys=True))
