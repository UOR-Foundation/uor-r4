#!/usr/bin/env python3
"""AR027f saved-only independent first-dead-edge trace audit."""
import collections,hashlib,json,sys
from pathlib import Path
names=("ring1","ring7")
out={"schema":"ar027f/native-gradient-dead-edge/1","status":"PASS",
     "scope":"saved original-native KvOriginalCreditStep trace only; no BPTT replay","runs":[]}
FIELDS=("picked","sparse_support","dx_nonzero","dr_nonzero","read_dp_nonzero",
        "combined_dp_nonzero","dz_nonzero","q_product_pre_nonzero",
        "q_product_post_nonzero","k_product_pre_nonzero",
        "k_product_post_nonzero","dq_full_nonzero","dc_full_nonzero",
        "wq_param_nonzero_after","wk_param_nonzero_after")
for name,path in zip(names,sys.argv[1:]):
    raw=Path(path).read_bytes()
    rows=[json.loads(x) for x in raw.splitlines()]
    count=collections.Counter(x["stage"] for x in rows)
    assert count=={"AR027F_ORIGINAL_NATIVE_CREDIT_TRACE":96,"seal":1,
                   "identity_parity":1,"angular_finite_difference_probe":1,
                   "AR027F_TRACE_COMPLETE":1},count
    seal=next(x for x in rows if x["stage"]=="seal")
    assert seal["cross_plane_variant"]==name
    assert seal["original_checkpoint_sha256"]=="672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
    assert seal["original_tokenizer_sha256"]=="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
    assert seal["train_articles"]==[0,2,3] and seal["strict_articles"]==[1,4,5]
    assert seal["no_S21_TEST_access"] and seal["no_artifact_promotion"]
    last=rows[-1]; assert last["stage"]=="AR027F_TRACE_COMPLETE"
    assert last["frozen_model_unchanged"] and last["no_S21_TEST_access"] and last["no_model_promotion"]
    traces=[x for x in rows if x["stage"]=="AR027F_ORIGINAL_NATIVE_CREDIT_TRACE"]
    groups=collections.defaultdict(list)
    for x in traces:
        assert x["article"] in (0,2,3) and x["side"] in (0,1)
        assert isinstance(x["actual_original_BPE_loss"],int)
        assert len(x["trace_rows"])>0
        groups[x["arm"]].append(x)
    assert set(groups)=={"global_original_BPE_control",
        "conditioned_transport_only_original_BPE",
        "conditioned_upstream_original_BPE_train",
        "conditioned_upstream_wrong_BPE_control"}
    assert all(len(x)==24 for x in groups.values())
    assert len({(x["article"],x["reverse"],x["swap"],x["side"]) for x in groups["conditioned_upstream_original_BPE_train"]})==24
    focus=groups["conditioned_upstream_original_BPE_train"]
    totals={field:sum(int(step[field]) for x in focus for step in x["trace_rows"])
            for field in FIELDS}
    # Original native gradient evidence counts are additive over token backprop steps.
    assert totals["dz_nonzero"]<=totals["combined_dp_nonzero"]
    assert totals["q_product_post_nonzero"]<=totals["q_product_pre_nonzero"]
    assert totals["k_product_post_nonzero"]<=totals["k_product_pre_nonzero"]
    active=sum(bool(x["wq_group_nonzero"] or x["wk_group_nonzero"]) for x in focus)
    summary={"topology":name,"sha256":hashlib.sha256(raw).hexdigest(),
             "records":len(rows),"training_cases":len(focus),
             "cases_with_nonzero_projector_gradient":active,"step_stage_totals":totals,
             "first_observed_zero_edge":"combined dp to dz (subtraction of selected mean); no observed post-dz signal"
                 if totals["combined_dp_nonzero"] and not totals["dz_nonzero"] else "not universal"}
    out["runs"].append(summary)
assert out["runs"][0]["step_stage_totals"]["dz_nonzero"]>0
assert out["runs"][1]["step_stage_totals"]["combined_dp_nonzero"]>0
assert out["runs"][1]["step_stage_totals"]["dz_nonzero"]==0
assert out["runs"][1]["cases_with_nonzero_projector_gradient"]==0
print(json.dumps(out,sort_keys=True,indent=2))
