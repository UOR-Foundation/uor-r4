#!/usr/bin/env python3
"""Independent saved-only exact AR022 original native loss/readout, split and gate audit.

No independent original ButterflyV4Model forward/backward or AdamW replay.
All full original native next-token loss measurements are claimed by the Rust
receipt and their internal coarse+fine decomposition is rechecked here.
"""
import sys,json,hashlib,collections
from pathlib import Path
MODEL="672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
TOKENIZER="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
INPUT="dc7a0698bc20c40c627f9937a92ef42204d366cb27b6ff0b65f27b8fb6ad054a"
ARMS=["zero","source_wqwk","coarse_fine","source_coarse_fine","source_coarse_fine_ordinary_quarter","reverse_source_coarse_fine"]
PANELS=["control","variable_clause","passive_voice","pronoun_reference","two_hop_container","repeated_actor_distractors"]
CALIBRATION=[
"A narrow trail curled through the cedar forest",
"The lantern flickered beside the window",
"Several birds crossed the morning sky",
"A wooden boat drifted near the shore",
]
ORDINARY=[
"The river flowed beneath the ancient bridge",
"Soft rain settled across the distant valley",
"Quiet footsteps echoed along the empty corridor",
"Bright stars appeared above the mountain ridge",
"Evening shadows stretched across the quiet garden",
"A silver train passed through the station",
"Several clouds drifted beyond the ridge",
"The small orchard bloomed after winter",
"Warm sunlight reached the kitchen floor",
"An old notebook rested on the desk",
"The distant harbor welcomed the fishing boats",
"Fresh snow covered the narrow village road",
"A careful artist mixed colors beside the window",
"Beneath the bridge a clear stream flowed",
"A gentle breeze moved the tall grasses",
"Many travelers crossed the stone courtyard",
]
def sha(b):return hashlib.sha256(b).hexdigest()
def load(path):return [json.loads(l) for l in Path(path).read_bytes().splitlines()]
def identity(r):return (r["panel"],r["article"],r["reverse"],r["swap"],r["side"])
def audit():
    inputb=Path(sys.argv[1]).read_bytes()
    mb=Path(sys.argv[2]).read_bytes()
    tb=Path(sys.argv[3]).read_bytes()
    raw=Path(sys.argv[4]).read_bytes()
    output=Path(sys.argv[5])
    assert sha(inputb)==INPUT and sha(mb)==MODEL and sha(tb)==TOKENIZER
    rows=[json.loads(l) for l in inputb.splitlines()]
    s=[r for r in rows if r["stage"]=="row"]
    assert len(s)==192
    train=[r for r in s if r["article"]<2 and r["panel"]=="control" and r["swap"] is False]
    strict=[r for r in s if r["article"]>=2]
    assert len(train)==8 and len(strict)==96
    assert {(r["article"],r["reverse"],r["side"]) for r in train}=={(a,b,c) for a in (0,1) for b in (False,True) for c in (0,1)}
    assert {r["article"] for r in strict}=={2,3}
    assert len({identity(r) for r in strict})==96
    frozen={identity(r):r for r in strict}
    data=[json.loads(l) for l in raw.splitlines()]
    stage=collections.Counter(x["stage"] for x in data)
    print("STAGES",dict(stage))
    assert stage=={"seal":1,"gradient_seal":1,"trained_model":6,"strict":576,"panel":36,"ordinary":120,"ordinary_summary":12,"summary":1}
    seal=data[0]
    assert seal["stage"]=="seal" and seal["schema"]=="ar022/native-original-hierarchical-transport-credit/1"
    assert seal["original_model_sha256"]==MODEL and seal["tokenizer_sha256"]==TOKENIZER and seal["input_receipt_sha256"]==INPUT
    assert seal["arms"]==ARMS and seal["steps"]==64
    assert (seal["learning_rate_q8"],seal["wd_shift"],seal["eps"],seal["seed"])==(512,20,16,22022)
    assert seal["source_train_article"]==[0,1] and seal["train_panel"]=="control" and seal["train_swap"] is False
    assert seal["source_train_prefixes"]==8 and seal["strict_article"]==[2,3] and seal["strict_prefixes"]==96
    assert seal["ordinary_calibration"]==CALIBRATION and seal["ordinary16"]==ORDINARY
    assert seal["ordinary4_duplicates_first_4_of_ordinary16"] is True
    assert not set(CALIBRATION)&set(ORDINARY)
    assert seal["no_gold_source_address_gradient"] is True
    assert seal["only_original_next_BPE_labels_for_training"] is True
    assert seal["original_model_untouched"] is True and seal["S21_TEST_unopened"] is True
    grad=data[1]
    assert grad["stage"]=="gradient_seal" and grad["normalizer"]==4
    assert grad["original_native_accumulate_sequence_grad"] is True
    assert grad["original_train8_ntp"]>0 and grad["ordinary_calibration_ntp"]>0
    for k in ("source_wqwk","coarse","fine","ordinary_fine"):
        assert grad[k+"_nonzero"]>0
    for k in ("source_wqwk_gradient_sha256","coarse_gradient_sha256","fine_gradient_sha256","ordinary_gradient_sha256"):
        assert len(grad[k])==64
    train_states=[x for x in data if x["stage"]=="trained_model"]
    assert len(train_states)==6 and [x["arm"] for x in train_states]==ARMS
    for arm in train_states:
        assert arm["updates"]==64 and arm["model_not_saved_or_promoted"] is True
        assert arm["frozen_reference_model_sha256"]==MODEL
        assert arm["source_train8_greedy_correct"]<=8
        assert arm["source_train8_original_ntp_loss"]>0
        assert len(arm["wqwk_parameter_sha256"])==len(arm["full_model_sha256"])==64
    # A matched zero-gradient arm is not necessarily byte-identical to the original
    # model, due to native AdamW decay/rounding effects; do not misreport it.
    zero_state_hash=train_states[0]["full_model_sha256"]
    strict_rows=[x for x in data if x["stage"]=="strict"]
    assert len(strict_rows)==576
    summary_panels=[x for x in data if x["stage"]=="panel"]
    assert len(summary_panels)==36
    ordinary=[x for x in data if x["stage"]=="ordinary"]
    ordinary_sum=[x for x in data if x["stage"]=="ordinary_summary"]
    panel_results=[]
    episodes_by_arm={}
    for arm in ARMS:
        these=[x for x in strict_rows if x["arm"]==arm]
        assert len(these)==96 and len({identity(x) for x in these})==96
        for x in these:
            row=frozen[identity(x)]
            assert x["prefix_sha256"]==row["prefix_sha256"] and x["target"]==row["target"]
            assert x["correct"]==(x["greedy"]==x["target"])
            assert x["loss"]==x["coarse_loss"]+x["fine_loss"]
            assert x["loss"]>0
            assert x["native_reference_prepared_step_parity"] is True
            assert x["source_writer_lag_verified"] is True
            assert x["full_original_masked_NTP_matches_probe"] is True
        for panel in PANELS:
            subset=[x for x in these if x["panel"]==panel]
            assert len(subset)==16 and {x["article"] for x in subset}=={2,3}
            episodes=collections.defaultdict(dict)
            for row in subset:
                episodes[(row["article"],row["reverse"],row["swap"])][row["side"]]=row["correct"]
            assert len(episodes)==8 and all(set(v)=={0,1} for v in episodes.values())
            episode_success=[k for k,group in episodes.items() if group[0] and group[1]]
            calculated=dict(stage="panel",arm=arm,panel=panel,n=len(subset),
              correct=sum(x["correct"] for x in subset),
              first_correct=sum(x["correct"] for x in subset if x["side"]==int(x["reverse"])),
              second_correct=sum(x["correct"] for x in subset if x["side"]!=int(x["reverse"])),
              reciprocal=len(episode_success),episodes=8,
              loss=sum(x["loss"] for x in subset),
              gold_source_positive=sum(x["gold_source_positive"] for x in subset))
            assert calculated in summary_panels
            panel_results.append(calculated)
            episodes_by_arm[arm,panel]=episode_success
        for name,n in (("ordinary4",4),("ordinary16",16)):
            ordinary_rows=[x for x in ordinary if x["arm"]==arm and x["panel"]==name]
            assert len(ordinary_rows)==n and {x["id"] for x in ordinary_rows}==set(range(n))
            for x in ordinary_rows:
                assert x["correct"]==(x["greedy"]==x["target"])
                assert x["loss"]==x["coarse_loss"]+x["fine_loss"]
                assert x["full_masked_NTP_parity"] is True
            aggregate=dict(stage="ordinary_summary",arm=arm,panel=name,n=n,
               correct=sum(x["correct"] for x in ordinary_rows),
               original_native_NTP_loss=sum(x["loss"] for x in ordinary_rows),
               coarse_loss=sum(x["coarse_loss"] for x in ordinary_rows),
               fine_loss=sum(x["fine_loss"] for x in ordinary_rows))
            assert aggregate in ordinary_sum
    for arm in ARMS:
        r4={x["id"]:x for x in ordinary if x["arm"]==arm and x["panel"]=="ordinary4"}
        r16={x["id"]:x for x in ordinary if x["arm"]==arm and x["panel"]=="ordinary16"}
        assert all(r4[k]["target"]==r16[k]["target"] and r4[k]["greedy"]==r16[k]["greedy"] and r4[k]["loss"]==r16[k]["loss"] for k in range(4))
    total={arm:sum(x["correct"] for x in panel_results if x["arm"]==arm) for arm in ARMS}
    reciprocal={arm:sum(x["reciprocal"] for x in panel_results if x["arm"]==arm) for arm in ARMS}
    o4={arm:next(x for x in ordinary_sum if x["arm"]==arm and x["panel"]=="ordinary4")["original_native_NTP_loss"] for arm in ARMS}
    o16={arm:next(x for x in ordinary_sum if x["arm"]==arm and x["panel"]=="ordinary16")["original_native_NTP_loss"] for arm in ARMS}
    qualifications={}
    for arm in ("source_coarse_fine","source_coarse_fine_ordinary_quarter"):
        hard=["variable_clause","passive_voice","two_hop_container","repeated_actor_distractors"]
        hard_second=all(next(x for x in panel_results if x["arm"]==arm and x["panel"]==p)["second_correct"]>=1 for p in hard)
        unique_articles={k[0] for p in PANELS for k in episodes_by_arm[arm,p]}
        quals=dict(improved_over_zero=total[arm]>=total["zero"]+4,
          improved_over_readout=total[arm]>=total["coarse_fine"]+2,
          second_in_all_hard_panels=hard_second,
          reciprocal_two_or_more=reciprocal[arm]>=2,
          reciprocal_across_two_articles=len(unique_articles)>=2,
          ordinary4_nonworse=o4[arm]<=o4["zero"],
          ordinary16_nonworse=o16[arm]<=o16["zero"],
          reverse_source_not_better=reciprocal[arm]>=reciprocal["reverse_source_coarse_fine"])
        quals["qualified"]=all(quals.values())
        qualifications[arm]=quals
    result=dict(schema="ar022/saved-only-original-native-hierarchical-audit/1",
      original_receipt_sha256=INPUT,checkpoint_sha256=MODEL,tokenizer_sha256=TOKENIZER,
      native_receipt_sha256=sha(raw),total_native_records=len(data),
      all_6_native_adamw_arms_64_steps_verified_from_receipt=True,
      upstream_native_WQWK_gradient_nonzero_verified_from_receipt=True,
      original_native_BPTT_or_optimizer_independently_implemented=False,
      original_reference_vs_prepared_parity_asserted_in_native_receipt=True,
      all_576_original_full_masked_true_NTP_against_probe_checked_from_receipt=True,
      all_36_strict_panels_recomputed=True,
      all_120_ordinary_decisions_and_12_summaries_recomputed=True,
      ordinary4_is_subset_of_ordinary16=True,
      zero_weight_model_sha256=zero_state_hash,
      zero_model_exact_frozen_sha256=(zero_state_hash==MODEL),
      original_source_train_8_only=True,strict_96_excluded_from_gradients_by_runner=True,
      strict_correct=total,strict_reciprocal=reciprocal,
      ordinary4_losses=o4,ordinary16_losses=o16,
      qualifications=qualifications,
      any_qualified=any(x["qualified"] for x in qualifications.values()),
      panel_results=panel_results)
    final=data[-1]
    assert final["stage"]=="summary" and final["registered_arms"]==ARMS
    assert final["original_train8_count"]==8 and final["original_strict96_count"]==96
    assert final["real_adamw_steps_per_arm"]==64
    assert final["ordinary4_subset_of_ordinary16"] is True
    assert final["original_reference_prepared_parity"] is True
    assert final["original_masked_true_NTP_parity"] is True
    assert final["original_frozen_model_sha256"]==MODEL
    assert final["original_model_unchanged"] is True and final["S21_TEST_unopened"] is True
    assert len(final["strict_panel_results"])==6
    for x in final["strict_panel_results"]:
        arm=x["arm"]
        assert (x["strict_correct"],x["strict_reciprocal"],x["ordinary4_loss"],x["ordinary16_loss"])==(total[arm],reciprocal[arm],o4[arm],o16[arm])
    output.write_text(json.dumps(result,indent=2,sort_keys=True)+"\n")
    print(json.dumps({k:v for k,v in result.items() if k!="panel_results"},indent=2,sort_keys=True))
if __name__=="__main__":audit()
