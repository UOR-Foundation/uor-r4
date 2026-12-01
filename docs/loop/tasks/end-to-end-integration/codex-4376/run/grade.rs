use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, env, fs, path::Path};
use uor_r4_native_vector::butterfly_rotor_v3::{ButterflyV3Model, ButterflyV3Session};
use uor_r4_tokenizer::ByteBpeTokenizer;

fn object(p: &Path) -> Value {
    serde_json::from_slice(&fs::read(p).unwrap()).unwrap()
}
fn rows(p: &Path) -> Vec<Value> {
    fs::read_to_string(p)
        .unwrap()
        .lines()
        .map(|s| serde_json::from_str(s).unwrap())
        .collect()
}
fn ids(v: &Value) -> Vec<u16> {
    serde_json::from_value(v.clone()).unwrap()
}
fn score_file(p: &str) -> BTreeMap<usize, (u64, u64, usize)> {
    let mut scores = BTreeMap::new();
    for line in fs::read_to_string(p).unwrap().lines() {
        let v: Vec<u64> = line
            .split_whitespace()
            .map(|s| s.parse().unwrap())
            .collect();
        assert_eq!(v.len(), 4);
        let action = match v[1].cmp(&v[2]) {
            std::cmp::Ordering::Less => 0,
            std::cmp::Ordering::Greater => 1,
            std::cmp::Ordering::Equal => 2,
        };
        assert_eq!(v[3], action);
        assert!(scores
            .insert(v[0] as usize, (v[1], v[2], action as usize))
            .is_none());
    }
    scores
}
fn coordinates(v: &Value) -> ButterflyV3Session {
    ButterflyV3Session {
        carry: serde_json::from_value(v["carry"].clone()).unwrap(),
        shift_hist: serde_json::from_value(v["shift_hist"].clone()).unwrap(),
        tokens_seen: v["tokens_seen"].as_u64().unwrap(),
    }
}
fn state_hash(s: &ButterflyV3Session) -> String {
    let mut h = Sha256::new();
    for x in s.carry.iter().chain(&s.shift_hist).flatten() {
        h.update(x.to_le_bytes());
    }
    h.update(s.tokens_seen.to_le_bytes());
    hex::encode(h.finalize())
}
fn main() {
    let a: Vec<_> = env::args().skip(1).collect();
    assert_eq!(a.len(),11,"MODEL TOKENIZER CASES CUDA OUTPUT_PANEL PANEL BASE ALIGNED_SCORE EXCHANGED_SCORE ALIGNED_PIN EXCHANGED_PIN");
    let bytes = fs::read(&a[0]).unwrap();
    assert_eq!(
        hex::encode(Sha256::digest(&bytes)),
        "16efde01f2ba71e762d9d61da6548265a4e50638bb382b071305c76f4ad72add"
    );
    let model = ButterflyV3Model::from_bytes(&bytes).unwrap();
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&fs::read(&a[1]).unwrap()).unwrap();
    let cases = rows(&Path::new(&a[2]).join("cases.jsonl"));
    let cuda = rows(Path::new(&a[3]));
    let out = Path::new(&a[4]);
    let panel = &a[5];
    let base: usize = a[6].parse().unwrap();
    let aligned = score_file(&a[7]);
    let exchanged = score_file(&a[8]);
    assert_eq!(cases.len(), 2 * cuda.len());
    assert_eq!(aligned.len(), cases.len());
    assert_eq!(exchanged.len(), cases.len());
    let mut grades = Vec::new();
    for (i, r) in cases.iter().enumerate() {
        let id = i + 1;
        let pair = i / 2 + 1;
        let stop = i % 2 == 0;
        assert_eq!(r["id"], id);
        assert_eq!(r["pair"], pair);
        let split = if panel == "natural" {
            r["split"].as_str().unwrap()
        } else {
            panel
        };
        let d = &cuda[pair - 1];
        assert_eq!(d["pair_id"], pair);
        let side = &d[if stop { "a" } else { "b" }];
        let native = &side["native"];
        let prompt = ids(&r["prompt_ids"]);
        let copied = ids(&r["emitted_ids"]);
        let n = copied.len();
        let exp = ids(&r["expected_ids"]);
        assert!(n > 0 && n < exp.len() && exp.len() < 128 && exp.starts_with(&copied));
        assert_eq!(exp[n] == 1, stop);
        assert_eq!(exp.last(), Some(&1));
        assert!(exp[..exp.len() - 1].iter().all(|&v| v > 1 && v < 4096));
        let prefix = [prompt.as_slice(), copied.as_slice()].concat();
        assert_eq!(side["row"]["prefix"], json!(prefix));
        assert_eq!(side["row"]["expected"], json!(&exp[n..]));
        let [start, end]: [usize; 2] = serde_json::from_value(r["source_range"].clone()).unwrap();
        assert_eq!(&prompt[start..end], copied.as_slice());
        let next_src = prompt[end];
        assert!(next_src > 1);
        if !stop {
            assert_eq!(next_src, exp[n]);
        }
        let mut before = coordinates(&native["before"]);
        assert_eq!(before.tokens_seen, prefix.len() as u64 - 1);
        let before_hash = state_hash(&before);
        let replay = model.step(*copied.last().unwrap(), &mut before).unwrap();
        let state = coordinates(&native["after"]);
        let after_hash = state_hash(&state);
        assert_eq!(before.carry, state.carry);
        assert_eq!(before.shift_hist, state.shift_hist);
        assert_eq!(before.tokens_seen, state.tokens_seen);
        assert_eq!(native["first"]["hidden_q15"], json!(replay.hidden_q15));
        assert_eq!(native["first"]["pkm_slots"], json!(replay.pkm_slots));
        assert_eq!(
            native["first"]["coarse_scores"],
            json!(replay.coarse_scores.as_slice())
        );
        assert_eq!(native["first"]["greedy_token"], replay.greedy_token);
        let proposal = replay.greedy_token;
        let mut h = Sha256::new();
        for word in &state.carry[5] {
            h.update(word.to_le_bytes());
        }
        let feature_hash = hex::encode(h.finalize());
        let rival = r["wrong_occurrence"]["absolute_index"]
            .as_u64()
            .map(|x| x as usize);
        if let Some(j) = rival {
            assert_ne!(j, end);
            assert_eq!(prompt[j], next_src);
        }
        let mut modes = vec!["native", "aligned", "disabled"];
        if panel == "natural" && split != "train" {
            modes.push("exchanged");
        }
        if panel == "natural" && rival.is_some() {
            modes.push("wrong");
        }
        for mode in modes {
            let rowdir = out.join(mode).join(format!("{id:04}"));
            let trace = object(&rowdir.join("trace.json"));
            let actual = ids(&trace["emitted"]);
            assert!(actual.len() > n && actual.starts_with(&copied) && actual.len() <= 128);
            let source = &trace["source_action"];
            assert_eq!(trace["prefix"], r["prompt_ids"]);
            assert_eq!(source["source_tokens_absolute"], r["source_range"]);
            assert_eq!(source["raw_bytes"], r["raw_bytes"]);
            assert_eq!(source["route"], "direct");
            assert!(source["reason"].is_null());
            assert_eq!(source["source_ids"], r["emitted_ids"]);
            assert_eq!(source["committed_ids"], r["emitted_ids"]);
            assert_eq!(source["release_position"], prefix.len());
            assert_eq!(source["native_release_id"], proposal);
            assert_eq!(source["feedback_count"], n);
            assert_eq!(source["state_before_release_feedback_sha256"], before_hash);
            assert_eq!(source["state_after_sha256"], after_hash);
            let mut emitted = proposal;
            let mut effective = "native";
            let mut elected = None;
            let mut authenticated = false;
            if mode == "native" {
                assert!(trace["release_action"].is_null());
            } else {
                let intervention = &trace["release_action"];
                let decision = &intervention["decision"];
                let (de, da, act) = (if mode == "exchanged" {
                    &exchanged
                } else {
                    &aligned
                })[&(base + id)];
                assert_eq!(
                    intervention["head_sha256"],
                    a[if mode == "exchanged" { 10 } else { 9 }]
                );
                assert_eq!(decision["eos_distance"], de);
                assert_eq!(decision["advance_distance"], da);
                assert_eq!(decision["carry_i32le_sha256"], feature_hash);
                assert_eq!(decision["position"], prefix.len());
                assert_eq!(decision["native_id"], proposal);
                let name = ["eos", "advance", "abstain"][act];
                elected = Some(name);
                let claim = match mode {
                    "disabled" => None,
                    "wrong" => rival,
                    _ => Some(end),
                };
                authenticated = claim == Some(end);
                assert_eq!(decision["elected_action"], name);
                assert_eq!(decision["source_authenticated"], authenticated);
                assert_eq!(decision["claimed_source_index"], json!(claim));
                assert_eq!(decision["authorized_source_index"], end);
                if act == 0 {
                    effective = "eos";
                    emitted = 1;
                } else if act == 1 && authenticated {
                    effective = "advance";
                    emitted = next_src;
                }
                assert_eq!(decision["effective_action"], effective);
                assert_eq!(
                    decision["committed_id"],
                    json!((emitted != 0).then_some(emitted))
                );
                assert_eq!(
                    decision["advance_feedback"],
                    effective == "advance" && n + 1 < 128
                );
            }
            let mut session = state.clone();
            let mut predicted = copied.clone();
            let cause = loop {
                predicted.push(emitted);
                if emitted == 1 {
                    break "eos";
                }
                if emitted == 0 {
                    break "invalid_bos";
                }
                if predicted.len() == 128 {
                    break "cap";
                }
                emitted = model.step(emitted, &mut session).unwrap().greedy_token;
            };
            assert_eq!(predicted, actual);
            assert_eq!(trace["stop"], cause);
            assert_eq!(
                fs::read_to_string(rowdir.join("stderr")).unwrap().trim(),
                format!("stop={cause}")
            );
            assert_eq!(
                fs::read_to_string(rowdir.join("status")).unwrap().trim(),
                if cause == "invalid_bos" { "1" } else { "0" }
            );
            let content = if cause == "cap" {
                &actual[..]
            } else {
                &actual[..actual.len() - 1]
            };
            let stdout =
                tok.decode_bytes(&content.iter().copied().map(u32::from).collect::<Vec<_>>());
            assert_eq!(fs::read(rowdir.join("response.bytes")).unwrap(), stdout);
            let offset = (0..actual.len().max(exp.len())).find(|&j| actual.get(j) != exp.get(j));
            grades.push(json!({"id":id,"pair":pair,"panel":panel,"partition":split,"condition":r["condition"],"arm":mode,
              "elected":elected,"effective":effective,"authenticated":authenticated,"successor":next_src,"source_end":end,
              "native":proposal,"emitted":actual[n],"expected":exp[n],"first_correct":actual[n]==exp[n],"exact":cause=="eos" && actual==exp,
              "first_wrong":offset.map(|j|json!({"offset":j,"actual":actual.get(j),"expected":exp.get(j)})),"release_offset":n,"stop":cause}));
        }
    }
    println!("{}", serde_json::to_string(&grades).unwrap());
}
