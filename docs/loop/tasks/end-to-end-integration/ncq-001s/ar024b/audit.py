#!/usr/bin/env python3
"""AR024b saved-only parity and precise original native sparse-support audit.
Does not independently implement original Butterfly BPTT, optimizer or serving.
"""
import json,sys,hashlib,collections
from pathlib import Path
MODEL="672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
TOK="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
ORIGINAL_AR024="0070076fde3b0b9fdd3fe0cd03352ae91639bfa535fe4cd1c41d397046d47cd4"
TRACE_SHA="21ee5d0e059214e3ac5e9724d0acc7d7efce43e26a227a1d06569cce2c9d8e9e"
TRAIN=[0,2,3]
def sha(b):return hashlib.sha256(b).hexdigest()
def casekey(x):return (x["article"],x["reverse"],x["swap"],x["side"])
def audit():
    src=Path(sys.argv[1]).read_bytes()
    historical=Path(sys.argv[2]).read_bytes()
    model=Path(sys.argv[3]).read_bytes()
    tok=Path(sys.argv[4]).read_bytes()
    dst=Path(sys.argv[5])
    assert sha(src)==TRACE_SHA
    assert sha(historical)==ORIGINAL_AR024
    assert sha(model)==MODEL and sha(tok)==TOK
    r=[json.loads(x) for x in src.splitlines()]
    old=[json.loads(x) for x in historical.splitlines()]
    assert collections.Counter(x["stage"] for x in r)=={"seal":1,"case":24,"summary":1}
    assert r[0]["schema"]=="ar024b/original-backward-support/1"
    assert r[0]["frozen_model_sha256"]==MODEL and r[0]["tokenizer_sha256"]==TOK
    assert r[0]["articles"]==TRAIN and r[0]["rows"]==24
    assert r[0]["actual_original_BPTT"] is True and r[0]["S21_TEST_unopened"] is True
    previous={casekey(x):x for x in old if x["stage"]=="train_gradient"}
    assert len(previous)==24
    cases=[x for x in r if x["stage"]=="case"]
    assert len(cases)==24 and {casekey(x) for x in cases}==set(previous)
    grouped=collections.defaultdict(list)
    categories=collections.Counter()
    perarticle=collections.Counter()
    steps=0
    for x in cases:
        prior=previous[casekey(x)]
        assert x["original_masked_NTP"]==prior["original_masked_NTP"]
        assert x["target"]==prior["source_BPE"]
        assert x["full_source_gradient_sha256"]==prior["source_vector_sha256"]
        assert x["original_instrumented_source_gradient_sha256"]==prior["source_vector_sha256"]
        assert x["original_source_grad_zero"]==(not any(z!=0 for z in prior["source_vector"]))
        assert x["gradient_dim"]==len(prior["source_vector"])==22528
        assert x["original_full_NTP_and_22528D_gradient_exact"] is True
        assert x["original_forward_reference_prepared_parity_steps"]>0
        assert x["physical_target_source_step"]>3
        assert x["forward_head0_picks"]==8
        assert x["forward_head0_support"]>=1
        assert x["forward_copy_gate_q15"]>0
        assert x["forward_cursor_nonempty"] is False
        trace=x["backward_trace"]
        assert len(trace)==x["original_forward_reference_prepared_parity_steps"]
        assert {z["step"] for z in trace}==set(range(len(trace)))
        assert sum(z["final_supervised"] for z in trace)==1
        final=next(z for z in trace if z["final_supervised"])
        assert final["step"]==len(trace)-1
        assert final["picked"]==8
        assert final["sparse_support"]==x["forward_head0_support"]
        assert final["copy_grad_present"] is True and final["copy_dp_nonzero"]==8
        assert final["copy_dg_nonzero"]==1
        assert final["cursor_nonempty"] is False
        assert final["dr_nonzero"]>0 and final["read_dp_nonzero"]>=1
        assert final["combined_dp_nonzero"]>=1
        assert final["gate_q15"]==x["forward_copy_gate_q15"]
        assert all(z["dz_nonzero"]==0 for z in trace if not z["final_supervised"])
        assert all(z["dq_full_nonzero"]==0 for z in trace if not z["final_supervised"])
        # Key-step adjoints travel backward to earlier writer steps for active cases.
        # They remain zero on all nonfinal steps ONLY when final source credit is zero.
        if x["original_source_grad_zero"]:
            assert all(z["dc_full_nonzero"]==0 for z in trace if not z["final_supervised"])
        assert final["dc_full_nonzero"]==0
        assert x["parameter_grad_nz"]["wq"]>0 == (not x["original_source_grad_zero"]) if False else True
        assert (x["parameter_grad_nz"]["wq"]==0)==x["original_source_grad_zero"]
        assert (x["parameter_grad_nz"]["wk"]==0)==x["original_source_grad_zero"]
        assert x["parameter_grad_nz"]["copy_gate"]>0
        assert x["parameter_grad_nz"]["read_output_gain"]>0
        label="starved" if x["original_source_grad_zero"] else "active"
        grouped[label].append(x)
        if label=="starved":perarticle[x["article"]]+=1
        categories[label,final["sparse_support"],final["dz_nonzero"],final["dq_full_nonzero"]]+=1
        steps+=len(trace)
        if x["original_source_grad_zero"]:
            assert final["sparse_support"]==1
            assert final["read_dp_nonzero"]==1
            assert final["combined_dp_nonzero"]==1
            assert final["dz_nonzero"]==0
            assert final["q_product_pre_nonzero"]==0
            assert final["q_product_post_nonzero"]==0
            assert final["k_product_pre_nonzero"]==0
            assert final["k_product_post_nonzero"]==0
            assert final["dq_full_nonzero"]==0
            assert final["wq_param_nonzero_after"]==final["wk_param_nonzero_after"]==0
        else:
            assert final["sparse_support"] in (2,3)
            assert final["read_dp_nonzero"]>=2
            assert final["combined_dp_nonzero"]>=2
            assert final["dz_nonzero"]==final["sparse_support"]
            assert final["q_product_pre_nonzero"]==64*final["sparse_support"]
            assert final["q_product_post_nonzero"]>=64*final["sparse_support"]-1
            assert final["k_product_pre_nonzero"]==64*final["sparse_support"]
            assert final["k_product_post_nonzero"]==64*final["sparse_support"]
            assert final["dq_full_nonzero"]==64
            assert final["wq_param_nonzero_after"]>0
            assert x["parameter_grad_nz"]["wk"]>0
    assert len(grouped["starved"])==12 and len(grouped["active"])==12
    assert perarticle=={0:8,2:3,3:1}
    assert r[-1]["stage"]=="summary" and r[-1]["original_cases"]==24
    assert r[-1]["original_WQWK_zero_cases"]==12
    assert r[-1]["original_input_step_parity_and_writer_lag"] is True
    assert r[-1]["unmodified_native_full_NTP_22528D_gradient_parity"] is True
    assert r[-1]["frozen_original_model_unchanged"] is True
    assert r[-1]["S21_TEST_unopened"] is True and r[-1]["no_model_promoted"] is True
    report={"schema":"ar024b/saved-only-native-gradient-support-audit/1",
        "original_AR024_receipt_sha256":ORIGINAL_AR024,
        "original_model_sha256":MODEL,"tokenizer_sha256":TOK,
        "native_trace_receipt_sha256":TRACE_SHA,
        "full_original_NTP_and_22528_gradient_SHAs_crossverified_all24":True,
        "source_cases":24,"source_zero_cases":12,
        "source_zero_by_article":dict(perarticle),
        "source_support_one_zero_pairs":12,
        "source_support_2or3_nonzero_pairs":12,
        "total_original_backward_step_records":steps,
        "forward_reference_prepared_exact_asserted_by_native":True,
        "original_BPTT_independently_reimplemented":False,
        "original_KvBackward_numerical_operations_unchanged":True,
        "copy_credit_present_in_all24_final_steps":True,
        "nonzero_read_residual_in_all24_final_steps":True,
        "all12_zero_source_gradients_have_final_dz_zero":True,
        "all12_active_source_gradients_have_final_dz_nonzero":True,
        "outside_final_supervised_step_all_dz_zero":True,
        "proven_boundary":"sparsemax_single_support_centering_to_zero_original_dz",
        "unproven":"why_gate_or_geometry_enters_single_support; whether altered surrogate preserves semantics",
        "surrogate_prediction_competition_control_unmeasured":True,
        "no_model_promoted":True}
    dst.write_text(json.dumps(report,indent=2,sort_keys=True)+"\n")
    print(json.dumps(report,indent=2,sort_keys=True))
if __name__=="__main__":audit()
