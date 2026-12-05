#!/usr/bin/env python3
"""Saved-receipt-only independent AR027d native source and outcome audit.

This does NOT reimplement Rust BPTT, model forward, or native AdamW.
"""
import collections
import hashlib
import json
import sys
from pathlib import Path

MODEL = "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
TOKEN = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
ARMS = (
    "baseline", "identity", "fixed_angles", "global_original_BPE_control",
    "conditioned_transport_only_original_BPE", "conditioned_upstream_original_BPE_train",
    "conditioned_upstream_wrong_BPE_control",
)
STAGES = {"seal":1, "identity_parity":1, "angular_finite_difference_probe":1,
          "train_original_BPE_gradient":192, "train_transport_step":8,
          "upstream_gradient_support":4, "trained_before_strict":1,
          "readout":168, "strict_pair":84, "ordinary":28, "arm_summary":7, "summary":1}

def require(ok, msg):
    if not ok:
        raise AssertionError(msg)

def score(q, k):
    require(len(q) == len(k) == 64, "64D source read invariant")
    a = sum(int(x)*int(y) for x,y in zip(q,k))
    return max(-(1<<31),min((1<<31)-1,(a + (1<<17)) >> 18))

def audit(path):
    raw = Path(path).read_bytes()
    rows = [json.loads(line) for line in raw.splitlines()]
    counts = collections.Counter(r["stage"] for r in rows)
    require(dict(counts) == STAGES, f"record census {counts}")
    seal = next(r for r in rows if r["stage"] == "seal")
    require(seal["original_checkpoint_sha256"] == MODEL, "checkpoint mismatch")
    require(seal["original_tokenizer_sha256"] == TOKEN, "tokenizer mismatch")
    require(seal["train_articles"] == [0,2,3] and seal["strict_articles"] == [1,4,5],
            "frozen article partition")
    require(seal["no_artifact_promotion"] and seal["no_S21_TEST_access"],
            "seal integrity")
    before = next(r for r in rows if r["stage"] == "trained_before_strict")
    require(before["no_strict_labels_used_in_optimizer"] and
            before["original_model_checkpoint_unchanged"], "strict preseal")
    by_stage = lambda n: [r for r in rows if r["stage"] == n]
    readouts = {}
    for r in by_stage("readout"):
        key = tuple(r[k] for k in ("arm","article","reverse","swap","side"))
        require(key not in readouts, f"duplicate readout {key}")
        readouts[key] = r
        require(r["native_prepared_reference_parity_exact"], "native parity")
        require(r["physical_writer_lag_exact"], "writer lag")
        require(r["true_masked_NTP_equals_probe"], "native objective")
        require(r["correct"] == (r["actual_original_greedy"] == r["original_next_BPE_target"]),
                "actual BPE truth mismatch")
        require(r["original_native_masked_next_BPE_loss"] ==
                r["coarse_loss"] + r["fine_loss"], "hierarchical masked NTP sum")
        require(score(r["q64"], r["physical_actor0_k64"]) ==
                r["physical_score_actor0"], "independent actor0 source score")
        require(score(r["q64"], r["physical_actor1_k64"]) ==
                r["physical_score_actor1"], "independent actor1 source score")
        require(r["physical_score_actor0"]-r["physical_score_actor1"] ==
                r["physical_margin_actor0_minus_actor1"], "physical margin")
    pairs=collections.defaultdict(list)
    for r in by_stage("strict_pair"):
        key=(r["arm"],r["article"],r["reverse"],r["swap"])
        require(key not in pairs, f"duplicate pair {key}")
        a=readouts[key+(0,)]; b=readouts[key+(1,)]
        require(a["physical_actor0_k64"]==b["physical_actor0_k64"] and
                a["physical_actor1_k64"]==b["physical_actor1_k64"],
                f"physical writer changed on question swap {key}")
        require(a["physical_actor0_step"]==b["physical_actor0_step"] and
                a["physical_actor1_step"]==b["physical_actor1_step"], "writer step changed")
        m0=a["physical_margin_actor0_minus_actor1"]
        m1=b["physical_margin_actor0_minus_actor1"]
        require(r["actor0_query_margin"]==m0 and r["actor1_query_margin"]==m1,
                "pair margin mismatch")
        require(r["physical_source_reciprocal"]==(m0>0 and m1<0),
                "independent physical reciprocal mismatch")
        require(r["generated_actual_reciprocal"]==(a["correct"] and b["correct"]),
                "independent native generated reciprocal mismatch")
        require(r["second_presented_native_BPE_correct"]==
                (a["correct"] if r["reverse"] else b["correct"]), "second presented")
        require(r["original_same_physical_writer_K64_across_queries"], "native writer assertion")
        pairs[r["arm"]].append(r)
    ordinary=collections.defaultdict(list)
    for r in by_stage("ordinary"):
        require(r["reference_prepared_and_original_BPTT_agree"], "ordinary parity")
        require(r["original_true_NTP"]==r["coarse_loss"]+r["fine_loss"],"ordinary NTP")
        require(r["correct"]==(r["greedy"]==r["target"]),"ordinary true token")
        ordinary[r["arm"]].append(r)
    outputs={}
    summaries={r["arm"]:r for r in by_stage("arm_summary")}
    require(set(summaries)==set(ARMS), "arm inventory")
    for arm in ARMS:
        reads=[r for k,r in readouts.items() if k[0]==arm]
        p=pairs[arm]; o=ordinary[arm]; s=summaries[arm]
        require(len(reads)==24 and len(p)==12 and len(o)==4,"per-arm evaluation census")
        scalars={
          "strict24_original_true_next_BPE_loss":sum(r["original_native_masked_next_BPE_loss"] for r in reads),
          "strict_actual_correct_BPE":sum(r["correct"] for r in reads),
          "physical_reciprocal":sum(r["physical_source_reciprocal"] for r in p),
          "actual_generated_reciprocal":sum(r["generated_actual_reciprocal"] for r in p),
          "real_second_presented_BPE_correct":sum(r["second_presented_native_BPE_correct"] for r in p),
          "ordinary4_original_NTP":sum(r["original_true_NTP"] for r in o),
          "ordinary4_actual_correct_BPE":sum(r["correct"] for r in o),
          "positive_actor_margin_separation_pairs":sum(r["actor0_query_margin"]>r["actor1_query_margin"] for r in p),
          "actor_margin_separation_sum":sum(r["actor0_query_margin"]-r["actor1_query_margin"] for r in p)
        }
        for k,v in scalars.items():
            require(int(s[k])==v,f"{arm}: summary differs on {k}")
        outputs[arm]=scalars
    supports=by_stage("upstream_gradient_support")
    require(set((r["arm"],r["epoch"]) for r in supports)==
            {(a,e) for a in ARMS[-2:] for e in (0,1)}, "upstream gradients are paired")
    summary=by_stage("summary")[0]
    require(summary["S21_TEST_unopened"] and not summary["model_checkpoint_promoted"] and
            summary["original_frozen_checkpoint_unchanged"],"native final seal")
    require(not summary["ar027_semantic_promotion_gate"], "native expected no promotion")
    require(all(outputs[a]["physical_reciprocal"]<2 or
                outputs[a]["actual_generated_reciprocal"]<1 or
                outputs[a]["real_second_presented_BPE_correct"]<1 or
                outputs[a]["ordinary4_original_NTP"]>outputs["baseline"]["ordinary4_original_NTP"]
                for a in ARMS), "unexpected promotable arm needs separate review")
    return {"sha256": hashlib.sha256(raw).hexdigest(),"records":len(rows),
            "stage_counts":dict(sorted(counts.items())), "metrics":outputs,
            "upstream_gradient_support":supports,
            "scientific_disposition":"NO_PROMOTION; native semantic generation and source binding are separately audited from saved physical Q/K receipts",
            "audit_scope":"saved-only; does not reconstruct BPTT, AdamW or original model inference"}

if __name__=="__main__":
    require(len(sys.argv) in (2,3),"usage: audit.py original.jsonl [analytic.jsonl]")
    rs=[audit(p) for p in sys.argv[1:]]
    if len(rs)==2:
        for arm in ("baseline","identity","fixed_angles"):
            require(rs[0]["metrics"][arm]==rs[1]["metrics"][arm],
                    f"frozen forward control mismatch between variants: {arm}")
    print(json.dumps({"schema":"ar027d/saved-only-independent-audit/1",
                      "status":"PASS","runs":rs},sort_keys=True,indent=2))
