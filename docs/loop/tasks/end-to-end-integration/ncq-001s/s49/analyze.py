#!/usr/bin/env python3
"""Independent fixed-grid, loss, and reciprocal positional-bias audit of S49 receipt."""
import argparse,collections,hashlib,json
from pathlib import Path
MODEL="672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
TOKENIZER="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
ARMS=("zero","unbalanced_copy","balanced_copy","balanced_reverse")
STEPS=(0,8,32,128)
NOVEL=(2,3,4,5)
ORDINARY=("The river flowed beneath the ancient bridge",
"Soft rain settled across the distant valley",
"Quiet footsteps echoed along the empty corridor",
"Bright stars appeared above the mountain ridge")
def sha(p):return hashlib.sha256(Path(p).read_bytes()).hexdigest()
def reciprocal(rows,which):
    grouped=collections.defaultdict(list)
    for r in rows:
        c=r["row"]
        grouped[(c["article"],c["reverse"],c["swap"])].append(r)
    assert all(len(x)==2 for x in grouped.values())
    return sum(all(r[which] for r in values) for values in grouped.values())
def stats(rows):
    assert rows
    return {"count":len(rows),
    "gold_rank1":sum(x["full_first_head_gold_rank"]==1 for x in rows),
    "gold_top8":sum(x["gold_in_head0_top8"] for x in rows),
    "gold_positive":sum(x["gold_positive_head0_sparsemax"] for x in rows),
    "greedy_correct":sum(x["next_token_correct"] for x in rows),
    "reciprocal_gold_rank1":reciprocal(rows,"full_rank1_bool"),
    "reciprocal_gold_positive":reciprocal(rows,"gold_positive_head0_sparsemax"),
    "reciprocal_greedy_correct":reciprocal(rows,"next_token_correct"),
    "by_order":{str(order):{
        "n":len(rs),
        "greedy":sum(x["next_token_correct"] for x in rs),
        "positive":sum(x["gold_positive_head0_sparsemax"] for x in rs)}
        for order in (False,True) for rs in [[r for r in rows if r["row"]["reverse"]==order]]},
    "by_queried_side":{str(side):{
        "n":len(rs),
        "greedy":sum(x["next_token_correct"] for x in rs),
        "positive":sum(x["gold_positive_head0_sparsemax"] for x in rs)}
        for side in (0,1) for rs in [[r for r in rows if r["row"]["side"]==side]]}
    }
def run():
    ap=argparse.ArgumentParser()
    for f in ("receipt","checkpoint","tokenizer","summary"):ap.add_argument(f)
    a=ap.parse_args()
    rows=[json.loads(line) for line in Path(a.receipt).read_text().splitlines() if line.strip()]
    assert rows[0]["stage"]=="input_seal"
    h=rows[0]
    assert h["schema"]=="ncq001s49/content-vs-position/1"
    assert sha(a.checkpoint)==h["model_sha256"]==MODEL
    assert sha(a.tokenizer)==h["tokenizer_sha256"]==TOKENIZER
    assert not h["s21_test_opened"] and not h["source_address_training"]
    assert h["production_sparse_forward_unchanged"] and not h["weights_saved"]
    assert h["train2_size"]==2 and h["counterbalanced_train_size"]==8
    assert h["article1_holdout_size"]==8 and h["novel_evaluation_size"]==16
    assert tuple(h["novel_articles"])==NOVEL
    assert tuple(h["optimizer_arms"])==ARMS
    assert h["optimizer_steps"]==128 and tuple(h["optimizer_checkpoints"])==STEPS
    assert (h["adam_lr_q8"],h["adam_wd_shift"],h["adam_eps"],h["adam_seed"])==(512,20,16,49)
    assert tuple(h["ordinary_text_controls"])==ORDINARY
    original_contexts=h["novel_contexts"]
    assert len(original_contexts)==16 and [x["row_id"] for x in original_contexts]==list(range(16))
    assert len({x["prefix_sha256"] for x in original_contexts})==16
    assert len({x["text"] for x in original_contexts})==16
    assert all("carry?" in x["text"] for x in original_contexts)
    assert sum("Which item" in x["text"] for x in original_contexts)==8
    assert sum("What did" in x["text"] for x in original_contexts)==8
    counts=collections.Counter(r["stage"] for r in rows)
    assert counts=={"input_seal":1,"gradient_seal":1,"state":16,
        "evaluation":192,"novel_panel_loss":4,"integrity_gate":1}
    grad=[r for r in rows if r["stage"]=="gradient_seal"][0]
    assert grad["gradient_divisor"]==4 and grad["gradient_normalized_toward_zero"]
    assert grad["copy2_original_loss"]>0 and grad["copy8_original_loss"]>0
    assert grad["copy2_nonzero"]>0 and grad["copy8_mean_nonzero"]>0
    assert grad["copy8_mean_nonzero"]<=grad["copy8_raw_nonzero"]
    assert all(len(grad[k])==64 for k in ("copy2_sha256","copy8_raw_sha256","copy8_mean_sha256"))
    state={(r["arm"],r["step"]):r for r in rows if r["stage"]=="state"}
    assert set(state)=={(arm,step) for arm in ARMS for step in STEPS}
    assert all(state[(arm,0)]["train8_counterbalanced_ntp_loss"]==
        state[("zero",0)]["train8_counterbalanced_ntp_loss"] for arm in ARMS)
    assert all(state[(arm,0)]["train2_original_ntp_loss"]==
        state[("zero",0)]["train2_original_ntp_loss"] for arm in ARMS)
    for (arm,step),r in state.items():
        assert r["train2_original_ntp_loss"]>0 and r["train8_counterbalanced_ntp_loss"]>0
        assert r["article1_original_ntp_loss"]>0
        assert len(r["shared_WQWK_sha256"])==64 and len(r["zero_control_original_WQWK_sha256"])==64
        assert r["ordinary_text_original_ntp_loss"]>0 if step==128 else r["ordinary_text_original_ntp_loss"] is None
    assert all(state[("zero",step)]["shared_WQWK_sha256"]==
        state[(arm,step)]["zero_control_original_WQWK_sha256"] for arm in ARMS for step in STEPS)
    evals=collections.defaultdict(list)
    for r in rows:
        if r["stage"]!="evaluation":continue
        assert r["arm"] in ARMS and r["step"] in (0,128)
        assert r["panel"] in ("s25_exposed","novel_unseen_context")
        assert r["source_key_lag"] and r["source_annotations_evaluation_only"]
        assert r["gold_positive_head0_sparsemax"] in (True,False)
        assert not r["gold_positive_head0_sparsemax"] or r["gold_in_head0_top8"]
        assert r["full_first_head_gold_rank"]>=1
        assert r["row"]["gold_source_step"]!=r["row"]["rival_source_step"]
        assert r["row"]["article"] in (0,1) if r["panel"]=="s25_exposed" else r["row"]["article"] in NOVEL
        r["full_rank1_bool"]=r["full_first_head_gold_rank"]==1
        evals[(r["arm"],r["step"],r["panel"])].append(r)
    expected={(arm,step,"s25_exposed") for arm in ARMS for step in (0,128)}
    expected|={(arm,128,"novel_unseen_context") for arm in ARMS}
    assert set(evals)==expected
    assert all(len(v)==16 for v in evals.values())
    for key,v in evals.items():
        assert {x["row_id"] for x in v}==set(range(16))
        for j,r in enumerate(sorted(v,key=lambda x:x["row_id"])):
            assert r["row_id"]==j
            if key[2]=="s25_exposed":
                assert r["row"]["article"]==j//8
            else:
                assert r["row"]["article"]==NOVEL[j//4]
                assert r["row"]["reverse"]==(j%4>=2)
                assert r["row"]["side"]==j%2
    novel_losses={r["arm"]:r for r in rows if r["stage"]=="novel_panel_loss"}
    assert set(novel_losses)==set(ARMS)
    assert all(v["rows"]==16 and v["step"]==128 and v["original_native_loss"]>0 for v in novel_losses.values())
    gate=[r for r in rows if r["stage"]=="integrity_gate"][0]
    assert gate["completed_arms"]==4 and gate["full_adamw_steps_per_arm"]==128
    assert gate["registered_counterbalanced_train8_rows"]==8
    assert gate["independent_article1_rows"]==8
    assert gate["independent_novel_rows"]==16
    assert gate["original_train2_rows"]==2
    assert not gate["reserved_s21_test_opened"] and not gate["source_addresses_training"]
    metrics={f"{arm}@{step}:{panel}":stats(v) for (arm,step,panel),v in evals.items()}
    z=state[("zero",128)];u=state[("unbalanced_copy",128)]
    b=state[("balanced_copy",128)];reverse=state[("balanced_reverse",128)]
    eval_bal=metrics["balanced_copy@128:s25_exposed"]
    eval_zero=metrics["zero@128:s25_exposed"]
    eval_unbal=metrics["unbalanced_copy@128:s25_exposed"]
    novel_bal=metrics["balanced_copy@128:novel_unseen_context"]
    novel_unbal=metrics["unbalanced_copy@128:novel_unseen_context"]
    reciprocal_gate=(
        eval_bal["reciprocal_gold_positive"]>=2 and
        eval_bal["reciprocal_greedy_correct"]>=2 and
        eval_bal["reciprocal_gold_positive"]>eval_zero["reciprocal_gold_positive"] and
        eval_bal["reciprocal_gold_positive"]>eval_unbal["reciprocal_gold_positive"] and
        eval_bal["reciprocal_greedy_correct"]>eval_zero["reciprocal_greedy_correct"] and
        eval_bal["reciprocal_greedy_correct"]>eval_unbal["reciprocal_greedy_correct"])
    novel_gate=novel_bal["greedy_correct"]>=4 and novel_bal["gold_positive"]>=8
    novel_gate&=all(novel_bal["by_order"][str(i)]["greedy"]>0 for i in (False,True))
    novel_gate&=all(novel_bal["by_queried_side"][str(i)]["greedy"]>0 for i in (0,1))
    article1_gate=b["article1_original_ntp_loss"]<z["article1_original_ntp_loss"] and b["article1_original_ntp_loss"]<u["article1_original_ntp_loss"]
    ordinary_gate=b["ordinary_text_original_ntp_loss"]<=z["ordinary_text_original_ntp_loss"]
    train_gate=b["train8_counterbalanced_ntp_loss"]<reverse["train8_counterbalanced_ntp_loss"]
    pass_full=reciprocal_gate and novel_gate and article1_gate and ordinary_gate and train_gate
    out={
        "schema":"ncq001s49/independent-audit/1","receipt_rows":len(rows),
        "receipt_sha256":sha(a.receipt),"stage_counts":dict(counts),
        "original_checkpoint_tokenizer_verified":True,
        "s21_test_sealed":True,
        "source_address_training":False,
        "fixed_training_panels":True,
        "novel_16_lexical_and_order_variation_verified":True,
        "all_4_original_adamw_128step_arms_verified":True,
        "original_full_native_backward_independently_derived":False,
        "source_evaluation_metrics":metrics,
        "native_original_ntp_step128":{arm:{
            "train2":state[(arm,128)]["train2_original_ntp_loss"],
            "train8":state[(arm,128)]["train8_counterbalanced_ntp_loss"],
            "article1":state[(arm,128)]["article1_original_ntp_loss"],
            "ordinary":state[(arm,128)]["ordinary_text_original_ntp_loss"],
            "novel":novel_losses[arm]["original_native_loss"]} for arm in ARMS},
        "novel_compare_balanced_minus_unbalanced":{
            "greedy":novel_bal["greedy_correct"]-novel_unbal["greedy_correct"],
            "positive":novel_bal["gold_positive"]-novel_unbal["gold_positive"],
        },
        "reciprocal_gold_positive_gate":reciprocal_gate,
        "novel_position_invariance_gate":novel_gate,
        "article1_holdout_gate":article1_gate,
        "ordinary_text_holdout_gate":ordinary_gate,
        "train_descent_versus_reverse_gate":train_gate,
        "qualified_general_learning":pass_full,
        "new_checkpoint_promoted":False,
    }
    Path(a.summary).write_text(json.dumps(out,sort_keys=True,indent=2)+"\n")
    print(json.dumps({k:v for k,v in out.items() if k!="source_evaluation_metrics"},sort_keys=True,indent=2))
if __name__=="__main__":run()
