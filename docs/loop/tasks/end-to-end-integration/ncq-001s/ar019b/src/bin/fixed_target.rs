use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{env, fs};
use uor_r4_native_vector::butterfly_rotor_v4::{ButterflyV4Model, ButterflyV4Prepared};
const MODEL_SHA: &str = "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e";
const MANIFEST_SHA: &str = "5e1cd200e5e1a92d2ac091802cd9959b7dce4d6a9206ab24451e3166d1378b2a";
const POS: [usize; 5] = [511, 639, 767, 895, 1022];
fn sha(x: &[u8]) -> String {
    format!("{:x}", Sha256::digest(x))
}
fn bytes(x: &[u16]) -> Vec<u8> {
    x.iter().flat_map(|n| n.to_le_bytes()).collect()
}
fn reverse_groups(x: &[u16], cuts: Vec<usize>) -> Vec<u16> {
    let mut cuts = cuts;
    cuts.sort_unstable();
    cuts.dedup();
    let mut ends = vec![0];
    ends.extend(cuts);
    ends.push(x.len());
    let mut groups = ends.windows(2).map(|w| (w[0], w[1])).collect::<Vec<_>>();
    let n = groups.len() - 1;
    groups[..n].reverse();
    groups
        .into_iter()
        .flat_map(|(l, r)| x[l..r].iter().copied())
        .collect()
}
fn perturb(orig: &[u16], cuts: &[usize], p: usize, mode: &str, book: u64) -> Vec<u16> {
    let split = orig.len() - 64;
    let mut far = orig[..split].to_vec();
    match mode {
        "ordered" => {}
        "block32_reversed" => {
            let n = split / 32;
            let prefix = far[..n * 32]
                .chunks_exact(32)
                .map(|c| c.to_vec())
                .rev()
                .flatten()
                .collect::<Vec<_>>();
            far[..n * 32].copy_from_slice(&prefix);
        }
        "paragraph_reversed" | "sentence_reversed" => {
            let c = cuts
                .iter()
                .copied()
                .filter(|&c| c < split && c > 0)
                .collect();
            far = reverse_groups(&far, c);
        }
        "token_shuffled" => {
            let mut seed = 19020019 + book * 100 + p as u64;
            for i in (1..far.len()).rev() {
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                far.swap(i, (seed % (i as u64 + 1)) as usize);
            }
        }
        _ => panic!("invalid mode"),
    }
    far.extend_from_slice(&orig[split..]);
    assert_eq!(far.len(), orig.len());
    assert_eq!(&far[split..], &orig[split..]);
    let (mut a, mut b) = (far.clone(), orig.to_vec());
    a.sort_unstable();
    b.sort_unstable();
    assert_eq!(a, b);
    far
}
fn main() {
    let a: Vec<String> = env::args().collect();
    assert_eq!(a.len(), 3);
    let input = fs::read(&a[1]).unwrap();
    assert_eq!(sha(&input), MODEL_SHA);
    let source = fs::read(&a[2]).unwrap();
    assert_eq!(sha(&source), MANIFEST_SHA);
    let manifest: Value = serde_json::from_slice(&source).unwrap();
    let model = ButterflyV4Model::from_bytes(&input).unwrap();
    let prepared = ButterflyV4Prepared::from_model(&model).unwrap();
    println!(
        "{}",
        json!({"stage":"seal","model_sha256":MODEL_SHA,"manifest_sha256":MANIFEST_SHA,"positions":POS,"last_n_fixed":64,"no_training":true,"s21_sealed":true})
    );
    let mut runs = 0;
    let mut steps = 0;
    for doc in manifest["documents"].as_array().unwrap() {
        if doc["eligible"] != true {
            continue;
        }
        let book = doc["book"].as_u64().unwrap();
        let ordered = &doc["variants"].as_array().unwrap()[0];
        assert_eq!(ordered["condition"], "ordered");
        let original = ordered["tokens"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_u64().unwrap() as u16)
            .collect::<Vec<_>>();
        assert_eq!(original.len(), 1024);
        let paragraph = doc["paragraph_cuts"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v[1].as_u64().unwrap() as usize)
            .collect::<Vec<_>>();
        let sentence = doc["sentence_cuts"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v[1].as_u64().unwrap() as usize)
            .collect::<Vec<_>>();
        for p in POS {
            let target = original[p + 1];
            let orig = &original[..=p];
            for mode in [
                "ordered",
                "block32_reversed",
                "paragraph_reversed",
                "sentence_reversed",
                "token_shuffled",
            ] {
                let cuts = if mode == "paragraph_reversed" {
                    &paragraph
                } else {
                    &sentence
                };
                let tokens = perturb(orig, cuts, p, mode, book);
                let mut slow = model.new_session();
                let mut fast = prepared.new_session();
                let mut previous: Option<Vec<i32>> = None;
                for (i, &t) in tokens.iter().enumerate() {
                    if i == p {
                        let mut scratch = slow.clone();
                        let probe = model
                            .research_native_target_loss_probe(t, target, &mut scratch)
                            .unwrap();
                        let out = model.step(t, &mut slow).unwrap();
                        let greedy = prepared.step_greedy(t, &mut fast).unwrap();
                        assert_eq!(out.greedy_token, greedy);
                        assert_eq!(out.hidden_coarse_q15, fast.last_hidden_coarse_q15());
                        assert_eq!(out.hidden_fine_q15, fast.last_hidden_fine_q15());
                        assert_eq!(slow.carry, fast.carry);
                        assert_eq!(slow.kv_mem, fast.kv_mem);
                        let last = fast.kv_last.as_ref().unwrap();
                        let committed = slow.kv_mem.keys.last().map(|v| v.to_vec());
                        assert_eq!(committed, previous);
                        assert_eq!(slow.kv_mem.keys.len(), i);
                        println!(
                            "{}",
                            json!({"stage":"target","book":book,"position":p,"condition":mode,"target":target,"greedy":greedy,"correct":greedy==target,"loss":probe.loss,"coarse_loss":probe.coarse_loss,"fine_loss":probe.fine_loss,"q64":&last.q_out[..64],"k64":&last.c_out[..64],"coarse_hidden":out.hidden_coarse_q15,"fine_hidden":out.hidden_fine_q15,"prefix_sha256":sha(&bytes(&tokens)),"original_prefix_sha256":sha(&bytes(orig)),"fixed_tail_sha256":sha(&bytes(&orig[orig.len()-64..])),"original_prefix_len":p+1,"parity":true})
                        );
                    } else {
                        let out = model.step(t, &mut slow).unwrap();
                        let greedy = prepared.step_greedy(t, &mut fast).unwrap();
                        assert_eq!(out.greedy_token, greedy);
                        assert_eq!(out.hidden_coarse_q15, fast.last_hidden_coarse_q15());
                        assert_eq!(out.hidden_fine_q15, fast.last_hidden_fine_q15());
                        assert_eq!(slow.carry, fast.carry);
                        assert_eq!(slow.kv_mem, fast.kv_mem);
                        let last = fast.kv_last.as_ref().unwrap();
                        let committed = slow.kv_mem.keys.last().map(|v| v.to_vec());
                        assert_eq!(committed, previous);
                        assert_eq!(slow.kv_mem.keys.len(), i);
                        previous = Some(last.c_out[..64].to_vec());
                    }
                }
                runs += 1;
                steps += p + 1;
            }
        }
    }
    assert_eq!(runs, 75);
    assert_eq!(sha(&model.to_bytes()), MODEL_SHA);
    println!(
        "{}",
        json!({"stage":"summary","runs":runs,"steps":steps,"no_training":true,"s21_sealed":true})
    );
}
