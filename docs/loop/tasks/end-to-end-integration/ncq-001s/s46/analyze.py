#!/usr/bin/env python3
"""Independent S46 read-only grid and native-loss receipt audit; never runs original model."""
import argparse,collections,hashlib,json
from pathlib import Path
MODEL="672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
TOK="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
MASKS=("wq_full","wk_full","joint_full","joint_b_out")
SEEDS=(46,47,48);AMPS=(64,512,4096);GRADS=(4,64,256)
TEXTS=("The river flowed beneath the ancient bridge",
       "Soft rain settled across the distant valley",
       "Quiet footsteps echoed along the empty corridor",
       "Bright stars appeared above the mountain ridge")
def sha(p):return hashlib.sha256(Path(p).read_bytes()).hexdigest()
def main():
    p=argparse.ArgumentParser()
    for name in ("receipt","checkpoint","tokenizer","summary"):p.add_argument(name)
    a=p.parse_args()
    z=[json.loads(x) for x in Path(a.receipt).read_text().splitlines() if x.strip()]
    assert z and z[0]["stage"]=="input_seal"
    h=z[0]
    assert h["schema"]=="ncq001s46/coordinated-geometric-support/1"
    assert sha(a.checkpoint)==h["model_sha256"]==MODEL
    assert sha(a.tokenizer)==h["tokenizer_sha256"]==TOK
    assert h["no_source_oracle_training"] and h["original_sparse_serving_unchanged"]
    assert not h["original_s21_test_opened"]
    assert tuple(h["masks"])==MASKS and tuple(h["seeds"])==SEEDS
    assert tuple(h["amplitudes"])==AMPS and tuple(h["raw_optimizer_gradients"])==GRADS
    assert h["direction_both_signs"] and h["shared_parameters"]==22528
    assert (h["optimizer_lr_q8"],h["optimizer_wd_shift"],
            h["optimizer_eps"],h["optimizer_seed"])==(512,20,16,46)
    assert tuple(h["ordinary_text_controls"])==TEXTS
    assert all(h[k]>0 for k in ("original_train_loss","original_article1_loss","original_ordinary_loss"))
    counts=collections.Counter(r["stage"] for r in z)
    assert counts=={"input_seal":1,"gradient_baseline":1,"direct_pair":36,
                     "replay":128,"zero_optimizer":1,"optimizer_trial":72,
                     "mechanism_gate":1,"learning_gate":1},counts
    gradient_baseline=[r for r in z if r["stage"]=="gradient_baseline"][0]
    assert gradient_baseline["original_nonzero"]>=0 and gradient_baseline["surrogate_nonzero"]>=0
    assert len(gradient_baseline["original_sha256"])==len(gradient_baseline["surrogate_sha256"])==64
    direct={(r["mask"],r["seed"],r["amplitude"]):r
            for r in z if r["stage"]=="direct_pair"}
    assert set(direct)=={(mask,seed,amp) for mask in MASKS for seed in SEEDS for amp in AMPS}
    causal=collections.defaultdict(collections.Counter)
    joint=joint_small=matches=0
    for (mask,seed,amp),r in direct.items():
        delta=r["train_loss_plus"]-r["train_loss_minus"]
        assert int(r["original_loss_difference"])==delta
        assert r["train_loss_plus"]>0 and r["train_loss_minus"]>0
        assert len(r["train_support_plus"])==len(r["train_support_minus"])==2
        for support in r["train_support_plus"]+r["train_support_minus"]:
            assert set(support)=={"picked","positive","rank1","correct_next","gold_positive"}
            assert support["gold_positive"]==support["positive"]
            assert not support["positive"] or support["picked"]
        for side in ("plus","minus"):
            count=r[f"{side}_changed"]
            l1=int(r[f"{side}_l1"]);l2=int(r[f"{side}_l2"])
            assert 0<=count<=h["shared_parameters"]
            assert l1>=count and l2>=count and 0<=r[f"{side}_clipped"]<=count
        assert r["article1_plus_loss"] is not None if amp==4096 else r["article1_plus_loss"] is None
        assert r["article1_minus_loss"] is not None if amp==4096 else r["article1_minus_loss"] is None
        assert r["ordinary_plus_loss"] is not None if (amp==4096 and seed==46) else r["ordinary_plus_loss"] is None
        assert r["ordinary_minus_loss"] is not None if (amp==4096 and seed==46) else r["ordinary_minus_loss"] is None
        prediction=int(r["read_only_gradient_dot"])
        assert len(r["original_gradient_dot"])>0
        matches+=int(delta!=0 and prediction!=0 and (delta>0)==(prediction>0))
        if mask=="joint_full":
            joint+=int(delta!=0)
            joint_small+=int(amp<=512 and delta!=0)
        item=causal[mask];item["pairs"]+=1
        item["loss_nonflat"]+=int(delta!=0)
        item["small_nonflat"]+=int(amp<=512 and delta!=0)
        item["support_changes_between_signs"]+=int(r["train_support_plus"]!=r["train_support_minus"])
        item["clamped_plus"]+=r["plus_clipped"]
        item["clamped_minus"]+=r["minus_clipped"]
    optimizer_zero=[r for r in z if r["stage"]=="zero_optimizer"][0]
    assert optimizer_zero["original_train_loss"]>0 and optimizer_zero["article1_loss"]>0
    assert len(optimizer_zero["zero_support"])==2
    assert len(optimizer_zero["geometry_hash"])==64
    arms={(r["mask"],r["seed"],r["raw_gradient_magnitude"],r["direction"]):r
          for r in z if r["stage"]=="optimizer_trial"}
    assert set(arms)=={(mask,seed,grad,d) for mask in MASKS for seed in SEEDS
                      for grad in GRADS for d in (-1,1)}
    optimizer=collections.defaultdict(collections.Counter)
    moved=changedloss=changedscore=0
    for (mask,seed,grad,direction),r in arms.items():
        assert r["zero_train_loss"]==optimizer_zero["original_train_loss"]
        assert r["train_loss"]>0
        assert r["loss_changed_vs_zero"]==(r["train_loss"]!=optimizer_zero["original_train_loss"])
        assert r["support_changed_vs_zero"]==(r["support"]!=optimizer_zero["zero_support"])
        assert len(r["support"])==2 and len(r["geometry_hash"])==64
        assert r["article1_loss"] is not None if grad==256 else r["article1_loss"] is None
        count=r["weight_moved_vs_zero"]
        l1=int(r["weight_l1_vs_zero"]);l2=int(r["weight_l2_vs_zero"])
        assert 0<=count<=h["shared_parameters"] and l1>=count and l2>=count
        assert (count==0)==(l1==0)
        item=optimizer[mask];item["trials"]+=1
        item["weight_moved"]+=int(count>0)
        item["train_loss_changed"]+=int(r["loss_changed_vs_zero"])
        item["source_support_changed"]+=int(r["support_changed_vs_zero"])
        if grad==4:item["small_gradient_weight_moved"]+=int(count>0)
        if grad==64:item["medium_gradient_weight_moved"]+=int(count>0)
        if grad==256:item["large_gradient_weight_moved"]+=int(count>0)
        moved+=int(count>0);changedloss+=int(r["loss_changed_vs_zero"])
        changedscore+=int(r["support_changed_vs_zero"])
    gate=[r for r in z if r["stage"]=="mechanism_gate"][0]
    finite=(joint>=3 and joint_small>=1)
    reachable=(changedloss>0 or changedscore>0)
    assert gate["finite_nonflat_joint"]==joint
    assert gate["finite_nonflat_joint_below_or_equal512"]==joint_small
    assert gate["surrogate_gradient_direction_matches"]==matches
    assert gate["optimizer_true_weight_moved"]==moved
    assert gate["optimizer_loss_changes"]==changedloss
    assert gate["optimizer_support_changes"]==changedscore
    assert gate["finite_mechanism_pass"]==finite
    assert gate["native_optimizer_mechanism_pass"]==reachable
    assert gate["pass"]==(finite and reachable)
    learn=[r for r in z if r["stage"]=="learning_gate"][0]
    assert not learn["performed"] and not learn["pass"]
    replay=collections.defaultdict(list)
    for r in z:
        if r["stage"]=="replay":replay[r["arm"]].append(r)
    assert set(replay)=={f"{mask}_seed46_{polarity}4096" for mask in MASKS
                         for polarity in ("plus","minus")}
    assert all(len(rr)==16 for rr in replay.values())
    replays={}
    for arm,rr in replay.items():
        assert len({(r["row"]["article"],r["row"]["reverse"],
                     r["row"]["swap"],r["row"]["side"]) for r in rr})==16
        assert all(r["source_key_lag"] for r in rr)
        replays[arm]={
            "full_rank1":sum(r["full_first_head_gold_rank"]==1 for r in rr),
            "positive_sparsemax":sum(r["gold_positive_head0_sparsemax"] for r in rr),
            "top8":sum(r["gold_in_head0_top8"] for r in rr),
            "greedy_next_correct":sum(r["next_token_correct"] for r in rr),
            "source_margin_sum":sum(r["gold_minus_rival"] for r in rr)}
    out={
        "schema":"ncq001s46/independent-audit/1",
        "receipt_sha256":sha(a.receipt),"receipt_rows":len(z),
        "stages":dict(counts),"frozen_checkpoint_and_tokenizer_verified":True,
        "original_s21_test_unopened":True,"no_source_oracle_training":True,
        "original_native_backward_nz":gradient_baseline["original_nonzero"],
        "surrogate_nz":gradient_baseline["surrogate_nonzero"],
        "direct_by_mask":{k:dict(v) for k,v in causal.items()},
        "optimizer_by_mask":{k:dict(v) for k,v in optimizer.items()},
        "optimizer_true_weight_movement_arms":moved,
        "mechanism_gate":gate,"learning_gate":learn,
        "replay_checks":replays,
        "no_training_method_qualified":True,
        "independently_rederived_full_native_gradient":False,
    }
    Path(a.summary).write_text(json.dumps(out,indent=2,sort_keys=True)+"\n")
    print(json.dumps(out,indent=2,sort_keys=True))
if __name__=="__main__":main()
