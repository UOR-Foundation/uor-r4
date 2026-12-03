#!/usr/bin/env python3
"""Independent S39 receipt validator: frozen inputs, integer moments and registered gates.
Does not execute/reimplement model backward, claim generalization or modify evidence.
"""
import argparse
from collections import Counter
import hashlib,json
from pathlib import Path
MAGS=[0,1,4,7,8,16,64,256]
MODEL="672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
TOKENIZER="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
def sha(path):return hashlib.sha256(Path(path).read_bytes()).hexdigest()
def trunc8(n):return (abs(n)//8)*(1 if n>=0 else -1)
def main():
    p=argparse.ArgumentParser()
    p.add_argument("receipt");p.add_argument("model");p.add_argument("tokenizer");p.add_argument("summary")
    a=p.parse_args()
    rows=[json.loads(t) for t in Path(a.receipt).read_text().splitlines() if t.strip()]
    assert rows and rows[0]["stage"]=="inputs"
    h=rows[0]
    assert h["schema"]=="ncq001s39/fractional-optimizer/1"
    assert sha(a.model)==h["model_sha256"]==MODEL
    assert sha(a.tokenizer)==h["tokenizer_sha256"]==TOKENIZER
    assert not h["sealed_s21_test_opened"] and not h["semantic_source_oracle"]
    assert h["production_forward_unchanged"]
    assert h["registered_magnitudes"]==MAGS and h["signs"]==[-1,1]
    assert (h["steps"],h["lr_q8"],h["wd_shift"],h["eps"],h["seed"])==(8,512,20,16,39)
    assert (h["fractional_first_moment_scale"],h["fractional_second_moment_scale"])==(8,64)
    assert (h["fitting_examples"],h["fitting_steps"])==(16,8)
    ctr=Counter(r["stage"] for r in rows)
    assert ctr["inputs"]==1 and ctr["micro_zero"]==8 and ctr["micro"]==256
    assert ctr["micro_gate"]==ctr["fit_gate"]==ctr["ntp_gate"]==1
    assert ctr["fit"]==24
    zero={r["step"]:r["after"] for r in rows if r["stage"]=="micro_zero"}
    assert len(zero)==8
    micro={}
    for r in rows:
        if r["stage"]=="micro":
            k=(r["arm"],r["magnitude"],r["sign"],r["step"])
            assert k not in micro
            micro[k]=r
    assert set(micro)=={(arm,mag,sgn,step)
        for arm in ("legacy","fractional") for mag in MAGS for sgn in (-1,1) for step in range(1,9)}
    for arm in ("legacy","fractional"):
        for mag in MAGS:
            for sgn in (-1,1):
                m=v=0
                for step in range(1,9):
                    r=micro[(arm,mag,sgn,step)]
                    if step>1:assert r["before"]==micro[(arm,mag,sgn,step-1)]["after"]
                    g=mag*sgn
                    if arm=="fractional":
                        m=trunc8(7*m+8*g)
                        v=(63*v+64*g*g)//64
                    else:
                        m=trunc8(7*m+g)
                        v=(63*v+g*g)//64
                    assert r["first_moment"]==m,(arm,mag,sgn,step,m,r["first_moment"])
                    assert r["second_moment"]==v
                    assert r["zero_after"]==zero[step]
                    assert r["net_vs_zero"]==r["after"]-zero[step]
                    if mag==0:assert r["net_vs_zero"]==0
    exact_moment=any(micro[("fractional",1,s,t)]["first_moment"]!=0 for s in (-1,1) for t in range(1,9))
    displaced=any(micro[("fractional",mag,s,t)]["net_vs_zero"]!=0 for mag in (1,4) for s in (-1,1) for t in range(1,9))
    direction=all(micro[("fractional",mag,s,t)]["net_vs_zero"]*s<=0
                  for mag in (64,256) for s in (-1,1) for t in range(1,9))
    mg=[r for r in rows if r["stage"]=="micro_gate"][0]
    assert (mg["fractional_moment_detects_one"],mg["subthreshold_actual_weight_displacement"],
            mg["large_gradient_descent_direction"],mg["pass"])==(exact_moment,displaced,direction,exact_moment and displaced and direction)
    fit={}
    for r in rows:
        if r["stage"]=="fit":
            key=r["arm"],r["step"]
            assert key not in fit
            fit[key]=r
    assert set(fit)=={(arm,step) for arm in ("legacy","fractional","zero") for step in range(1,9)}
    for arm in ("legacy","fractional","zero"):
        for step in range(1,9):
            r=fit[(arm,step)]
            assert r["examples"]==16
            assert int(r["initial_loss_sq"])>0
            assert int(r["before_loss_sq"])>0
            assert int(r["after_loss_sq"])>=0
            if step>1:assert r["before_loss_sq"]==fit[(arm,step-1)]["after_loss_sq"]
            else:assert r["before_loss_sq"]==r["initial_loss_sq"]
            if arm=="zero":assert r["wq_gradient_nonzero"]==0
            else:assert r["wq_gradient_nonzero"]>0
            assert len(r["geometry_hash"])==64
    end={arm:int(fit[(arm,8)]["after_loss_sq"]) for arm in ("legacy","fractional","zero")}
    fg=[r for r in rows if r["stage"]=="fit_gate"][0]
    fzero=end["fractional"]<end["zero"]
    fleg=end["fractional"]<=end["legacy"]
    assert (fg["fractional_vs_zero"],fg["fractional_at_least_matches_legacy"],fg["pass"])==(fzero,fleg,fzero and fleg)
    assert (int(fg["legacy_final_sq_loss"]),int(fg["fractional_final_sq_loss"]),int(fg["zero_final_sq_loss"]))==(end["legacy"],end["fractional"],end["zero"])
    gate=[r for r in rows if r["stage"]=="ntp_gate"][0]
    assert (gate["micro_gate"],gate["fit_gate"],gate["perform_exposed_ntp"])==(mg["pass"],fg["pass"],mg["pass"] and fg["pass"])
    outcomes={}
    if gate["perform_exposed_ntp"]:
        assert ctr["ntp"]==24 and ctr["ntp_replay"]==384
        for arm in ("legacy","fractional","zero"):
            for epoch in range(1,9):
                train=[r for r in rows if r["stage"]=="ntp" and r["arm"]==arm and r["step"]==epoch]
                assert len(train)==1
                assert train[0]["supervised_tokens"]==(0 if arm=="zero" else 2)
                assert len(train[0]["geometry_hash"])==64
                reps=[r for r in rows if r["stage"]=="ntp_replay" and r["arm"]==arm and r["step"]==epoch]
                assert len(reps)==16
                keys={(x["row"]["article"],x["row"]["reverse"],x["row"]["swap"],x["row"]["side"]) for x in reps}
                assert len(keys)==16
            reps=[r for r in rows if r["stage"]=="ntp_replay" and r["arm"]==arm and r["step"]==8]
            outcomes[arm]={"rank1":sum(r["full_first_head_gold_rank"]==1 for r in reps),
              "correct_next_token":sum(r["next_token_correct"] for r in reps),
              "positive_sparsemax":sum(r["gold_positive_head0_sparsemax"] for r in reps)}
    else:
        assert ctr["ntp"]==ctr["ntp_replay"]==0
    assert len(rows)==sum(ctr.values())
    out={
      "schema":"ncq001s39/independent-audit/1",
      "receipt_sha256":sha(a.receipt),"receipt_rows":len(rows),
      "stage_counts":dict(ctr),
      "frozen_inputs_verified":True,"semantic_source_oracle_used":False,
      "all_optimizer_moments_independently_verified":True,
      "micro_gate":mg,"fit_gate":fg,"ntp_gate":gate,
      "fit_step8_loss_squared":end,"ntp_step8_outcomes":outcomes,
      "native_gradient_math_independently_rederived":False,
      "qualifies_semantic_generalization":False
    }
    Path(a.summary).write_text(json.dumps(out,indent=2,sort_keys=True)+"\n")
    print(json.dumps(out,indent=2,sort_keys=True))
if __name__=="__main__":main()
