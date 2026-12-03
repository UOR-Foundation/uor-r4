#!/usr/bin/env python3
"""Independent read-only S44 receipt audit; no native reruns or parameter training."""
import argparse,collections,hashlib,json,statistics
from pathlib import Path
M="672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
T="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
SEEDS=tuple(range(44,52));AMPS=(512,4096);GROUPS=("wq","wk","joint")
MODES=("read_only","copy_only","combined")
ORDINARY=(
    "The river flowed beneath the ancient bridge",
    "Soft rain settled across the distant valley",
    "Quiet footsteps echoed along the empty corridor",
    "Bright stars appeared above the mountain ridge",
)
MASK=(1<<64)-1
def sha(p):return hashlib.sha256(Path(p).read_bytes()).hexdigest()
def sg(x):return (x>0)-(x<0)
def u(seed,index):
    x=(seed^((index+1)*0x9E3779B97F4A7C15&MASK))&MASK
    x=(x+0x9E3779B97F4A7C15)&MASK
    x=((x^(x>>30))*0xBF58476D1CE4E5B9)&MASK
    x=((x^(x>>27))*0x94D049BB133111EB)&MASK
    x=x^(x>>31)
    return -1 if x&1==0 else 1
def estimator(signs,count):
    return [256*sum(s*u(sd,i) for sd,s in zip(SEEDS,signs)) for i in range(count)]
def esthash(vals):
    raw=b"".join(v.to_bytes(8,"little",signed=True) for v in vals)
    return hashlib.sha256(raw).hexdigest()
def metrics(rows):
    assert len(rows)==16
    assert {r["row_id"] for r in rows}==set(range(16))
    assert all(r["source_key_lag"] for r in rows)
    groups=collections.defaultdict(list)
    for r in rows:
        c=r["row"]
        groups[(c["article"],c["reverse"],c["swap"])].append(r)
    assert len(groups)==8 and all(len(x)==2 for x in groups.values())
    return {
        "correct_greedy_next_token":sum(r["next_token_correct"] for r in rows),
        "source_rank1":sum(r["full_first_head_gold_rank"]==1 for r in rows),
        "source_top8":sum(r["gold_in_head0_top8"] for r in rows),
        "source_positive_sparsemax":sum(r["gold_positive_head0_sparsemax"] for r in rows),
        "reciprocal_rank1_all":sum(all(r["full_first_head_gold_rank"]==1 for r in xs) for xs in groups.values()),
        "reciprocal_answer_all":sum(all(r["next_token_correct"] for r in xs) for xs in groups.values()),
        "reciprocal_rank1_article1":sum(all(r["full_first_head_gold_rank"]==1 for r in xs) for (article,_,_),xs in groups.items() if article==1),
        "reciprocal_answer_article1":sum(all(r["next_token_correct"] for r in xs) for (article,_,_),xs in groups.items() if article==1),
        "article1_correct_rank1":sum(r["full_first_head_gold_rank"]==1 for r in rows if r["row"]["article"]==1),
        "article1_next_token_correct":sum(r["next_token_correct"] for r in rows if r["row"]["article"]==1),
        "source_margin":sum(r["gold_minus_rival"] for r in rows)
    }
def main():
    ap=argparse.ArgumentParser()
    for name in ("receipt","checkpoint","tokenizer","summary"):ap.add_argument(name)
    arg=ap.parse_args()
    raw=Path(arg.receipt).read_text().splitlines()
    rs=[json.loads(x) for x in raw if x.strip()]
    assert rs and rs[0]["stage"]=="input_seal"
    h=rs[0]
    assert h["schema"]=="ncq001s44/shared-geometry-spsa/1"
    assert sha(arg.checkpoint)==h["checkpoint_sha256"]==M
    assert sha(arg.tokenizer)==h["tokenizer_sha256"]==T
    assert not h["s21_test_opened"] and not h["semantic_source_address_training"]
    assert not h["source_oracle_used"] and not h["original_checkpoint_saved"]
    assert h["native_sparse_forward_unchanged"]
    assert tuple(h["direction_seeds"])==SEEDS
    assert tuple(h["integer_parameter_amplitudes"])==AMPS
    assert tuple(h["direction_groups"])==GROUPS
    assert h["labels"]==["correct","exchanged"]
    assert (h["training_examples"],h["exposed_eval_examples"])==(2,16)
    assert tuple(h["ordinary_heldout_examples"])==ORDINARY
    assert (h["estimator_gain"],h["estimator_source_group"],h["estimator_source_amplitude"])==(256,"joint",4096)
    assert (h["direct_parameter_step"],h["optimizer_steps"],h["optimizer_lr_q8"],
        h["optimizer_wd_shift"],h["optimizer_eps"],h["optimizer_seed"])==(512,8,2048,20,16,44)
    assert h["wq_parameter_count"]==h["wk_parameter_count"]>0
    dimensions=h["wq_parameter_count"]+h["wk_parameter_count"]
    counts=collections.Counter(r["stage"] for r in rs)
    assert counts["input_seal"]==1 and counts["native_gradient"]==6
    assert counts["direction_pair"]==96 and counts["probe_gate"]==1 and counts["training_gate"]==1
    grads={(r["label"],r["mode"]):r for r in rs if r["stage"]=="native_gradient"}
    assert set(grads)=={(lab,mode) for lab in ("correct","exchanged") for mode in MODES}
    for (lab,mode),r in grads.items():
        assert len(r["gradient_sha256"])==64
        assert r["wq_wk_nonzero"]>0
        assert r["original_train_loss"]==h["frozen_train_loss" if lab=="correct" else "frozen_exchanged_loss"]
    directions={(r["direction_seed"],r["amplitude"],r["group"],r["label"]):r for r in rs if r["stage"]=="direction_pair"}
    assert set(directions)=={(seed,amp,mask,label) for seed in SEEDS for amp in AMPS for mask in GROUPS for label in ("correct","exchanged")}
    sums=collections.defaultdict(lambda:collections.Counter())
    for (seed,amp,mask,label),r in directions.items():
        assert r["direction_seed"]==seed
        assert r["original_loss"]==h["frozen_train_loss" if label=="correct" else "frozen_exchanged_loss"]
        delta=int(r["loss_plus"])-int(r["loss_minus"])
        assert int(r["loss_difference"])==delta
        assert r["loss_plus"]>0 and r["loss_minus"]>0
        assert 0<=r["clamped_plus_coordinates"]<=dimensions
        assert 0<=r["clamped_minus_coordinates"]<=dimensions
        assert set(r["s36_gradient_dots"])==set(MODES)
        if mask=="joint" and amp==4096:
            assert r["article1_plus_loss"] is not None and r["article1_minus_loss"] is not None
        else:
            assert r["article1_plus_loss"] is None and r["article1_minus_loss"] is None
        for mode in MODES:
            dp=int(r["s36_gradient_dots"][mode])
            v=sums[(label,mask,amp,mode)]
            v["cases"]+=1
            v["actual_loss_nonflat"]+=int(delta!=0)
            v["predicted_nonzero"]+=int(dp!=0)
            v["eligible"]+=int(delta!=0 and dp!=0)
            v["sign_agreement"]+=int(delta!=0 and dp!=0 and sg(dp)==sg(delta))
            v["sign_reverse"]+=int(delta!=0 and dp!=0 and sg(dp)!=sg(delta))
    sign_arrays={}
    for label in ("correct","exchanged"):
        values=tuple(sg(int(directions[(sd,4096,"joint",label)]["loss_difference"])) for sd in SEEDS)
        sign_arrays[label]=values
    num_nonflat=sum(s!=0 for s in sign_arrays["correct"])
    gate=[r for r in rs if r["stage"]=="probe_gate"][0]
    assert gate["high_joint_correct_nonflat"]==num_nonflat
    assert gate["required_nonflat"]==4
    assert gate["pass"]==(num_nonflat>=4)
    assert tuple(gate["correct_direction_signs"])==sign_arrays["correct"]
    assert tuple(gate["exchanged_direction_signs"])==sign_arrays["exchanged"]
    training=[r for r in rs if r["stage"]=="training_gate"][0]
    assert training["performed"]==gate["pass"]
    assert training["passed"]==gate["pass"]
    if not gate["pass"]:
        assert counts["estimator"]==counts["direct_trial"]==counts["training_step"]==counts["training_check"]==0
        assert counts["replay"]==32
        extra={"status":"preregistered probe gate failed; optimizer study skipped"}
    else:
        assert counts["estimator"]==2 and counts["direct_trial"]==4
        assert counts["training_step"]==40 and counts["training_check"]==20
        assert counts["replay"]==32+4*16+16+5*16
        estimator_rows={r["label"]:r for r in rs if r["stage"]=="estimator"}
        assert set(estimator_rows)=={"correct","exchanged"}
        for lab in ("correct","exchanged"):
            values=estimator(sign_arrays[lab],dimensions)
            r=estimator_rows[lab]
            assert r["estimator_sha256"]==esthash(values),(lab,r["estimator_sha256"],esthash(values))
            assert r["nonzero_coordinates"]==sum(v!=0 for v in values)
            assert r["signed_l1"]==sum(abs(v) for v in values)
            assert all(-2048<=v<=2048 for v in values)
        direct={r["arm"]:r for r in rs if r["stage"]=="direct_trial"}
        assert set(direct)=={f"direct_{lab}_{di}" for lab in ("correct","exchanged") for di in ("descent","reverse")}
        for k,r in direct.items():
            assert r["train_loss"]>0 and r["article1_loss"]>0 and r["ordinary_heldout_loss"]>0
            assert len(r["geometry_sha256"])==64
            assert 0<=r["clipped_parameters"]<=dimensions
        arms=("correct_estimator_descent","correct_estimator_reverse",
            "exchanged_estimator_descent","exchanged_estimator_reverse","zero_gradient")
        steps={(r["arm"],r["step"]):r for r in rs if r["stage"]=="training_step"}
        assert set(steps)=={(arm,step) for arm in arms for step in range(1,9)}
        checks={(r["arm"],r["step"]):r for r in rs if r["stage"]=="training_check"}
        assert set(checks)=={(arm,step) for arm in arms for step in (0,1,4,8)}
        for arm in arms:
            for step in range(0,9):
                if step==0:
                    assert checks[(arm,0)]["correct_train_loss"]==h["frozen_train_loss"]
                    assert checks[(arm,0)]["article1_loss"]==h["frozen_article1_loss"]
                    assert checks[(arm,0)]["ordinary_loss"]==h["frozen_ordinary_loss"]
                else:
                    r=steps[(arm,step)]
                    assert r["other_gradients_zero"] and len(r["geometry_sha256"])==64
                    assert r["train_correct_loss"]>0
                    assert r["gradient_nonzero"]==(0 if arm=="zero_gradient" else estimator_rows["exchanged" if arm.startswith("exchanged") else "correct"]["nonzero_coordinates"])
                    if step in (1,4,8):
                        c=checks[(arm,step)]
                        assert c["geometry_sha256"]==r["geometry_sha256"]
                        assert c["correct_train_loss"]==r["train_correct_loss"]
                        if step==8:assert c["article1_loss"] is not None and c["ordinary_loss"] is not None
                        else:assert c["article1_loss"] is None and c["ordinary_loss"] is None
        replays=collections.defaultdict(list)
        for r in rs:
            if r["stage"]=="replay":
                replays[(r["arm"],r["step"])].append(r)
        expected={("joint_seed44_plus_4096",0),("joint_seed44_minus_4096",0),("frozen",0)}
        expected|={(k,0) for k in direct}
        expected|={(arm,8) for arm in arms}
        assert set(replays)==expected
        measured={f"{arm}@{st}":metrics(vals) for (arm,st),vals in replays.items()}
        zero=checks[("zero_gradient",8)]
        correct=checks[("correct_estimator_descent",8)]
        reverse=checks[("correct_estimator_reverse",8)]
        direct_minus=direct["direct_correct_descent"]
        direct_plus=direct["direct_correct_reverse"]
        direct_ok=(direct_minus["train_loss"]<direct_plus["train_loss"]
                   and direct_minus["train_loss"]<h["frozen_train_loss"])
        trained_ok=(correct["correct_train_loss"]<zero["correct_train_loss"]
                    and correct["correct_train_loss"]<reverse["correct_train_loss"])
        heldout_ok=(correct["article1_loss"]<=zero["article1_loss"]
                    and correct["ordinary_loss"]<=zero["ordinary_loss"])
        source_ok=(measured["correct_estimator_descent@8"]["reciprocal_rank1_article1"]>
                  measured["zero_gradient@8"]["reciprocal_rank1_article1"]
                  or measured["correct_estimator_descent@8"]["reciprocal_answer_article1"]>
                  measured["zero_gradient@8"]["reciprocal_answer_article1"])
        extra={
            "direct_finite_parameter_descent_gate":direct_ok,
            "native_training_loss_descent_gate":trained_ok,
            "heldout_nondegradation_gate":heldout_ok,
            "independent_reciprocal_source_or_answer_gate":source_ok,
            "full_qualification_pass":direct_ok and trained_ok and heldout_ok and source_ok,
            "direct_trials":direct,"train_step8":{arm:checks[(arm,8)] for arm in arms},
            "replay_summary":measured,
            "actual_train_vs_controls":{
                "correct_step8":correct["correct_train_loss"],
                "reverse_step8":reverse["correct_train_loss"],
                "zero_step8":zero["correct_train_loss"]
            }
        }
    out={
      "schema":"ncq001s44/independent-audit/1",
      "receipt_sha256":sha(arg.receipt),"receipt_rows":len(rs),
      "stages":dict(counts),"original_input_hashes_verified":True,
      "source_address_supervision":False,
      "original_s21_test_opened":False,
      "direction_count":len(directions),"correct_joint_high_nonzero_directions":num_nonflat,
      "probe_gate":gate,"training_gate":training,
      "estimator_signs":{lab:list(s) for lab,s in sign_arrays.items()},
      "s36_direction_alignment":{str(k):dict(v) for k,v in sums.items()},
      "independently_verified_splitmix64_seeded_estimator_sha256":bool(gate["pass"]),
      "independently_rederived_native_full_backward":False,
      "proves_generalized_emergent_language":False,
      **extra
    }
    Path(arg.summary).write_text(json.dumps(out,indent=2,sort_keys=True)+"\n")
    print(json.dumps({k:v for k,v in out.items() if k not in ("s36_direction_alignment","replay_summary","direct_trials")},indent=2,sort_keys=True))
if __name__=="__main__":main()
