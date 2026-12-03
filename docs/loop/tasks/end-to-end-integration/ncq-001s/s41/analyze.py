#!/usr/bin/env python3
"""Independent S41 read-only receipt/grid/sign/gate audit, never reruns native model."""
import argparse, hashlib, json, statistics
from collections import Counter, defaultdict
from pathlib import Path

SEEDS=(40,41,42,43)
GROUPS=("b_in","diag_q12","b_out")
LRS=(128,512,2048)
CKPT="672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
TOK="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"

def sha(path):return hashlib.sha256(Path(path).read_bytes()).hexdigest()
def trunc2(n):return (abs(n)//2)*(1 if n>=0 else -1)

def main():
    p=argparse.ArgumentParser()
    for name in ("receipt","checkpoint","tokenizer","summary"):p.add_argument(name)
    a=p.parse_args()
    rs=[json.loads(x) for x in Path(a.receipt).read_text().splitlines() if x.strip()]
    assert rs and rs[0]["stage"]=="inputs"
    h=rs[0]
    assert h["schema"]=="ncq001s41/geometry-update-calibration/1"
    assert h["checkpoint_sha256"]==sha(a.checkpoint)==CKPT
    assert h["tokenizer_sha256"]==sha(a.tokenizer)==TOK
    assert not h["original_s21_test_opened"] and not h["semantic_training_or_source_oracle"]
    assert h["original_sparse_forward_unchanged"]
    assert tuple(h["teacher_seeds"])==SEEDS
    assert tuple(h["groups"])==GROUPS
    assert tuple(h["learning_rates_q8"])==LRS
    assert (h["finite_difference_coordinates_per_group"],h["finite_difference_step"],
        h["optimizer_steps_per_trial"],h["optimizer_seed"])==(4,64,1,41)
    assert (h["wd_shift"],h["eps"],h["synthetic_features"])==(20,16,16)
    assert h["sparse_skip"] and h["learn_pkm_keys"]
    counts=Counter(r["stage"] for r in rs)
    assert counts["inputs"]==1 and counts["finite_difference"]==48
    assert counts["optimizer_trial"]==108 and counts["paired_comparison"]==36
    assert counts["mechanism_gate"]==1 and counts["ntp_gate"]==1
    fds={}
    for r in rs:
        if r["stage"]!="finite_difference":continue
        key=(r["seed"],r["group"],r["probe"])
        assert key not in fds
        fds[key]=r
    assert set(fds)=={(seed,group,p) for seed in SEEDS for group in GROUPS for p in range(4)}
    sign_groups={}
    for group in GROUPS:
        z=[r for r in fds.values() if r["group"]==group]
        eligible=[r for r in z if not r["skipped_clamp_boundary"]]
        for r in eligible:
            grad=r["native_backward_gradient"]
            plus=int(r["plus64_squared_loss"])
            minus=int(r["minus64_squared_loss"])
            diff=plus-minus
            assert diff==int(r["central_difference_sse"])
            assert r["gradient_and_fd_sign_agree"]==(grad==0 or diff==0 or (grad>0)==(diff>0))
        sign_groups[group]={
            "registered":len(z),"evaluated":len(eligible),
            "boundary_skipped":len(z)-len(eligible),
            "sign_matches":sum(r["gradient_and_fd_sign_agree"] for r in eligible),
            "zero_or_plateau":sum(r["native_backward_gradient"]==0 or int(r["central_difference_sse"])==0 for r in eligible),
        }
    trials={}
    for r in rs:
        if r["stage"]!="optimizer_trial":continue
        key=(r["seed"],r["group"],r["lr_q8"],r["direction"])
        assert key not in trials
        trials[key]=r
    assert set(trials)=={
        (seed,group,lr,direction) for seed in SEEDS for group in GROUPS
        for lr in LRS for direction in ("descent","reverse","zero")}
    for r in trials.values():
        assert r["native_full_optimizer"]
        assert r["group_changed_coordinates"]>=0
        assert len(r["geometry_after_sha256"])==64
        before=int(r["original_initial_squared_loss"])
        after=int(r["after_squared_loss"])
        assert after>=0 and before>0
        assert int(r["loss_change_vs_frozen"])==after-before
        changed=r["group_changed_coordinates"]
        l1=int(r["group_weight_step_l1"])
        l2=int(r["group_weight_step_l2_squared"])
        assert l1>=changed>=0
        assert l2>=changed>=0
        assert (l1==0)==(changed==0)
        assert (l2==0)==(changed==0)
        # All independent direction copies originate at exactly the same weights
        # per teacher and independently instantiated optimizer moments.
    for seed in SEEDS:
        baseline={r["original_initial_squared_loss"] for k,r in trials.items() if k[0]==seed}
        assert len(baseline)==1
    comps={}
    per_group={g:{"better_zero":0,"better_reverse":0,"negative_g_dot":0,"total":0} for g in GROUPS}
    per_lr={l:{"better_zero":0,"better_reverse":0,"total":0} for l in LRS}
    g_dots=[]
    for r in rs:
        if r["stage"]!="paired_comparison":continue
        key=(r["seed"],r["group"],r["lr_q8"])
        assert key not in comps
        comps[key]=r
    assert set(comps)=={(seed,g,lr) for seed in SEEDS for g in GROUPS for lr in LRS}
    for (seed,group,lr),comp in comps.items():
        desc=trials[(seed,group,lr,"descent")]
        rev=trials[(seed,group,lr,"reverse")]
        zero=trials[(seed,group,lr,"zero")]
        x=int(desc["after_squared_loss"]);y=int(rev["after_squared_loss"]);z=int(zero["after_squared_loss"])
        gd=int(desc["native_gradient_dot_weight_delta"])
        assert (x,y,z)==tuple(int(comp[k]) for k in ("descent_after_loss","reverse_after_loss","zero_after_loss"))
        assert comp["descent_better_than_zero"]==(x<z)
        assert comp["descent_better_than_reverse"]==(x<y)
        assert int(comp["descent_gradient_dot_delta"])==gd
        assert comp["descent_changed_coordinates"]==desc["group_changed_coordinates"]
        g_dots.append(gd)
        per_group[group]["total"]+=1
        per_lr[lr]["total"]+=1
        for check,name in ((x<z,"better_zero"),(x<y,"better_reverse")):
            per_group[group][name]+=int(check)
            per_lr[lr][name]+=int(check)
        per_group[group]["negative_g_dot"]+=int(gd<0)
    assert len(g_dots)==36
    g_dots.sort()
    median=trunc2(g_dots[17]+g_dots[18])
    bz=sum(c["better_zero"] for c in per_group.values())
    br=sum(c["better_reverse"] for c in per_group.values())
    directional=bz>=24 and br>=24 and median<0
    representation=all(per_group[g]["better_zero"]>0 for g in GROUPS)
    fmatches=sum(x["sign_matches"] for x in sign_groups.values())
    feval=sum(x["evaluated"] for x in sign_groups.values())
    gate=[r for r in rs if r["stage"]=="mechanism_gate"][0]
    assert (gate["directional_pass"],gate["representation_pass"],gate["pass"])==(
        directional,representation,directional and representation)
    assert (gate["better_than_zero"],gate["better_than_reverse"],gate["total_matched_trials"])==(bz,br,36)
    assert int(gate["median_gradient_dot_step"])==median
    assert gate["group_better_zero_counts"]==[per_group[g]["better_zero"] for g in GROUPS]
    assert (gate["finite_difference_sign_matches"],gate["finite_difference_evaluated"])==(fmatches,feval)
    ntp_gate=[r for r in rs if r["stage"]=="ntp_gate"][0]
    should_ntp=directional and representation
    assert ntp_gate["performed"]==ntp_gate["pass"]==should_ntp
    if should_ntp:
        assert counts["ntp"]==16 and counts["ntp_replay"]==256
        for direction in ("descent","reverse"):
            for epoch in range(1,9):
                z=[r for r in rs if r["stage"]=="ntp" and r["direction"]==direction and r["step"]==epoch]
                assert len(z)==1 and z[0]["supervised_tokens"]==2
                assert len(z[0]["geometry_hash"])==64
                rows=[r for r in rs if r["stage"]=="ntp_replay" and r["arm"]==direction and r["step"]==epoch]
                assert len(rows)==16
                assert len({(r["row"]["article"],r["row"]["reverse"],r["row"]["swap"],r["row"]["side"]) for r in rows})==16
                assert all(r["source_key_lag"] for r in rows)
    else:
        assert counts["ntp"]==counts["ntp_replay"]==0
    assert sum(counts.values())==len(rs)
    out={
        "schema":"ncq001s41/independent-audit/1",
        "receipt_sha256":sha(a.receipt),"receipt_rows":len(rs),
        "stage_counts":dict(counts),
        "frozen_checkpoint_and_tokenizer_hashes_verified":True,
        "sealed_test_unopened":True,"no_training_source_address_or_semantic_rule":True,
        "finite_difference_by_group":sign_groups,
        "paired_trials_by_group":per_group,
        "paired_trials_by_learning_rate":per_lr,
        "median_signed_gradient_dot_step":str(median),
        "mechanism_gate":gate,"ntp_gate":ntp_gate,
        "independent_rederivation_of_native_backward":False,
        "proves_general_geometry_learning":False,
    }
    Path(a.summary).write_text(json.dumps(out,sort_keys=True,indent=2)+"\n")
    print(json.dumps(out,sort_keys=True,indent=2))
if __name__=="__main__":main()
