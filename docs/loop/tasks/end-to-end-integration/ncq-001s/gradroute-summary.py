#!/usr/bin/env python3
"""Validate complete population and summarize native sparse path vs oracle hinge."""
import json, statistics, sys
rows=[json.loads(line) for line in open(sys.argv[1],encoding="utf-8")]
assert len(rows)==32 and len({r["id"] for r in rows})==32
for cohort in ("fit","held","all"):
    subset=[r for r in rows if cohort=="all" or r["cohort"]==cohort]
    assert len(subset)==(32 if cohort=="all" else 16)
    sides=[z for r in subset for z in r["sides"]]
    assert len(sides)==(64 if cohort=="all" else 32)
    assert all(z["native_parity"] and z["selected_count"]==8 for z in sides)
    assert all(z["gold_in_native_query_key_backward_slice"]==z["gold_active_sparse_support"] for z in sides)
    assert all(z["oracle_contrastive_loss_margin1024"]>=0 for z in sides)
    summary={
        "cohort":cohort, "sides":len(sides),
        "gold_outside_top8":sum(not z["gold_top8"] for z in sides),
        "gold_inside_top8_but_inactive":sum(z["gold_top8"] and not z["gold_active_sparse_support"] for z in sides),
        "gold_in_native_backward_score_slice":sum(z["gold_in_native_query_key_backward_slice"] for z in sides),
        "copy_cursor_active":sum(z["copy_cursor_active"] for z in sides),
        "score_hinge_violations":sum(z["oracle_contrastive_loss_margin1024"]>0 for z in sides),
        "oracle_gradient_nonzero":sum(int(z["source_query_gradient_norm2"])>0 for z in sides),
        "oracle_direction_improved_fixed_rival":sum(z["positive_direction_improves_fixed_rival"] for z in sides),
        "reverse_direction_worsened_fixed_rival":sum(z["negative_direction_degrades_fixed_rival"] for z in sides),
        "oracle_one_step_rank_improved":sum(z["one_step_gold_rank"]<z["gold_rank"] for z in sides),
        "oracle_one_step_rank_unchanged":sum(z["one_step_gold_rank"]==z["gold_rank"] for z in sides),
        "oracle_one_step_top8":sum(z["one_step_gold_rank"]<=8 for z in sides),
        "native_gold_top8":sum(z["gold_rank"]<=8 for z in sides),
        "median_native_rank":statistics.median(z["gold_rank"] for z in sides),
        "median_oracle_step_rank":statistics.median(z["one_step_gold_rank"] for z in sides),
        "median_native_gold_minus_distractor":statistics.median(z["score_gap_gold_minus_distractor"] for z in sides),
        "median_oracle_step_gold_minus_frozen_distractor":statistics.median(z["one_step_score_gap"] for z in sides),
        "median_active_support_count":statistics.median(z["active_support_count"] for z in sides),
        "first_content_wins":sum(z["winner_step"]==4 for z in sides),
    }
    print(json.dumps(summary,sort_keys=True))
