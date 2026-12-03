#!/usr/bin/env python3
"""Independent S43 native, full-causal-coverage audit. Never rerun model."""
import argparse,collections,hashlib,json
from pathlib import Path
M="672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
T="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
SCALES=("one_q15","four_q15","sufficient_positive")
MODES=("read_only","copy_only","combined")
def sha(path):return hashlib.sha256(Path(path).read_bytes()).hexdigest()
def sign(x):return (x>0)-(x<0)
def main():
    parser=argparse.ArgumentParser()
    for n in ("receipt","model","tokenizer","summary"):parser.add_argument(n)
    a=parser.parse_args()
    r=[json.loads(x) for x in Path(a.receipt).read_text().splitlines() if x.strip()]
    assert r and r[0]["stage"]=="inputs"
    x=r[0]
    assert x["schema"]=="ncq001s43/positive-sparsemax-support/1"
    assert sha(a.model)==x["checkpoint_sha256"]==M
    assert sha(a.tokenizer)==x["tokenizer_sha256"]==T
    assert x["exposed_prompt_count"]==16 and x["labels"]==["correct","exchanged"]
    assert x["key_delta_cap"]==1<<25 and x["score_padding"]==512
    assert x["score_budgets"]==[
        ["one_q15",32768],["four_q15",131072],
        ["sufficient_positive","max_score_minus_candidate_plus_q15_plus512"]
    ]
    assert x["signs"]==[-1,1] and x["all_visible_candidates"]
    assert not x["original_s21_test_opened"] and not x["source_address_training"]
    assert not x["source_oracle_used_in_intervention"] and x["original_forward_unchanged"]
    counts=collections.Counter(e["stage"] for e in r)
    assert counts=={"inputs":1,"loss_parity":32,
                    "candidate_intervention":1032,"integrity_gate":1},counts
    parity={(e["row_id"],e["label"]):e for e in r if e["stage"]=="loss_parity"}
    assert set(parity)=={(i,label) for i in range(16) for label in ("correct","exchanged")}
    for (row_id,label),e in parity.items():
        assert e["parity_exact"]
        assert e["probe_loss"]==e["original_loss"]==e["coarse_loss"]+e["fine_loss"]
        assert len(e["head0_selected"])==8 and len(e["head0_positive"])>=1
        assert e["visible"]>8 and len(e["head0_positive"])<=8
        assert set(e["head0_positive"]).issubset(set(e["head0_selected"]))
        assert e["target_token"]==e["row"]["gold_id"] if label=="correct" else e["target_token"]==e["row"]["exchanged_id"]
        assert e["query_value"]!=0 and 0<=e["query_coordinate"]<64
    details=collections.defaultdict(list)
    by_label=collections.defaultdict(dict)
    rate=collections.defaultdict(collections.Counter)
    for e in r:
        if e["stage"]!="candidate_intervention":continue
        loc=(e["row_id"],e["label"])
        assert loc in parity
        baseline=parity[loc]
        assert e["base_loss"]==baseline["original_loss"]
        assert e["max_score"]==baseline["head0_max_score"]
        assert e["query_coordinate"]==baseline["query_coordinate"]
        assert e["query_coordinate_sign"]==sign(baseline["query_value"])
        assert (e["entry"] in baseline["head0_selected"])==e["original_selected"]
        assert (e["entry"] in baseline["head0_positive"])==e["original_positive"]
        assert set(e["scales"])==set(SCALES) and set(e["credit"])==set(MODES)
        assert e["credit"]["copy_only"]["read"]==0
        assert e["credit"]["read_only"]["copy"]==0
        assert e["credit"]["combined"]["read"]==e["credit"]["read_only"]["read"]
        assert e["credit"]["combined"]["copy"]==e["credit"]["copy_only"]["copy"]
        assert all(e["credit"][mode]["selected"]==e["original_selected"] for mode in MODES)
        details[loc].append(e)
        by_label[(e["row_id"],e["entry"])][e["label"]]=e
        for scale,p in e["scales"].items():
            intended=(32768 if scale=="one_q15" else 131072 if scale=="four_q15"
                      else max(1,e["max_score"]-e["base_score"]+32768+512))
            assert p["requested_score_delta"]==intended
            denom=abs(baseline["query_value"])
            amount=max(1,min(1<<25,(intended*(1<<18)+denom-1)//denom))
            assert p["requested_key_delta"]==amount
            assert p["key_cap_applied"]==(amount==1<<25)
            assert p["original_score"]==e["base_score"]
            assert p["actual_score_plus"]>=p["actual_score_minus"]
            assert p["score_increase_observed"]==p["actual_score_plus"]-e["base_score"]
            assert int(p["native_loss_difference"])==p["plus_loss"]-p["minus_loss"]
            assert p["positive_support_activated"]==(not e["original_positive"] and p["plus_positive"])
            assert p["positive_support_lost"]==(e["original_positive"] and not p["minus_positive"])
            region="off" if not e["original_selected"] else "on"
            k=(e["label"],scale,region)
            rate[k]["cases"]+=1
            rate[k]["plus_selected"]+=int(p["plus_selected"])
            rate[k]["new_positive"]+=int(p["positive_support_activated"])
            rate[k]["plus_positive"]+=int(p["plus_positive"])
            rate[k]["nonflat"]+=int(p["plus_loss"]!=p["minus_loss"])
            rate[k]["plus_loss_changed"]+=int(p["plus_loss"]!=e["base_loss"])
            rate[k]["key_capped"]+=int(p["key_cap_applied"])
            for mode in MODES:
                cc=e["credit"][mode]["centered"]
                fd=int(p["native_loss_difference"])
                modekey=(e["label"],scale,region,mode)
                rate[modekey]["probes"]+=1
                rate[modekey]["nonzero_both"]+=int(cc!=0 and fd!=0)
                rate[modekey]["sign_match"]+=int(cc!=0 and fd!=0 and sign(cc)==sign(fd))
    for k,v in parity.items():
        assert len(details[k])==v["visible"]
        assert len({e["entry"] for e in details[k]})==v["visible"]
        assert sum(not e["original_selected"] for e in details[k])==v["visible"]-8
    assert len(by_label)==516
    label_sensitivity=collections.Counter()
    for item,z in by_label.items():
        assert set(z)=={"correct","exchanged"}
        for mode in MODES:
            g=z["correct"]["credit"][mode]["centered"]
            h=z["exchanged"]["credit"][mode]["centered"]
            label_sensitivity[mode+"_changed"]+=int(g!=h)
            label_sensitivity[mode+"_reversed"]+=int(g*h<0)
            for sc in SCALES:
                plus=z["correct"]["scales"][sc]
                inv=z["exchanged"]["scales"][sc]
                assert plus["plus_selected"]==inv["plus_selected"]
                assert plus["plus_positive"]==inv["plus_positive"]
    gate=[e for e in r if e["stage"]=="integrity_gate"][0]
    assert gate["parity_count"]==32 and gate["causal_candidate_target_cases"]==1032
    assert gate["exact_native_loss_parity"] and gate["no_training_source_oracle"]
    assert not gate["original_s21_test_opened"]
    off=rate[("correct","sufficient_positive","off")]
    assert off["cases"]==388
    support_gate=off["new_positive"]*4>=off["cases"]
    loss_gate=off["nonflat"]>=20
    scores={}
    for mode in MODES:
        q=rate[("correct","sufficient_positive","off",mode)]
        scores[mode]={
            "eligible":q["nonzero_both"],"matched":q["sign_match"],
            "percent":100*q["sign_match"]/q["nonzero_both"] if q["nonzero_both"] else None,
            "passes_55_percent_with_20":q["nonzero_both"]>=20 and q["sign_match"]*100>=55*q["nonzero_both"]
        }
    out={
        "schema":"ncq001s43/independent-audit/1",
        "receipt_sha256":sha(a.receipt),"receipt_rows":len(r),
        "stages":dict(counts),"frozen_sha256s_verified":True,
        "native_original_loss_parity_32_of_32":True,"all_causal_visible_candidates_probed":True,
        "original_s21_test_unopened":True,"semantic_source_address_training":False,
        "offsupport_positive_activation_gate_pass":support_gate,
        "offsupport_actual_loss_nonzero_gate_pass":loss_gate,
        "positive_support_and_loss_mechanism_pass":support_gate and loss_gate,
        "offsupport_correct_label_directional_credit":scores,
        "centered_credit_label_differences":dict(label_sensitivity),
        "causal_rates":{str(k):dict(v) for k,v in sorted(rate.items(),key=lambda x:str(x[0]))},
        "source_oracle_optimizer_used":False,
        "new_training_rule_qualified":False,
        "proves_emergent_language_learning":False
    }
    Path(a.summary).write_text(json.dumps(out,indent=2,sort_keys=True)+"\n")
    print(json.dumps({k:v for k,v in out.items() if k!="causal_rates"},indent=2,sort_keys=True))
if __name__=="__main__":main()
