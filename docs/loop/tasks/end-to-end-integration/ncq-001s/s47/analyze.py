#!/usr/bin/env python3
"""Independent read-only audit of the pinned S47 cumulative native-AdamW experiment."""
import argparse,collections,hashlib,json
from pathlib import Path

MODEL="672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
TOKENIZER="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
MASKS=("joint_full","joint_b_out");SEEDS=(46,47);MAGS=(64,256)
DIRECT=(64,512);CHECKS=(0,1,8,32,128)
ORDINARY=(
 "The river flowed beneath the ancient bridge",
 "Soft rain settled across the distant valley",
 "Quiet footsteps echoed along the empty corridor",
 "Bright stars appeared above the mountain ridge",
)
def sha(path):return hashlib.sha256(Path(path).read_bytes()).hexdigest()
def b(x):return bool(x)
def main():
    p=argparse.ArgumentParser()
    for name in ("receipt","checkpoint","tokenizer","summary"):p.add_argument(name)
    a=p.parse_args()
    rows=[json.loads(s) for s in Path(a.receipt).read_text().splitlines() if s.strip()]
    assert rows and rows[0]["stage"]=="input_seal"
    h=rows[0]
    assert h["schema"]=="ncq001s47/cumulative-native-trust-region/1"
    assert sha(a.checkpoint)==h["model_sha256"]==MODEL
    assert sha(a.tokenizer)==h["tokenizer_sha256"]==TOKENIZER
    assert h["original_s21_test_opened"] is False
    assert h["no_source_address_training"] and h["original_sparse_forward_unchanged"]
    assert h["model_checkpoint_saved"] is False and h["source_annotations_training"] is False
    assert tuple(h["masks"])==MASKS and tuple(h["seeds"])==SEEDS
    assert tuple(h["optimizer_gradient_magnitudes"])==MAGS
    assert tuple(h["parameter_polarities"])==(1,-1)
    assert tuple(h["direct_amplitudes"])==DIRECT
    assert tuple(h["checkpoint_steps"])==CHECKS
    assert h["total_optimizer_steps"]==128
    assert (h["original_optimizer_lr_q8"],h["wd_shift"],h["eps"],h["seed"])==(512,20,16,47)
    assert h["train_examples"]==2 and h["s25_exposed_replay_rows"]==16
    assert tuple(h["ordinary_text_controls"])==ORDINARY
    assert all(h[x]>0 for x in ("original_train_loss","original_article1_loss","original_ordinary_loss"))
    stages=collections.Counter(r["stage"] for r in rows)
    required={"input_seal":1,"native_gradients":1,"direct_reference":8,
        "optimizer_checkpoint":95,"optimizer_delta":80,
        "read_credit_delta":10,"replay":80,
        "reachability_gate":1,"learning_gate":1}
    assert stages==required,(stages,required)
    grads=[r for r in rows if r["stage"]=="native_gradients"][0]
    assert grads["original_nz"]>=0 and grads["read_only_surrogate_nz"]>=0
    assert len(grads["original_gradient_sha256"])==len(grads["research_gradient_sha256"])==64
    refs={(r["mask"],r["seed"],r["amplitude"]):r for r in rows if r["stage"]=="direct_reference"}
    assert set(refs)=={(mask,seed,amp) for mask in MASKS for seed in SEEDS for amp in DIRECT}
    reference_l1={}
    for (mask,seed,amp),r in refs.items():
        assert r["loss_plus"]>0 and r["loss_minus"]>0
        assert len(r["support_plus"])==len(r["support_minus"])==2
        for s in r["support_plus"]+r["support_minus"]:
            assert s["positive"]==s["gold_positive"]
            assert not s["positive"] or s["picked"]
            assert set(s)=={"picked","positive","rank1","correct_next","gold_positive"}
        for pref in ("plus","minus"):
            changed=r[pref+"_moved"];l1=int(r[pref+"_l1"]);l2=int(r[pref+"_l2"])
            assert changed>=0 and changed<=22528
            assert l1>=changed and l2>=changed
            assert 0<=r[pref+"_clipped"]<=changed
        if amp==512:
            reference_l1[(mask,seed)]=int(r["plus_l1"])
            assert reference_l1[(mask,seed)]>0
    zeros={r["step"]:r for r in rows if r["stage"]=="optimizer_checkpoint" and r["arm"]=="zero_gradient"}
    assert set(zeros)==set(CHECKS)
    for step,r in zeros.items():
        assert r["kind"]=="zero" and r["step"]==step
        assert r["mask"] is None and r["seed"] is None and r["polarity"] is None
        assert r["moved_all_vs_zero"]==0 and int(r["l1_all_vs_zero"])==0
        assert r["correct_train_loss"]>0 and len(r["train_support"])==2
        assert len(r["geometry_hash"])==64
        if step==128:
            assert r["heldout_article1_loss"]>0 and r["ordinary_holdout_loss"]>0
        else:
            assert r["heldout_article1_loss"] is None and r["ordinary_holdout_loss"] is None
    assert zeros[0]["correct_train_loss"]==h["original_train_loss"]
    synthetic=[f"{mask}_{seed}_{mag}_{pol}" for mask in MASKS for seed in SEEDS for mag in MAGS for pol in (1,-1)]
    credits=("read_only_descent","read_only_reverse")
    by_arm=collections.defaultdict(dict)
    for r in rows:
        if r["stage"]!="optimizer_checkpoint" or r["arm"]=="zero_gradient":continue
        arm=r["arm"];step=r["step"]
        assert arm in synthetic+list(credits) and step in CHECKS
        assert step not in by_arm[arm]
        by_arm[arm][step]=r
        assert r["correct_train_loss"]>0 and len(r["geometry_hash"])==64
        assert len(r["train_support"])==2
        assert r["moved_all_vs_zero"]>=0
        assert int(r["l1_all_vs_zero"])>=r["moved_all_vs_zero"]
        if step==128:
            assert r["heldout_article1_loss"]>0 and r["ordinary_holdout_loss"]>0
        else:
            assert r["heldout_article1_loss"] is None and r["ordinary_holdout_loss"] is None
        if arm in synthetic:
            assert r["kind"]=="synthetic"
            assert r["mask"] in MASKS and r["seed"] in SEEDS
            assert r["polarity"] in (-1,1)
            assert r["selected_moved"]>=0
            assert int(r["selected_l1"])>=r["selected_moved"]
            assert int(r["selected_l2"])>=r["selected_moved"]
            assert r["selected_opposite_sign_count"]>=0
            ref=reference_l1[(r["mask"],r["seed"])]
            assert int(r["direct512_reference_l1"])==ref
            passed=(int(r["selected_signed_projection"])>0 and
                int(r["selected_l1"])*4>=ref)
            assert r["selected_reached_25pct_reference_and_signed"]==passed
        else:
            assert r["kind"]=="answer_contingent_read_credit"
            assert r["mask"] is None and r["selected_l1"] is None
    assert set(by_arm)==set(synthetic+list(credits))
    assert all(set(v)==set(CHECKS) for v in by_arm.values())
    delta={(r["arm"],r["step"]):r for r in rows if r["stage"]=="optimizer_delta"}
    assert set(delta)=={(arm,step) for arm in synthetic for step in CHECKS}
    loss_changed=support_changed=qualified=0
    by_group=collections.defaultdict(lambda:collections.Counter())
    for (arm,step),r in delta.items():
        measured=by_arm[arm][step]
        zero=zeros[step]
        assert r["step"]==step
        assert r["zero_train_loss"]==zero["correct_train_loss"]
        loss=r["loss_changed_vs_zero"]
        support=r["support_changed_vs_zero"]
        assert loss==(measured["correct_train_loss"]!=zero["correct_train_loss"])
        assert support==(measured["train_support"]!=zero["train_support"])
        assert int(r["selected_direct512_reference_l1"])==int(measured["direct512_reference_l1"])
        assert int(r["selected_signed_projection"])==int(measured["selected_signed_projection"])
        assert int(r["selected_l1"])==int(measured["selected_l1"])
        assert r["qualified_reachability_at_checkpoint"]==(
            (loss or support) and b(measured["selected_reached_25pct_reference_and_signed"]))
        loss_changed+=int(loss)
        support_changed+=int(support)
        qualified+=int(r["qualified_reachability_at_checkpoint"])
        mask=measured["mask"]
        by_group[mask]["checkpoints"]+=1
        by_group[mask]["loss_changed"]+=int(loss)
        by_group[mask]["support_changed"]+=int(support)
        by_group[mask]["reached_direct_quarter"]+=int(measured["selected_reached_25pct_reference_and_signed"])
        by_group[mask]["positive_projection"]+=int(int(measured["selected_signed_projection"])>0)
    credit_delta={(r["arm"],r["step"]):r for r in rows if r["stage"]=="read_credit_delta"}
    assert set(credit_delta)=={(arm,step) for arm in credits for step in CHECKS}
    for (arm,step),r in credit_delta.items():
        assert r["active_vs_zero"]==(
            by_arm[arm][step]["correct_train_loss"]!=zeros[step]["correct_train_loss"] or
            by_arm[arm][step]["train_support"]!=zeros[step]["train_support"])
    replay_by_arm=collections.defaultdict(list)
    for r in rows:
        if r["stage"]=="replay":replay_by_arm[r["arm"]].append(r)
    expected_replay={
       "joint_full_46_256_1","joint_full_46_256_-1",
       "read_only_descent","read_only_reverse","zero_gradient"
    }
    assert set(replay_by_arm)==expected_replay
    metrics={}
    for arm,rr in replay_by_arm.items():
        assert len(rr)==16
        assert len({(r["row"]["article"],r["row"]["reverse"],r["row"]["swap"],r["row"]["side"]) for r in rr})==16
        assert all(r["source_key_lag"] for r in rr)
        groups=collections.defaultdict(list)
        for r in rr:
            key=(r["row"]["article"],r["row"]["reverse"],r["row"]["swap"])
            groups[key].append(r)
        assert len(groups)==8 and all(len(xs)==2 for xs in groups.values())
        metrics[arm]={
            "gold_source_rank1":sum(r["full_first_head_gold_rank"]==1 for r in rr),
            "gold_source_top8":sum(r["gold_in_head0_top8"] for r in rr),
            "gold_positive_sparsemax":sum(r["gold_positive_head0_sparsemax"] for r in rr),
            "correct_greedy_next_token":sum(r["next_token_correct"] for r in rr),
            "reciprocal_article1_gold_rank1":sum(
                all(r["full_first_head_gold_rank"]==1 for r in xs)
                for (article,rev,swap),xs in groups.items() if article==1),
            "reciprocal_article1_greedy_answers":sum(
                all(r["next_token_correct"] for r in xs)
                for (article,rev,swap),xs in groups.items() if article==1),
            "source_margin_sum":sum(r["gold_minus_rival"] for r in rr)
        }
    gate=[r for r in rows if r["stage"]=="reachability_gate"][0]
    assert gate["synthetic_arms"]==16
    assert gate["checkpoints_per_arm"]==5
    assert gate["native_loss_changed_checkpoints"]==loss_changed
    assert gate["positive_support_changed_checkpoints"]==support_changed
    assert gate["qualified_active_checkpoint_count"]==qualified
    assert gate["pass"]==(qualified>0)
    original_learning=[r for r in rows if r["stage"]=="learning_gate"][0]
    assert original_learning=={"stage":"learning_gate","evaluated_by_readonly_auditor":True,
        "promoted_checkpoint":False,"sealed_S21_used":False}
    zero=zeros[128];descent=by_arm["read_only_descent"][128]
    reverse=by_arm["read_only_reverse"][128]
    train_descent=(descent["correct_train_loss"]<zero["correct_train_loss"] and
                   descent["correct_train_loss"]<reverse["correct_train_loss"])
    heldout=(descent["heldout_article1_loss"]<=zero["heldout_article1_loss"] and
             descent["ordinary_holdout_loss"]<=zero["ordinary_holdout_loss"])
    reciprocal=(
        metrics["read_only_descent"]["reciprocal_article1_gold_rank1"]>
        metrics["zero_gradient"]["reciprocal_article1_gold_rank1"] or
        metrics["read_only_descent"]["reciprocal_article1_greedy_answers"]>
        metrics["zero_gradient"]["reciprocal_article1_greedy_answers"])
    learning_pass=train_descent and heldout and reciprocal
    out={
        "schema":"ncq001s47/independent-audit/1",
        "receipt_sha256":sha(a.receipt),"receipt_rows":len(rows),
        "stages":dict(stages),"input_hashes_verified":True,
        "original_s21_test_unopened":True,
        "no_source_address_training":True,
        "original_native_WQWK_gradient_nonzero":grads["original_nz"],
        "read_only_credit_gradient_nonzero":grads["read_only_surrogate_nz"],
        "cumulative_optimizer_reachability_gate":gate,
        "cumulative_by_mask":{k:dict(v) for k,v in by_group.items()},
        "cumulative_step128":{arm:{
            "train_loss":by_arm[arm][128]["correct_train_loss"],
            "article1_loss":by_arm[arm][128]["heldout_article1_loss"],
            "ordinary_loss":by_arm[arm][128]["ordinary_holdout_loss"],
            "l1_vs_zero":by_arm[arm][128]["l1_all_vs_zero"],
            "selected_l1":by_arm[arm][128]["selected_l1"],
            "selected_directional_projection":by_arm[arm][128]["selected_signed_projection"],
            "reached_direct_quarter":by_arm[arm][128]["selected_reached_25pct_reference_and_signed"],
        } for arm in synthetic+list(credits)},
        "zero_step128":{
            "train_loss":zero["correct_train_loss"],
            "article1_loss":zero["heldout_article1_loss"],
            "ordinary_loss":zero["ordinary_holdout_loss"],
        },
        "read_credit_training_gate":train_descent,
        "read_credit_heldout_nondegradation_gate":heldout,
        "read_credit_reciprocal_gate":reciprocal,
        "read_credit_learning_qualified":learning_pass,
        "source_replays":metrics,
        "new_checkpoint_promoted":False,
        "independently_derived_full_native_backward":False
    }
    Path(a.summary).write_text(json.dumps(out,indent=2,sort_keys=True)+"\n")
    print(json.dumps({k:v for k,v in out.items() if k not in ("cumulative_step128","source_replays")},indent=2,sort_keys=True))
if __name__=="__main__":main()
