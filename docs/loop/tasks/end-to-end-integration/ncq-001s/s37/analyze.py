#!/usr/bin/env python3
"""Independent read-only S37 evidence/registration audit, not a native BPTT reimplementation."""
import argparse
import collections
import hashlib
import json
from pathlib import Path

ARM_SPECS = {
    "read_only": ("read_only", False, True),
    "copy_only": ("copy_only", False, True),
    "combined": ("combined", False, True),
    "original_native": ("original_native", False, True),
    "combined_exchanged": ("combined", True, True),
    "zero_gradient_adamw": ("combined", False, False),
}
CHECKPOINT_HASH = "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
TOKENIZER_HASH = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"

def sha(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()

def identity(r):
    x=r["row"]
    return x["article"],x["reverse"],x["swap"],x["side"]

def summarize(rows):
    assert len(rows)==16 and len({identity(x) for x in rows})==16
    assert all(x["source_key_lag"] for x in rows)
    grouped=collections.defaultdict(list)
    for x in rows:
        grouped[identity(x)[:3]].append(x)
        assert x["full_first_head_gold_rank"]>=1
        assert x["gold_minus_strongest_distractor"]<=x["gold_minus_rival"]
    assert len(grouped)==8 and all(len(x)==2 for x in grouped.values())
    return {
        "rank1":sum(x["full_first_head_gold_rank"]==1 for x in rows),
        "top8":sum(x["gold_in_head0_top8"] for x in rows),
        "positive_sparse_mass":sum(x["gold_positive_head0_sparsemax"] for x in rows),
        "correct_next_token":sum(x["next_token_correct"] for x in rows),
        "strict_reciprocal_rank1_contexts":sum(all(x["full_first_head_gold_rank"]==1 for x in v) for v in grouped.values()),
        "strict_reciprocal_next_token_contexts":sum(all(x["next_token_correct"] for x in v) for v in grouped.values()),
        "article1_rank1":sum(x["full_first_head_gold_rank"]==1 for x in rows if x["row"]["article"]==1),
        "article1_correct_next_token":sum(x["next_token_correct"] for x in rows if x["row"]["article"]==1),
        "pair_margin_sum":sum(x["gold_minus_rival"] for x in rows),
        "strongest_distractor_margin_sum":sum(x["gold_minus_strongest_distractor"] for x in rows),
        "positive_strongest_distractor_margin_count":sum(x["gold_minus_strongest_distractor"]>0 for x in rows),
        "train_pair_margins":[x["gold_minus_rival"] for x in rows if x["split"]=="train"],
        "answer_accuracy_by_fact_order":{
            str(v):sum(x["next_token_correct"] for x in rows if x["row"]["reverse"]==v)
            for v in (False,True)},
    }

def main():
    p=argparse.ArgumentParser()
    p.add_argument("receipt");p.add_argument("tokenizer");p.add_argument("model");p.add_argument("summary")
    args=p.parse_args()
    rows=[json.loads(line) for line in Path(args.receipt).read_text().splitlines() if line.strip()]
    assert len(rows)==881,len(rows)
    stages=collections.Counter(x["stage"] for x in rows)
    assert stages=={"inputs":1,"replay":784,"train_gradient":48,"optimizer":48}, stages
    inputs=rows[0];assert inputs["schema"]=="ncq001s37/credit-ablation/1"
    assert sha(args.model)==inputs["frozen_checkpoint_sha256"]==CHECKPOINT_HASH
    assert sha(args.tokenizer)==inputs["tokenizer_sha256"]==TOKENIZER_HASH
    assert not inputs["source_oracle_used_for_training"] and not inputs["original_s21_test_opened"]
    assert inputs["optimizer_steps"]==8 and inputs["train_examples"]==2
    assert inputs["evaluation_exposed_prompts"]==16 and inputs["original_forward_unchanged"]
    assert (inputs["lr_q8"],inputs["wd_shift"],inputs["eps"],inputs["seed"])==(512,20,16,37)
    assert inputs["sparse_skip"] and inputs["learn_pkm_keys"]
    assert inputs["candidate_surrogate_upscale_q12"]==4096
    baseline=summarize([r for r in rows if r["stage"]=="replay" and r["arm"]=="frozen"])
    gradient={(r["arm"],r["step"]):r for r in rows if r["stage"]=="train_gradient"}
    optimizer={(r["arm"],r["step"]):r for r in rows if r["stage"]=="optimizer"}
    assert len(gradient)==len(optimizer)==48
    output={}
    for arm,(mode,exchanged,enabled) in ARM_SPECS.items():
        steps={}
        for step in range(1,9):
            g=gradient[(arm,step)];opt=optimizer[(arm,step)]
            assert (g["credit_mode"],g["exchanged_answer"],g["enabled"])==(mode,exchanged,enabled)
            assert g["supervised_tokens"]==(2 if enabled else 0)
            assert len(g["wq_wk_gradient_sha256"])==64
            assert len(g["details"])==(2 if enabled else 0)
            assert g["geometry_before_sha256"]==opt["geometry_before_sha256"]
            assert opt["native_full_adamw"] and opt["zero_gradient_optimizer"]==(not enabled)
            assert len(opt["geometry_after_sha256"])==64
            if step==1:
                assert g["geometry_before_sha256"]==inputs["original_geometry_sha256"]
            else:
                assert g["geometry_before_sha256"]==optimizer[(arm,step-1)]["geometry_after_sha256"]
            if enabled:
                for d in g["details"]:
                    assert d["supervised_tokens"]==1
                    assert "gold_source_step" in d["row"] # diagnostics only, NOT used by loss
                    if arm=="original_native":
                        assert d["candidate_evidence"] is None
                    else:
                        ev=d["candidate_evidence"]
                        assert ev["visible"]>ev["off_support"]>=0
                        assert ev["visible"]-ev["off_support"]<=8
                        assert ev["read_nonzero"]==(0 if mode=="copy_only" else ev["read_nonzero"])
                        assert ev["copy_nonzero"]==(0 if mode=="read_only" else ev["copy_nonzero"])
                        assert ev["centered_nonzero"]<=ev["visible"]
            else:
                assert g["loss_sum"]==g["wq_wk_nonzero"]==0
            replay=[x for x in rows if x["stage"]=="replay" and x["arm"]==arm and x.get("step")==step]
            score=summarize(replay)
            score.update({"loss_sum":g["loss_sum"],"supervised_tokens":g["supervised_tokens"],
                          "wq_wk_gradient_nonzero":g["wq_wk_nonzero"],
                          "geometry_sha256":opt["geometry_after_sha256"]})
            steps[str(step)]=score
        output[arm]=steps
    # The original original-native NTP geometric gradients at these final-answer
    # masks remain exactly zero, so the optimizer's WQ/WK hash must match the
    # ALL-ZERO gradient optimizer control at every step despite nonzero head learning.
    for step in range(1,9):
        a=gradient[("original_native",step)]
        b=gradient[("zero_gradient_adamw",step)]
        assert a["wq_wk_nonzero"]==b["wq_wk_nonzero"]==0
        assert optimizer[("original_native",step)]["geometry_after_sha256"]==optimizer[("zero_gradient_adamw",step)]["geometry_after_sha256"]
    actual_copy=output["copy_only"]["8"]
    actual_combined=output["combined"]["8"]
    swapped=output["combined_exchanged"]["8"]
    # These are diagnostic checks based on the *locked run*, not prerequisites
    # invented to declare success. Still require full reciprocal pairing.
    result={
        "schema":"ncq001s37/independent-audit/1",
        "receipt_sha256":sha(args.receipt),
        "receipt_rows":len(rows),
        "stages":dict(stages),
        "checkpoint_and_tokenizer_hashes_verified":True,
        "frozen_test_unopened":True,
        "candidate_surrogate_is_not_exact_sparsemax_derivative":True,
        "replay_baseline":baseline,
        "per_arm":output,
        "original_native_equals_zero_optimizer_geometry_all_steps":True,
        "copy_only_step8_rank1":actual_copy["rank1"],
        "combined_step8_rank1":actual_combined["rank1"],
        "exchanged_step8_rank1":swapped["rank1"],
        "copy_only_step8_strict_reciprocal_contexts":actual_copy["strict_reciprocal_rank1_contexts"],
        "combined_step8_strict_reciprocal_contexts":actual_combined["strict_reciprocal_rank1_contexts"],
        "exchanged_step8_strict_reciprocal_contexts":swapped["strict_reciprocal_rank1_contexts"],
        "independent_native_bptt_or_optimizer_reimplementation":False,
    }
    Path(args.summary).write_text(json.dumps(result,indent=2,sort_keys=True)+"\n")
    print(json.dumps({k:v for k,v in result.items() if k!="per_arm"},indent=2,sort_keys=True))
if __name__=="__main__":
    main()
