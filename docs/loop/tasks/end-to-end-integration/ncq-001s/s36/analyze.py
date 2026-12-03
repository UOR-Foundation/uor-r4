#!/usr/bin/env python3
"""Read-only independent S36 receipt audit. No native gradients reimplemented."""
import argparse
import collections
import hashlib
import json
from pathlib import Path

def sha(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()

def group_key(row):
    r=row["row"]
    return tuple(r[k] for k in ("article","reverse","swap","side"))

def summary_rows(rows):
    result={}
    for arm in sorted({r["arm"] for r in rows}):
        arm_rows=[r for r in rows if r["arm"]==arm]
        assert len(arm_rows)==16,(arm,len(arm_rows))
        assert len({group_key(r) for r in arm_rows})==16
        assert all(r["source_key_lag"] for r in arm_rows)
        groups=collections.defaultdict(list)
        for r in arm_rows:
            groups[group_key(r)[:3]].append(r)
        assert len(groups)==8 and all(len(v)==2 for v in groups.values())
        result[arm]={
            "native_full_first_head_rank1":sum(r["full_first_head_gold_rank"]==1 for r in arm_rows),
            "native_first_head_positive_sparse_mass":sum(r["gold_positive_head0_sparsemax"] for r in arm_rows),
            "native_first_head_top8":sum(r["gold_in_head0_top8"] for r in arm_rows),
            "gold_minus_rival_source_margin_sum":sum(r["gold_minus_rival"] for r in arm_rows),
            "gold_minus_rival_source_margin_positive":sum(r["gold_minus_rival"]>0 for r in arm_rows),
            "train_gold_minus_rival_source_margins":[r["gold_minus_rival"] for r in arm_rows if r["split"]=="train"],
            "native_next_answer_correct":sum(r["next_token_correct"] for r in arm_rows),
            "strict_reciprocal_source_rank1_contexts":sum(
                all(x["full_first_head_gold_rank"]==1 for x in g) for g in groups.values()),
            "strict_reciprocal_answer_contexts":sum(
                all(x["next_token_correct"] for x in g) for g in groups.values()),
            "different_article_source_rank1":sum(
                r["full_first_head_gold_rank"]==1 for r in arm_rows if r["row"]["article"]==1),
            "different_article_next_answer_correct":sum(
                r["next_token_correct"] for r in arm_rows if r["row"]["article"]==1),
        }
    return result

def main():
    p=argparse.ArgumentParser()
    p.add_argument("receipt")
    p.add_argument("tokenizer")
    p.add_argument("checkpoint")
    p.add_argument("summary")
    args=p.parse_args()
    data=[json.loads(line) for line in Path(args.receipt).read_text().splitlines() if line.strip()]
    assert data and data[0]["schema"]=="ncq001s36/prediction-competition/1"
    assert data[0]["model_sha256"]==sha(args.checkpoint)=="672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
    assert data[0]["tokenizer_sha256"]==sha(args.tokenizer)=="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
    assert data[0]["original_s21_test_opened"] is False
    assert data[0]["training_source_address_oracle"] is False
    assert data[0]["surrogate_upscale_q12"]==4096
    stages=collections.Counter(x["stage"] for x in data)
    assert stages["inputs"]==1 and stages["baseline"]==16
    assert stages["training_gradient"]==5 and stages["gradient_gate"]==1
    gradients={x["arm"]:x for x in data if x["stage"]=="training_gradient"}
    assert set(gradients)=={"original_correct","original_exchanged","surrogate_correct","surrogate_exchanged","surrogate_disabled"}
    for name,g in gradients.items():
        assert len(g["training_examples"])==2
        assert g["supervised_tokens"]==(0 if name=="surrogate_disabled" else 2)
        assert g["enabled"]==(name!="surrogate_disabled")
        assert g["competition"]==name.startswith("surrogate")
        assert g["no_source_address_labels_used"] and g["genuine_native_prediction_loss"]
        assert len(g["wq_wk_gradient_sha256"])==64
        for ex in g["training_examples"]:
            assert ex["mask_supervised_last_only"]==(name!="surrogate_disabled")
            assert ex["native_supervised_tokens"]==(0 if name=="surrogate_disabled" else 1)
            ev=ex["candidate_evidence"]
            if name.startswith("surrogate"):
                assert ev is not None
                if name=="surrogate_disabled":
                    assert all(v==0 for v in ev.values())
                else:
                    assert ev["off_support"]<=ev["visible"]
                    assert ev["centered_nonzero"]<=ev["visible"]
            else: assert ev is None
    assert gradients["original_correct"]["wq_wk_nonzero"]==0
    assert gradients["original_exchanged"]["wq_wk_nonzero"]==0
    assert gradients["original_correct"]["wq_wk_gradient_sha256"]==gradients["original_exchanged"]["wq_wk_gradient_sha256"]
    assert gradients["surrogate_disabled"]["wq_wk_nonzero"]==0
    assert gradients["surrogate_disabled"]["loss_sum"]==0
    gate=next(x for x in data if x["stage"]=="gradient_gate")
    assert gate["original_correct_exchanged_difference_coordinates"]==0
    assert gate["disabled_surrogate_gradient_zero"]
    is_gate=gate["surrogate_label_discriminative_gate"]
    assert is_gate==(gate["surrogate_correct_exchanged_difference_coordinates"]>0)
    assert is_gate==(gradients["surrogate_correct"]["wq_wk_gradient_sha256"]!=gradients["surrogate_exchanged"]["wq_wk_gradient_sha256"])
    baselines=summary_rows([r for r in data if r["stage"]=="baseline"])
    assert baselines["frozen"]["native_full_first_head_rank1"]==0
    assert baselines["frozen"]["native_first_head_positive_sparse_mass"]==0
    if is_gate:
        assert stages["after_native_step"]==48 and stages["optimizer_control"]==3
        assert stages["no_optimizer_gate_failed"]==0
        optimizers={x["arm"]:x for x in data if x["stage"]=="optimizer_control"}
        assert set(optimizers)=={"surrogate_correct","surrogate_exchanged","zero_gradient_adamw"}
        for arm,o in optimizers.items():
            assert o["original_geometry_sha256"]==data[0]["original_wq_wk_sha256"]
            assert o["one_native_full_adamw_step"]
            assert (o["lr_q8"],o["wd_shift"],o["eps"],o["seed"])==(512,20,16,36)
            assert o["label_credit_used"]==(arm!="zero_gradient_adamw")
        post=summary_rows([r for r in data if r["stage"]=="after_native_step"])
        base_sum=baselines["frozen"]["gold_minus_rival_source_margin_sum"]
        for arm, stats in post.items():
            stats["gold_minus_rival_margin_change_from_frozen_sum"]=stats["gold_minus_rival_source_margin_sum"]-base_sum
    else:
        assert stages["no_optimizer_gate_failed"]==1
        assert stages["after_native_step"]==0 and stages["optimizer_control"]==0
        post={}
    evidence={
        "schema":"ncq001s36/independent-audit/1",
        "receipt_sha256":sha(args.receipt),"rows":len(data),"stages":dict(stages),
        "pinned_inputs_verified":True,"training_source_address_labels_used":False,
        "original_gradient_starvation_reproduced":True,"gradient_gate_pass":is_gate,
        "original_answer_label_difference_coordinates":gate["original_correct_exchanged_difference_coordinates"],
        "surrogate_answer_label_difference_coordinates":gate["surrogate_correct_exchanged_difference_coordinates"],
        "gradient_wq_wk_nonzero":{name:g["wq_wk_nonzero"] for name,g in gradients.items()},
        "candidate_evidence":{
            name:{
                field:sum(x["candidate_evidence"][field] for x in g["training_examples"])
                for field in ("visible","off_support","read_nonzero","copy_nonzero","centered_nonzero")
            }
            for name,g in gradients.items() if name.startswith("surrogate")
        },
        "baseline":baselines,"after_optimizer":post,
        "no_prospective_generalization_claim":True,
        "cannot_independently_reimplement_native_bptt":True,
    }
    Path(args.summary).write_text(json.dumps(evidence,indent=2,sort_keys=True)+"\n")
    print(json.dumps(evidence,indent=2,sort_keys=True))
if __name__=="__main__": main()
