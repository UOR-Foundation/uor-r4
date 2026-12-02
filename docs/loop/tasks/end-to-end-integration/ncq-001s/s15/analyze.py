#!/usr/bin/env python3
"""NCQ-001S.15: evidence-only retrospective audit; no native model execution."""
import json, math, statistics, hashlib, pathlib, re
base = pathlib.Path(__file__).resolve().parent
e = base / "evidence"
rows = [json.loads(line) for line in (e / "directional.jsonl").read_text().splitlines()]
assert len(rows) == 30
assert [x["article"] for x in rows] == list(range(30))
original = (base.parent / "s14/src/main.rs").read_text()
replica = (base / "src/main.rs").read_text()
# Prove the archived S.14 roster, rather than new or mutated inputs, was used.
for constant in ("ACTORS", "ITEMS"):
    def items(text):
        m = re.search(r"const\s+" + constant + r"\s*:\s*\[&str;\s*60\s*\]\s*=\s*\[(.*?)\];", text, re.S)
        assert m, constant
        return re.findall(r'"([^"]+)"', m.group(1))
    assert len(items(original)) == 60 and items(original) == items(replica)
# Every row is a paired, exactly same-source intervention.
for row in rows:
    i = row["article"]
    assert row["split"] == ("train" if i<18 else "dev" if i<24 else "exposed-test")
    raw = int(row["raw_paired_inner"])
    centered = int(row["centered_cross_inner"])
    assert raw == centered
    assert row["raw_paired_sign"] == ((raw>0)-(raw<0))
    assert row["swap_question_sign"] == -row["raw_paired_sign"]
    assert row["question_blind_sign"] == 0
    assert row["native_score_difference_matches_scaled_dot"]
    assert (row["question_A_margin"]>0) == row["question_A_gold_over_partner"]
    assert (row["question_B_margin"]>0) == row["question_B_gold_over_partner"]
    assert row["both_reciprocal"] == (row["question_A_gold_over_partner"] and row["question_B_gold_over_partner"])
    assert math.isfinite(row["raw_paired_cosine"])
    assert -1.00000001 <= row["raw_paired_cosine"] <= 1.00000001
    assert int(row["question_delta_norm2"])>0 and int(row["source_delta_norm2"])>0
    assert row["source_key_goldA_step"] != row["source_key_goldB_step"]
    assert row["question_A_correct_source_rank"] >= 1 and row["question_B_correct_source_rank"] >= 1
    assert row["mismatched_control_sign"] in (-1,0,1)
    assert row["mismatched_control_inner"] is not None
    assert math.isfinite(row["mismatched_control_cosine"])
for scope in ("train","dev","exposed-test","all"):
    r = rows if scope=="all" else [x for x in rows if x["split"]==scope]
    assert len(r) == {"train":18,"dev":6,"exposed-test":6,"all":30}[scope]
    summary = {
        "scope":scope,"articles":len(r),
        "correct_direction_positive":sum(x["raw_paired_sign"]>0 for x in r),
        "correct_direction_negative":sum(x["raw_paired_sign"]<0 for x in r),
        "correct_direction_zero":sum(x["raw_paired_sign"]==0 for x in r),
        "reciprocal_both_questions":sum(x["both_reciprocal"] for x in r),
        "question_A_own_source_over_rival":sum(x["question_A_gold_over_partner"] for x in r),
        "question_B_own_source_over_rival":sum(x["question_B_gold_over_partner"] for x in r),
        "both_gold_in_source_top8":sum(x["question_A_correct_source_rank"]<=8 and x["question_B_correct_source_rank"]<=8 for x in r),
        "median_paired_cosine":statistics.median(x["raw_paired_cosine"] for x in r),
        "mean_paired_cosine":statistics.mean(x["raw_paired_cosine"] for x in r),
        "median_mismatched_control_cosine":statistics.median(x["mismatched_control_cosine"] for x in r),
        "mismatched_control_positive":sum(x["mismatched_control_sign"]>0 for x in r),
        "mismatched_control_negative":sum(x["mismatched_control_sign"]<0 for x in r),
        "question_swap_changes_sign":sum(x["swap_question_sign"]==-x["raw_paired_sign"] for x in r),
        "question_blind_zero":sum(x["question_blind_sign"]==0 for x in r),
        "centered_delta_equals_full_query_delta":sum(x["centered_cross_inner"]==x["raw_paired_inner"] for x in r),
        "native_score_sign_matches_dot":sum(x["native_score_difference_matches_scaled_dot"] for x in r),
    }
    print(json.dumps(summary,sort_keys=True))
