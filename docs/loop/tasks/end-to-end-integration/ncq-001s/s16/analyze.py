#!/usr/bin/env python3
"""Verify immutable S15 final-stage parity and summarize frozen S16 query trajectory."""
import json,statistics,pathlib,math,re
here=pathlib.Path(__file__).resolve().parent
records=[json.loads(l) for l in (here/'evidence/timeline.jsonl').read_text().splitlines()]
prior=[json.loads(l) for l in (here.parent/'s15/evidence/directional.jsonl').read_text().splitlines()]
names=["passage_end","question_open","before_actor","actor_end","question_mark","assistant_end"]
assert len(records)==len(prior)==30
assert [x["article"] for x in records]==list(range(30))
for x,y in zip(records,prior):
    assert x["article"]==y["article"] and x["split"]==y["split"]
    assert len(x["stages"])==6
    stages=x["stages"]
    assert [s["stage"] for s in stages]==names
    assert x["gold_A_step"]==y["source_key_goldA_step"]
    assert x["gold_B_step"]==y["source_key_goldB_step"]
    assert all(s["step_A"]<t["step_A"] and s["step_B"]<t["step_B"] for s,t in zip(stages,stages[1:]))
    assert stages[0]["query_difference_l1"]==0
    assert int(stages[0]["paired_dot"])==0
    assert stages[0]["paired_dot_sign"]==0
    for s in stages:
        assert s["question_swapped_sign"]==-s["paired_dot_sign"]
        assert s["question_blind_sign"]==0
        assert math.isfinite(s["paired_cosine"]) and abs(s["paired_cosine"])<=1.00000001
        assert s["both_reciprocal"]==(s["A_margin_gold_minus_other"]>0 and s["B_margin_gold_minus_other"]>0)
        assert s["both_gold_top8"]==(s["A_gold_rank"]<=8 and s["B_gold_rank"]<=8)
        assert s["query_difference_l1"]>=0
        assert math.isfinite(s["unrelated_key_cosine"])
        assert s["paired_dot_sign"]==((int(s["paired_dot"])>0)-(int(s["paired_dot"])<0))
    z=stages[-1]
    assert z["paired_dot"]==y["raw_paired_inner"]
    assert abs(z["paired_cosine"]-y["raw_paired_cosine"])<1e-12
    assert z["A_margin_gold_minus_other"]==y["question_A_margin"]
    assert z["B_margin_gold_minus_other"]==y["question_B_margin"]
    assert z["A_gold_rank"]==y["question_A_correct_source_rank"]
    assert z["B_gold_rank"]==y["question_B_correct_source_rank"]
    assert z["both_reciprocal"]==y["both_reciprocal"]
for scope in ["train","dev","exposed-test","all"]:
    rr=records if scope=="all" else [r for r in records if r["split"]==scope]
    assert len(rr)=={"train":18,"dev":6,"exposed-test":6,"all":30}[scope]
    for i,name in enumerate(names):
        seq=[r["stages"][i] for r in rr]
        out={
            "scope":scope,"stage":name,"articles":len(rr),
            "paired_direction_positive":sum(z["paired_dot_sign"]>0 for z in seq),
            "paired_direction_negative":sum(z["paired_dot_sign"]<0 for z in seq),
            "paired_direction_zero":sum(z["paired_dot_sign"]==0 for z in seq),
            "reciprocal_articles":sum(z["both_reciprocal"] for z in seq),
            "both_gold_top8":sum(z["both_gold_top8"] for z in seq),
            "median_paired_cosine":statistics.median(z["paired_cosine"] for z in seq),
            "median_query_A_B_l1":statistics.median(z["query_difference_l1"] for z in seq),
            "median_query_A_change_from_previous_l1":statistics.median(z["query_A_change_from_previous_stage_l1"] for z in seq),
            "median_query_B_change_from_previous_l1":statistics.median(z["query_B_change_from_previous_stage_l1"] for z in seq),
            "mean_A_margin":statistics.mean(z["A_margin_gold_minus_other"] for z in seq),
            "mean_B_margin":statistics.mean(z["B_margin_gold_minus_other"] for z in seq),
            "mismatched_positive":sum(int(z["unrelated_key_dot"])>0 for z in seq),
        }
        print(json.dumps(out,sort_keys=True))
    for i,j in [(3,4),(4,5),(3,5),(1,3)]:
        s=[r["stages"][i]["paired_dot_sign"] for r in rr]
        t=[r["stages"][j]["paired_dot_sign"] for r in rr]
        print(json.dumps({"scope":scope,"transition":f"{names[i]}_to_{names[j]}","articles":len(rr),
           "positive_to_negative":sum(a>0 and b<0 for a,b in zip(s,t)),
           "negative_to_positive":sum(a<0 and b>0 for a,b in zip(s,t)),
           "sign_unchanged":sum(a==b for a,b in zip(s,t)),
           "positive_at_both":sum(a>0 and b>0 for a,b in zip(s,t)),
           "negative_at_both":sum(a<0 and b<0 for a,b in zip(s,t))},sort_keys=True))
