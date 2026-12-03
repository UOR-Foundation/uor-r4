#!/usr/bin/env python3
"""Independent S42 read-only native receipt audit. No model execution or retuning."""
import argparse,collections,hashlib,json,statistics
from pathlib import Path

MODEL="672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
TOKENIZER="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
MODES=("read_only","copy_only","combined")
ARMS={f"{m}_{lab}_{d}" for m in MODES for lab in ("correct","exchanged") for d in ("descent","reverse")}
ARMS.add("zero_gradient_adamw")
def sha(p):return hashlib.sha256(Path(p).read_bytes()).hexdigest()
def sign(x):return (x>0)-(x<0)
def key(r):return (r["row_id"],r["label"])
def summary(rows):
    assert len(rows)==16
    assert set(r["row_id"] for r in rows)==set(range(16))
    groups=collections.defaultdict(list)
    for r in rows:
        ctx=r["row"]
        groups[(ctx["article"],ctx["reverse"],ctx["swap"])].append(r)
        assert r["source_key_lag"] is True
    assert len(groups)==8 and all(len(z)==2 for z in groups.values())
    return {
        "total_original_ntp_loss":sum(int(r["real_ntp_loss"]) for r in rows),
        "train_original_ntp_loss":sum(int(r["real_ntp_loss"]) for r in rows if r["split"]=="train"),
        "article1_original_ntp_loss":sum(int(r["real_ntp_loss"]) for r in rows if r["row"]["article"]==1),
        "full_source_rank1":sum(r["full_first_head_gold_rank"]==1 for r in rows),
        "original_top8":sum(r["gold_in_head0_top8"] for r in rows),
        "positive_sparsemax_mass":sum(r["gold_positive_head0_sparsemax"] for r in rows),
        "correct_greedy_next_token":sum(r["next_token_correct"] for r in rows),
        "reciprocal_rank1_episodes":sum(all(x["full_first_head_gold_rank"]==1 for x in group) for group in groups.values()),
        "reciprocal_answer_episodes":sum(all(x["next_token_correct"] for x in group) for group in groups.values()),
        "source_score_margin_sum":sum(r["gold_minus_rival"] for r in rows),
    }
def main():
    ap=argparse.ArgumentParser()
    for item in ("receipt","checkpoint","tokenizer","summary"):ap.add_argument(item)
    a=ap.parse_args()
    rows=[json.loads(line) for line in Path(a.receipt).read_text().splitlines() if line.strip()]
    assert rows and rows[0]["stage"]=="inputs"
    h=rows[0]
    assert h["schema"]=="ncq001s42/support-objective/1"
    assert sha(a.checkpoint)==h["model_sha256"]==MODEL
    assert sha(a.tokenizer)==h["tokenizer_sha256"]==TOKENIZER
    assert not h["original_s21_test_opened"] and not h["source_addresses_used_for_training"]
    assert h["original_sparse_forward_unchanged"] and h["evaluation_historically_exposed"]
    assert h["rows"]==16 and h["target_labels"]==["correct","exchanged"]
    assert h["credit_modes"]==list(MODES)
    assert h["key_scales"]==["local","boundary"] and h["key_probe_signs"]==[-1,1]
    assert (h["small_key_step"],h["boundary_padding_score"],h["boundary_key_step_cap"])==(8192,512,1048576)
    assert (h["train_examples"],h["optimizer_steps"],h["optimizer_lr_q8"],
        h["optimizer_wd_shift"],h["optimizer_eps"],h["optimizer_seed"])==(2,4,512,20,16,42)
    stages=collections.Counter(r["stage"] for r in rows)
    assert stages["inputs"]==1 and stages["loss_parity"]==32 and stages["gradient"]==96
    assert stages["intervention_gate"]==1 and stages["optimizer_step"]==52
    assert stages["model_replay"]==16*(1+13*2)
    parity={key(r):r for r in rows if r["stage"]=="loss_parity"}
    assert len(parity)==32 and set(parity)=={(ri,lab) for ri in range(16) for lab in ("correct","exchanged")}
    for r in parity.values():
        assert r["exact_loss_parity"] and r["probe_loss"]==r["native_original_loss"]
        assert r["probe_loss"]==r["coarse_loss"]+r["fine_loss"]
        assert len(r["head0_top8"])==8 and len(set(r["head0_top8"]))==8
        assert r["visible_candidates"]>8
        assert r["off_support"]==r["visible_candidates"]-8
        assert r["query_coord_value"]!=0 and r["query_max_coord"]<64
        assert all(x in r["head0_top8"] for x in r["positive_support"])
        assert r["target_token"]==r["row"]["gold_id"] if r["label"]=="correct" else r["target_token"]==r["row"]["exchanged_id"]
    grad={(r["row_id"],r["label"],r["mode"]):r for r in rows if r["stage"]=="gradient"}
    assert len(grad)==96 and set(grad)=={
        (ri,lab,mode) for ri in range(16) for lab in ("correct","exchanged") for mode in MODES}
    for (ri,lab,mode),r in grad.items():
        assert r["original_native_loss"]==parity[(ri,lab)]["probe_loss"]
        assert r["supervised_tokens"]==1 and r["wq_wk_nonzero"]>0
        assert len(r["gradient_sha256"])==64
        assert r["visible"]==parity[(ri,lab)]["visible_candidates"]
        assert r["off_support"]==parity[(ri,lab)]["off_support"]
        assert r["read_nonzero"]==0 if mode=="copy_only" else r["read_nonzero"]>=0
        assert r["copy_nonzero"]==0 if mode=="read_only" else r["copy_nonzero"]>=0
    interventions=collections.defaultdict(list)
    rates=collections.defaultdict(lambda:collections.Counter())
    label_credit=collections.defaultdict(dict)
    for r in rows:
        if r["stage"]!="key_intervention":continue
        pk=key(r);interventions[pk].append(r)
        h=parity[pk]
        assert r["base_loss"]==h["probe_loss"]
        assert (r["entry"] in h["head0_top8"])==r["selected"]
        assert (r["entry"] in h["positive_support"])==r["positive_sparse_support"]
        assert r["query_max_coordinate"]==h["query_max_coord"]
        assert r["query_coordinate_sign"]==sign(h["query_coord_value"])
        assert r["head0_cutoff_score"]==h["cutoff_score"]
        assert set(r["scales"])=={"local","boundary"}
        assert set(r["credit"])==set(MODES)
        assert r["credit"]["copy_only"]["read"]==0
        assert r["credit"]["read_only"]["copy"]==0
        assert r["credit"]["combined"]["read"]==r["credit"]["read_only"]["read"]
        assert r["credit"]["combined"]["copy"]==r["credit"]["copy_only"]["copy"]
        assert all(r["credit"][md]["selected"]==r["selected"] for md in MODES)
        label_credit[(r["row_id"],r["entry"])][r["label"]]=r["credit"]
        for scale,p in r["scales"].items():
            assert 1<=p["requested_key_step"]<=1048576
            if scale=="local":assert p["requested_key_step"]==8192
            if scale=="boundary":assert p["requested_key_step"]==p["requested_key_step"]
            assert int(p["loss_difference"])==int(p["loss_plus"])-int(p["loss_minus"])
            assert p["actual_score_plus"]>=p["actual_score_minus"]
            assert p["selection_crossed"]==(p["plus_selected"]!=r["selected"] or p["minus_selected"]!=r["selected"])
            assert p["positive_support_changed"]==(p["plus_positive"]!=r["positive_sparse_support"] or p["minus_positive"]!=r["positive_sparse_support"])
            k=(r["label"],scale,"off" if not r["selected"] else "on")
            rates[k]["probes"]+=1
            rates[k]["native_loss_nonflat"]+=int(p["loss_plus"]!=p["loss_minus"])
            rates[k]["selection_crossed"]+=int(p["selection_crossed"])
            rates[k]["positive_support_changed"]+=int(p["positive_support_changed"])
            rates[k]["boundary_cap"]+=int(r["boundary_key_step_capped"])
            for mode in MODES:
                cc=r["credit"][mode]["centered"]
                fd=int(p["loss_difference"])
                km=(r["label"],scale,mode,"off" if not r["selected"] else "on")
                rates[km]["total"]+=1
                rates[km]["both_nonzero"]+=int(cc!=0 and fd!=0)
                rates[km]["matched_nonzero"]+=int(cc!=0 and fd!=0 and sign(cc)==sign(fd))
    for pk,rr in interventions.items():
        expected=parity[pk]["visible_candidates"]
        assert len(rr)==expected,(pk,len(rr),expected)
        assert len({r["entry"] for r in rr})==expected
        assert sum(not r["selected"] for r in rr)==parity[pk]["off_support"]
    assert len(interventions)==32
    gate=[r for r in rows if r["stage"]=="intervention_gate"][0]
    assert gate["loss_parity_cases"]==32
    assert gate["causal_candidate_label_cases"]==sum(map(len,interventions.values()))
    assert gate["baseline_exact_loss_parity"] and gate["zero_source_oracle"] and not gate["original_s21_test_opened"]
    label_changed=collections.Counter()
    for pair,z in label_credit.items():
        assert set(z)=={"correct","exchanged"}
        for mode in MODES:
            before=z["correct"][mode]["centered"]
            after=z["exchanged"][mode]["centered"]
            label_changed[mode+"_different"]+=int(before!=after)
            label_changed[mode+"_opposite_sign"]+=int(before*after<0)
    optimizer={(r["arm"],r["step"]):r for r in rows if r["stage"]=="optimizer_step"}
    assert set(optimizer)=={(arm,step) for arm in ARMS for step in range(1,5)}
    for (arm,step),r in optimizer.items():
        assert r["all_non_wq_wk_gradients_zero"]
        assert len(r["geometry_after_sha256"])==64
        if step>1 and arm!="zero_gradient_adamw":
            assert optimizer[(arm,step-1)]["geometry_after_sha256"]==r["geometry_before_sha256"]
        if arm=="zero_gradient_adamw":
            assert r["wq_wk_gradient_nonzero"]==0 and r["supervised_tokens"]==0
        else:
            assert r["supervised_tokens"]==2 and r["wq_wk_gradient_nonzero"]>0
            assert len(r["wq_wk_gradient_sha256"])==64
    repeats=collections.defaultdict(list)
    for r in rows:
        if r["stage"]=="model_replay":
            repeats[(r["arm"],r["step"])].append(r)
    assert set(repeats)=={("frozen",0)}|{(arm,st) for arm in ARMS for st in (1,4)}
    replay_summary={f"{arm}@{step}":summary(rr) for (arm,step),rr in repeats.items()}
    zero=replay_summary["zero_gradient_adamw@4"]
    qualifying=[]
    for mode in MODES:
        r_descent=replay_summary[f"{mode}_correct_descent@4"]
        reversed_arm=replay_summary[f"{mode}_correct_reverse@4"]
        criteria=(r_descent["train_original_ntp_loss"]<zero["train_original_ntp_loss"]
            and r_descent["train_original_ntp_loss"]<reversed_arm["train_original_ntp_loss"]
            and r_descent["article1_original_ntp_loss"]<zero["article1_original_ntp_loss"]
            and r_descent["reciprocal_rank1_episodes"]>zero["reciprocal_rank1_episodes"])
        if criteria:qualifying.append(mode)
    copy_sign=rates[("correct","boundary","copy_only","off")]
    copy_nonzero=copy_sign["both_nonzero"]
    copy_matched=copy_sign["matched_nonzero"]
    credit_gate=copy_nonzero>=10 and copy_matched*100>=55*copy_nonzero
    out={
      "schema":"ncq001s42/independent-audit/1",
      "receipt_sha256":sha(a.receipt),"receipt_rows":len(rows),
      "stages":dict(stages),"frozen_input_hashes_verified":True,
      "original_s21_test_unopened":True,"source_oracle_used_for_training":False,
      "exact_32_target_loss_parity":True,"all_candidate_interventions_recovered":True,
      "total_head0_candidate_label_cases":sum(map(len,interventions.values())),
      "pairwise_label_credit_differences":dict(label_changed),
      "intervention_rates":{str(k):dict(v) for k,v in sorted(rates.items(),key=lambda x:str(x[0]))},
      "copy_offsupport_boundary_nonzero_cases":copy_nonzero,
      "copy_offsupport_boundary_matched_sign":copy_matched,
      "copy_credit_gate_pass":credit_gate,
      "original_replay_baseline":replay_summary["frozen@0"],
      "replay_step4":{arm:replay_summary[f"{arm}@4"] for arm in sorted(ARMS)},
      "optimizer_objective_and_reciprocal_qualifying_modes":qualifying,
      "original_native_forward_modified":False,
      "surrogate_is_exact_sparsemax_gradient":False,
      "independently_rederived_native_backward":False,
    }
    Path(a.summary).write_text(json.dumps(out,indent=2,sort_keys=True)+"\n")
    print(json.dumps({k:v for k,v in out.items() if k not in ("intervention_rates","replay_step4")},indent=2,sort_keys=True))
if __name__=="__main__":main()
