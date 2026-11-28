use super::*;
use crate::protocol::STATE_SCHEMA;
use serde_json::{json, Value};

const MODEL: &str = "1111111111111111111111111111111111111111111111111111111111111111";
const TOKENIZER: &str = "2222222222222222222222222222222222222222222222222222222222222222";
const STATE: &str = "3333333333333333333333333333333333333333333333333333333333333333";

struct FiniteReference;

impl Backend for FiniteReference {
    fn image(&self) -> [String; 4] {
        std::array::from_fn(|_| STATE.to_owned())
    }

    fn read(&self, batch: &Batch, read: &Q31FirstPickRead) -> Result<Q31ReadOutput> {
        Ok(batch.read_reference(read)?)
    }

    fn train(
        &self,
        batch: &Batch,
        read: &Q31FirstPickRead,
        target: Target,
        rivals: Option<&[u32]>,
    ) -> Result<Q31ReadTrainStep> {
        train_reference(batch, read, target, rivals)
    }
}

#[test]
fn paired_finite_controls_pass_portable_before_physical_release() {
    partner_finite::check(&FiniteReference).unwrap();
}

fn snapshot(position: usize, role: &str, token_id: u16, first: [i32; 2]) -> Value {
    let mut words = vec![0i32; WIDTH];
    words[..2].copy_from_slice(&first);
    let bytes: Vec<u8> = words.iter().flat_map(|word| word.to_le_bytes()).collect();
    json!({
        "position": position, "role": role, "token_id": token_id,
        "tokens_seen": position + 1, "carry_q15": words,
        "carry_i32le_sha256": sha256(&bytes), "state_sha256": STATE
    })
}

fn capture(case_id: &str, question: u16, near_right: bool) -> Value {
    let prefix = [0u16, 2, 47, 47, question, 5];
    let prefix_bytes: Vec<u8> = prefix.iter().flat_map(|id| id.to_le_bytes()).collect();
    let query = if near_right { [0, 16384] } else { [16384, 0] };
    json!({
        "schema": STATE_SCHEMA, "convention": STATE_CONVENTION,
        "checkpoint_sha256": MODEL, "tokenizer_sha256": TOKENIZER,
        "case_id": case_id, "prefix": prefix, "prefix_u16le_sha256": sha256(&prefix_bytes),
        "candidate_prefix_range": [2, 5],
        "query": snapshot(5, "assistant_marker", 5, query),
        "candidates": [
            snapshot(2, "user_source_content", 47, [16384, 0]),
            snapshot(3, "user_source_content", 47, [0, 16384]),
            snapshot(4, "user_source_content", question, [-16384, 0])
        ]
    })
}

fn label() -> Value {
    json!({
        "pair_id": "01",
        "a": {"case_id":"left", "source":{"prefix_index": 2, "token_id": 47}},
        "b": {"case_id":"right", "source":{"prefix_index": 3, "token_id": 47}}
    })
}

fn tape(rows: &[Value]) -> Vec<u8> {
    let mut output = Vec::new();
    for row in rows {
        write_row(&mut output, row).unwrap();
    }
    output
}

fn fit_input<'a>(captures: &'a [u8], labels: &'a [u8]) -> FitInputs<'a> {
    FitInputs {
        captures,
        labels,
        model_pin: MODEL,
        tokenizer_pin: TOKENIZER,
    }
}

#[test]
fn private_labels_drive_only_the_fixed_fit_and_score_reloads_the_same_gate() {
    let captures = tape(&[
        capture("extra", 20, true),
        capture("left", 21, false),
        capture("right", 22, true),
        capture("left-two", 23, false),
        capture("right-two", 24, true),
    ]);
    let mut pair_two = label();
    pair_two["pair_id"] = "02".into();
    pair_two["a"]["case_id"] = "left-two".into();
    pair_two["b"]["case_id"] = "right-two".into();
    let labels = tape(&[label(), pair_two]);
    let output = std::env::temp_dir().join(format!(
        "v3-occurrence-read-finite-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fit(
        &FiniteReference,
        fit_input(&captures, &labels),
        &output,
        RivalPolicy::StrongestWrong,
    )
    .unwrap();
    let repeat_output = output.with_extension("repeat");
    fit(
        &FiniteReference,
        fit_input(&captures, &labels),
        &repeat_output,
        RivalPolicy::StrongestWrong,
    )
    .unwrap();
    for deterministic in [
        "fit.json",
        "fit-steps.jsonl",
        "frozen.q31",
        "aligned.pass-1.q31",
        "exchanged.pass-1.q31",
        "aligned.q31",
        "exchanged.q31",
    ] {
        assert_eq!(
            fs::read(output.join(deterministic)).unwrap(),
            fs::read(repeat_output.join(deterministic)).unwrap()
        );
    }
    let steps = fs::read(output.join("fit-steps.jsonl")).unwrap();
    let steps: Vec<Value> = json_lines(&steps).map(|row| row.unwrap()).collect();
    assert_eq!(steps.len(), 16);
    for (index, step) in steps.iter().enumerate() {
        let cases = [
            "left",
            "left",
            "right",
            "right",
            "left-two",
            "left-two",
            "right-two",
            "right-two",
        ];
        assert_eq!(step["case_id"], cases[index % cases.len()]);
        assert_eq!(step["arm"], ["aligned", "exchanged"][index % 2]);
        assert_eq!(step["side"], ["a", "a", "b", "b"][index % 4]);
        assert_eq!(step["pass"], index / cases.len() + 1);
        assert_eq!(step["pair_id"], ["01", "02"][(index / 4) % 2]);
        assert!(step.get("target_pick").is_none());
        assert!(step.get("designated_rival").is_none());
    }
    for case in ["left", "right", "left-two", "right-two"] {
        for arm in ["aligned", "exchanged"] {
            assert_eq!(
                steps
                    .iter()
                    .filter(|step| step["case_id"] == case && step["arm"] == arm)
                    .count(),
                2
            );
        }
    }
    assert_eq!(steps[0]["case_id"], "left");
    assert_eq!(steps[0]["target"]["prefix_index"], 2);
    assert_eq!(steps[1]["case_id"], "left");
    assert_eq!(steps[1]["target"]["prefix_index"], 3);
    assert_eq!(steps[2]["case_id"], "right");
    assert_eq!(steps[2]["target"]["prefix_index"], 3);
    assert_eq!(steps[3]["case_id"], "right");
    assert_eq!(steps[3]["target"]["prefix_index"], 2);
    assert_eq!(
        steps[0]["gate_before_sha256"],
        steps[1]["gate_before_sha256"]
    );

    let manifest: Manifest =
        serde_json::from_slice(&fs::read(output.join("fit.json")).unwrap()).unwrap();
    let arm = Arm::parse("frozen").unwrap();
    let gates = fs::read(output.join(arm.head_file())).unwrap();
    assert_eq!(gates.len(), 12_297);
    assert_eq!(manifest.gates.frozen, sha256(&gates));
    assert_eq!(manifest.updates_per_arm, 8);
    assert_eq!(manifest.passes_gates.len(), 2);
    assert_eq!(manifest.passes_gates[1].aligned, manifest.gates.aligned);
    assert_eq!(
        manifest.passes_gates[0].aligned,
        sha256(&fs::read(output.join("aligned.pass-1.q31")).unwrap())
    );
    let mut trace = Vec::new();
    score(
        &FiniteReference,
        &captures,
        &manifest,
        arm,
        &gates,
        &mut trace,
        std::io::sink(),
    )
    .unwrap();
    let mut repeat_trace = Vec::new();
    score(
        &FiniteReference,
        &captures,
        &manifest,
        arm,
        &gates,
        &mut repeat_trace,
        std::io::sink(),
    )
    .unwrap();
    assert_eq!(trace, repeat_trace);
    let trace: Vec<Value> = json_lines(&trace).map(|row| row.unwrap()).collect();
    assert_eq!(trace.len(), 5);
    assert_eq!(trace[0]["case_id"], "extra");
    assert_eq!(
        trace[1]["selected"],
        json!({"kind":"source","prefix_index":2,"role":"user","token_id":47})
    );
    assert_eq!(
        trace[2]["selected"],
        json!({"kind":"source","prefix_index":3,"role":"user","token_id":47})
    );
    assert_eq!(trace[2]["read_sha256"], manifest.gates.frozen);
    assert!(trace.iter().all(|row| row.get("target").is_none()));

    let partner_output = output.with_extension("partner");
    fit(
        &FiniteReference,
        fit_input(&captures, &labels),
        &partner_output,
        RivalPolicy::Partner,
    )
    .unwrap();
    let partner_log = fs::read(partner_output.join("fit-steps.jsonl")).unwrap();
    let partner_steps = json_lines::<Value>(&partner_log)
        .collect::<Result<Vec<_>>>()
        .unwrap();
    assert_eq!(partner_steps.len(), steps.len());
    for (partner, stock) in partner_steps.iter().zip(steps) {
        for key in ["pass", "pair_id", "case_id", "side", "arm", "target"] {
            assert_eq!(partner[key], stock[key], "{key}");
        }
        let target_position = stock["target"]["prefix_index"].as_u64().unwrap();
        assert_eq!(partner["target_pick"], target_position - 1);
        assert_eq!(partner["rival_pick"], 4 - target_position);
        assert_eq!(
            partner["designated_rival"],
            json!({"prefix_index":5 - target_position, "token_id":47}),
        );
    }
    let partner_manifest: Manifest =
        serde_json::from_slice(&fs::read(partner_output.join("fit.json")).unwrap()).unwrap();
    assert_eq!(partner_manifest.gates.frozen, manifest.gates.frozen);
    assert_eq!(partner_manifest.fit_trace_sha256, sha256(&partner_log));
    fs::remove_dir_all(partner_output).unwrap();
    fs::remove_dir_all(output).unwrap();
    fs::remove_dir_all(repeat_output).unwrap();
}

#[test]
fn fit_rejects_wrong_addresses_repeated_cases_and_modified_source_state() {
    let a = capture("left", 21, false);
    let b = capture("right", 22, true);
    let captures = tape(&[a.clone(), b.clone()]);
    let mut wrong = label();
    wrong["b"]["source"]["prefix_index"] = 7.into();
    assert!(schedule(&fit_input(&captures, &tape(&[wrong]))).is_err());
    let mut repeated = label();
    repeated["pair_id"] = "02".into();
    assert!(schedule(&fit_input(&captures, &tape(&[label(), repeated]))).is_err());
    let mut modified = b;
    modified["candidates"][1]["state_sha256"] = TOKENIZER.into();
    assert!(schedule(&fit_input(&tape(&[a, modified]), &tape(&[label()]))).is_err());
}
