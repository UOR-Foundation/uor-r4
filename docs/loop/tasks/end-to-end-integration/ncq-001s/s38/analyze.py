#!/usr/bin/env python3
"""Independent, read-only S38 protocol and integer receipt audit. No native rerun."""
from collections import Counter,defaultdict
from pathlib import Path
import argparse,hashlib,json,statistics

DIMS=[8,64,256]; AMPS=[1024,16384,131072]; MAGS=[0,1,4,16,64,256,4096,1048576]
MODEL="672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
TOKENIZER="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
def sha(path):return hashlib.sha256(Path(path).read_bytes()).hexdigest()
def summarize_probes(rows,kind):
    p=[probe for r in rows for probe in r[kind]]
    assert len(p)==len(rows)*4
    for probe in p:
        predicted=int(probe["predicted"]);observed=int(probe["observed"])
        assert probe["nonzero_both"]==(predicted!=0 and observed!=0)
        assert probe["observed_zero"]==(observed==0)
        assert probe["predicted_zero"]==(predicted==0)
        assert probe["sign_match"]==(predicted!=0 and observed!=0 and (predicted>0)==(observed>0))
        err=abs(predicted-observed)*1_000_000//max(abs(predicted),abs(observed),1)
        assert int(probe["relative_error_ppm"])==err
    nz=[p for p in p if p["nonzero_both"]]
    return {"probes":len(p),"both_nonzero":len(nz),
       "sign_agreement":sum(x["sign_match"] for x in nz),
       "zero_observed":sum(x["observed_zero"] for x in p),
       "median_relative_error_ppm":statistics.median(int(x["relative_error_ppm"]) for x in nz) if nz else None}
def main():
    ap=argparse.ArgumentParser();ap.add_argument("receipt");ap.add_argument("model");ap.add_argument("tokenizer");ap.add_argument("summary");a=ap.parse_args()
    data=[json.loads(line) for line in Path(a.receipt).read_text().splitlines() if line.strip()]
    tally=Counter(r["stage"] for r in data)
    assert tally=={"inputs":1,"butterfly":108,"butterfly_linear":108,"rmsnorm":108,"optimizer":128},tally
    header=data[0];assert header["schema"]=="ncq001s38/operator-learning-audit/1"
    assert sha(a.model)==header["checkpoint_sha256"]==MODEL
    assert sha(a.tokenizer)==header["tokenizer_sha256"]==TOKENIZER
    assert header["dimensions"]==DIMS and header["amplitudes"]==AMPS
    assert header["seeds"]==12 and header["probes_per_sample"]==4
    assert (header["input_step"],header["parameter_step"],header["fixed_shear_init"])==(256,64,12288)
    assert header["optimizer_magnitudes"]==MAGS and header["optimizer_steps"]==8
    assert (header["seed_optimizer"],header["lr_q8"],header["wd_shift"],header["eps"])==(38,512,20,16)
    assert header["original_s21_test_opened"] is False
    assert header["semantic_training_or_source_oracle"] is False
    summary={}
    for stage in ("butterfly","butterfly_linear","rmsnorm"):
        rows=[r for r in data if r["stage"]==stage]
        assert {(x["dim"],x["seed"],x["amplitude"]) for x in rows}=={(d,s,amp) for d in DIMS for s in range(12) for amp in AMPS}
        v={"cases":len(rows),"input_finite_difference":summarize_probes(rows,"input_probes")}
        if stage!="rmsnorm":
            v["parameter_finite_difference"]=summarize_probes(rows,"parameter_probes")
        if stage=="butterfly":
            v["exact_inverse"] =sum(x["inverse_exact"] for x in rows)
            v["exact_backward_recovery"]=sum(x["backward_activation_recovery_exact"] for x in rows)
            errors=[int(x["relative_squared_energy_error_ppm"]) for x in rows]
            v["median_energy_drift_ppm"]=statistics.median(errors)
            v["max_energy_drift_ppm"]=max(errors)
            for x in rows:
                assert int(x["relative_squared_energy_error_ppm"])==abs(int(x["energy_after"])-int(x["energy_before"]))*1000000//max(int(x["energy_before"]),1)
        if stage=="rmsnorm":
            v["median_radial_dot_relative_ppm"]=statistics.median(int(x["radial_relative_ppm"]) for x in rows)
            v["max_radial_dot_relative_ppm"]=max(int(x["radial_relative_ppm"]) for x in rows)
            v["median_scale2_output_l1_delta"]=statistics.median(int(x["scale2_output_l1_integer_delta"]) for x in rows)
            v["all_zero_input_adjoints"]=sum(x["input_gradient_zero_coords"]==x["dim"] for x in rows)
        summary[stage]=v
    opt=[r for r in data if r["stage"]=="optimizer"]
    assert {(r["magnitude"],r["negative"],r["step"]) for r in opt}=={(m,sgn,s) for m in MAGS for sgn in (False,True) for s in range(1,9)}
    result=defaultdict(dict)
    for m in MAGS:
        for neg in (False,True):
            rr=sorted((r for r in opt if r["magnitude"]==m and r["negative"]==neg),key=lambda r:r["step"])
            expected_m=expected_v=0
            for i,r in enumerate(rr):
                assert r["step"]==i+1
                if i:assert r["before"]==rr[i-1]["after"]
                signed=-m if neg else m
                numerator=7*expected_m+signed
                expected_m=(abs(numerator)//8)*(1 if numerator>=0 else -1)
                expected_v=(63*expected_v+signed*signed)//64
                assert r["adam_first_moment"]==expected_m,(m,neg,i,expected_m,r["adam_first_moment"])
                assert r["adam_second_moment"]==expected_v
                assert r["net_vs_zero"]==r["after"]-r["zero_reference"]
            result[str(m)]["negative" if neg else "positive"]={
                "step1_net_vs_zero":rr[0]["net_vs_zero"],
                "step8_net_vs_zero":rr[-1]["net_vs_zero"],
                "step8_first_moment":rr[-1]["adam_first_moment"],
                "step8_second_moment":rr[-1]["adam_second_moment"],
                "any_param_movement_vs_zero":any(r["net_vs_zero"]!=0 for r in rr),
            }
    for step in range(1,9):
        assert len({r["zero_reference"] for r in opt if r["step"]==step})==1
    assert all(not result[str(m)][sgn]["any_param_movement_vs_zero"] for m in (0,1,4) for sgn in ("positive","negative"))
    answer={"schema":"ncq001s38/independent-audit/1","receipt_sha256":sha(a.receipt),"receipt_rows":len(data),
      "verified_original_checkpoint_and_tokenizer":True,"source_oracle_or_semantic_training":False,
      "stage_counts":dict(tally),"operators":summary,"optimizer":dict(result),
      "integer_moments_independently_recomputed":True,
      "full_continuous_gradient_proof":False,"independently_reimplemented_native_operator":False}
    Path(a.summary).write_text(json.dumps(answer,sort_keys=True,indent=2)+"\n")
    print(json.dumps({"operators":summary,"optimizer":result,"receipt_rows":len(data)},sort_keys=True,indent=2))
if __name__=="__main__":main()
