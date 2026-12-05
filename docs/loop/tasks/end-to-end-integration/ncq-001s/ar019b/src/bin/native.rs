use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{env, fs};
use uor_r4_native_vector::butterfly_rotor_v4::{ButterflyV4Model, ButterflyV4Prepared};
fn sha(x: &[u8]) -> String {
    format!("{:x}", Sha256::digest(x))
}
const MODEL_SHA: &str = "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e";
const MANIFEST_SHA: &str = "5e1cd200e5e1a92d2ac091802cd9959b7dce4d6a9206ab24451e3166d1378b2a";
const PROBES: [usize; 16] = [
    63, 127, 191, 255, 319, 383, 447, 511, 575, 639, 703, 767, 831, 895, 959, 1022,
];
fn main() {
    let a: Vec<String> = env::args().collect();
    assert_eq!(a.len(), 3);
    let frozen_bytes = fs::read(&a[1]).unwrap();
    assert_eq!(sha(&frozen_bytes), MODEL_SHA);
    let manifest_bytes = fs::read(&a[2]).unwrap();
    assert_eq!(sha(&manifest_bytes), MANIFEST_SHA);
    let manifest: Value = serde_json::from_slice(&manifest_bytes).unwrap();
    assert_eq!(manifest["schema"], "ar019b/corpus/1");
    let model = ButterflyV4Model::from_bytes(&frozen_bytes).unwrap();
    assert_eq!(sha(&model.to_bytes()), MODEL_SHA);
    let prepared = ButterflyV4Prepared::from_model(&model).unwrap();
    println!(
        "{}",
        json!({"stage":"seal","model_sha256":MODEL_SHA,"manifest_sha256":MANIFEST_SHA,"loss_sample_positions":PROBES,"no_training":true,"s21_sealed":true})
    );
    let mut streams = 0;
    let mut steps = 0;
    for doc in manifest["documents"].as_array().unwrap() {
        if doc["eligible"] != true {
            assert_eq!(doc["variants"].as_array().unwrap().len(), 0);
            continue;
        }
        let book = doc["book"].as_u64().unwrap();
        for v in doc["variants"].as_array().unwrap() {
            let condition = v["condition"].as_str().unwrap();
            let tokens = v["tokens"]
                .as_array()
                .unwrap()
                .iter()
                .map(|x| x.as_u64().unwrap() as u16)
                .collect::<Vec<_>>();
            assert_eq!(tokens.len(), 1024);
            let mut slow = model.new_session();
            let mut fast = prepared.new_session();
            let mut previous: Option<Vec<i32>> = None;
            let mut correct = 0;
            let mut losses = 0u64;
            for (pos, &token) in tokens.iter().enumerate() {
                let target = tokens.get(pos + 1).copied();
                let sample = PROBES.contains(&pos);
                let probe = if sample {
                    let mut check = slow.clone();
                    Some(
                        model
                            .research_native_target_loss_probe(token, target.unwrap(), &mut check)
                            .unwrap(),
                    )
                } else {
                    None
                };
                let out = model.step(token, &mut slow).unwrap();
                let greedy = prepared.step_greedy(token, &mut fast).unwrap();
                assert_eq!(out.greedy_token, greedy);
                assert_eq!(out.hidden_coarse_q15, fast.last_hidden_coarse_q15());
                assert_eq!(out.hidden_fine_q15, fast.last_hidden_fine_q15());
                assert_eq!(slow.carry, fast.carry);
                assert_eq!(slow.kv_mem, fast.kv_mem);
                let last = fast.kv_last.as_ref().expect("KV prepared read");
                let q = last.q_out[..64].to_vec();
                let k = last.c_out[..64].to_vec();
                let committed = slow.kv_mem.keys.last().map(|v| v.to_vec());
                assert_eq!(committed, previous);
                assert_eq!(slow.kv_mem.keys.len(), pos);
                previous = Some(k.clone());
                let ok = target.is_some_and(|t| t == greedy);
                if ok {
                    correct += 1;
                };
                if let Some(ref p) = probe {
                    losses = losses.saturating_add(p.loss);
                }
                println!(
                    "{}",
                    json!({"stage":"state","book":book,"condition":condition,"pos":pos,"token":token,"next":target,"greedy":greedy,"correct":ok,"q64":q,"k64":k,"coarse_hidden":out.hidden_coarse_q15,"fine_hidden":out.hidden_fine_q15,"sampled_loss":probe.as_ref().map(|p|p.loss),"sampled_coarse_loss":probe.as_ref().map(|p|p.coarse_loss),"sampled_fine_loss":probe.as_ref().map(|p|p.fine_loss),"parity":true})
                );
            }
            println!(
                "{}",
                json!({"stage":"stream","book":book,"condition":condition,"correct":correct,"loss_sample_sum":losses,"rows":1024})
            );
            eprintln!("STREAM {book} {condition} correct={correct} loss_sample_sum={losses}");
            streams += 1;
            steps += 1024;
        }
    }
    assert_eq!(streams, 15);
    assert_eq!(steps, 15360);
    assert_eq!(sha(&model.to_bytes()), MODEL_SHA);
    println!(
        "{}",
        json!({"stage":"summary","streams":streams,"steps":steps,"no_training":true,"s21_sealed":true})
    );
}
