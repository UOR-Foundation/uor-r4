//! AR026 original frozen native Q64 integer local predictive-latent feasibility.
//! This trains only a standalone 128-parameter integer predictive head, not
//! original ButterflyV4Model, JEPA integration, actor/source oracle or serving.
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{env, fs};
const MODEL: &str = "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e";
const TOK: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const COMP: &str = "bd29cdc9260d27fd6fa6b9dfdf950f19d1e22316a1f0e1c2a372b0e4f2391ff8";
const DATA: &str = "dc7a0698bc20c40c627f9937a92ef42204d366cb27b6ff0b65f27b8fb6ad054a";
const H: [usize; 3] = [1, 2, 4];
const DIM: usize = 64;
const EPOCHS: usize = 8;
fn sha(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn weights_hash(v: &[i32; 128]) -> String {
    sha(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>())
}
fn compress(x: i32) -> i32 {
    (x / 512).clamp(-4096, 4096)
}
fn predict(w: &[i32; 128], x: &[i32; DIM]) -> [i32; DIM] {
    let mut out = [0i32; DIM];
    for d in 0..DIM {
        out[d] = ((i64::from(w[d]) * i64::from(x[(d + DIM - 1) % DIM])) / 256
            + i64::from(w[64 + d]))
        .clamp(-4096, 4096) as i32;
    }
    out
}
fn initial() -> [i32; 128] {
    let mut w = [0i32; 128];
    for d in 0..DIM {
        w[d] = 256;
    }
    w
}
#[derive(Clone)]
struct Row {
    article: usize,
    panel: String,
    reverse: bool,
    swap: bool,
    side: usize,
    target: u16,
    greedy: u16,
    q: Vec<[i32; DIM]>,
}
fn decode(raw: &str) -> Vec<Row> {
    let mut all = Vec::new();
    for line in raw.lines() {
        let item: Value = serde_json::from_str(line).unwrap();
        if item["stage"] != "state" {
            continue;
        }
        let q = item["q_trace"]
            .as_array()
            .unwrap()
            .iter()
            .map(|a| {
                let values = a.as_array().unwrap();
                assert_eq!(values.len(), DIM);
                let mut out = [0i32; DIM];
                for (i, v) in values.iter().enumerate() {
                    out[i] = compress(v.as_i64().unwrap().try_into().unwrap());
                }
                out
            })
            .collect::<Vec<_>>();
        assert!(q.len() > 4 && q.len() < 64);
        all.push(Row {
            article: item["article"].as_u64().unwrap() as usize,
            panel: item["panel"].as_str().unwrap().to_string(),
            reverse: item["reverse"].as_bool().unwrap(),
            swap: item["swap"].as_bool().unwrap(),
            side: item["side"].as_u64().unwrap() as usize,
            target: item["target"].as_u64().unwrap() as u16,
            greedy: item["greedy"].as_u64().unwrap() as u16,
            q,
        });
    }
    all
}
fn loss(p: &[i32; DIM], y: &[i32; DIM]) -> u64 {
    p.iter()
        .zip(y)
        .map(|(&a, &b)| u64::from(a.abs_diff(b)))
        .sum()
}
fn train_predictor(w: &mut [i32; 128], rows: &[&Row], wrong: bool) -> (u64, u64, u64) {
    let mut losses = 0u64;
    let mut updates = 0u64;
    let mut pairs = 0u64;
    for _ in 0..EPOCHS {
        for row in rows {
            for &h in &H {
                for t in 0..row.q.len() - h {
                    let x = &row.q[t];
                    let target = if wrong {
                        &row.q[(t + h + 7) % row.q.len()]
                    } else {
                        &row.q[t + h]
                    };
                    let y = predict(w, x);
                    losses += loss(&y, target);
                    pairs += 1;
                    for d in 0..DIM {
                        let err = target[d] - y[d];
                        if err.abs() <= 32 {
                            continue;
                        }
                        let s = err.signum();
                        let input = x[(d + DIM - 1) % DIM].signum();
                        w[d] = (w[d] + s * input).clamp(-4096, 4096);
                        w[64 + d] = (w[64 + d] + s).clamp(-4096, 4096);
                        updates += 1;
                    }
                }
            }
        }
    }
    (losses, updates, pairs)
}
fn evaluate(arm: &str, w: &[i32; 128], rows: &[&Row]) -> Vec<Value> {
    let mut out = Vec::new();
    for &h in &H {
        let mut n = 0u64;
        let mut sum = 0u64;
        let mut actual = [0i128; DIM];
        let mut squared = [0i128; DIM];
        let mut pred = [0i128; DIM];
        let mut pred2 = [0i128; DIM];
        for row in rows {
            for t in 0..row.q.len() - h {
                let truth = &row.q[t + h];
                let guess = if arm == "zero" {
                    [0i32; DIM]
                } else {
                    predict(w, &row.q[t])
                };
                sum += loss(&guess, truth);
                n += 1;
                for d in 0..DIM {
                    let y = i128::from(truth[d]);
                    let p = i128::from(guess[d]);
                    actual[d] += y;
                    squared[d] += y * y;
                    pred[d] += p;
                    pred2[d] += p * p;
                }
            }
        }
        let mut retained = 0usize;
        let mut collapse = 0usize;
        for d in 0..DIM {
            let original = (squared[d] * i128::from(n)) - actual[d] * actual[d];
            let learned = (pred2[d] * i128::from(n)) - pred[d] * pred[d];
            if original <= 0 {
                continue;
            }
            if learned * 4 >= original {
                retained += 1;
            }
            if learned == 0 {
                collapse += 1;
            }
        }
        out.push(json!({"stage":"strict_metric","arm":arm,"horizon":h,
   "pairs":n,"total_L1":sum,"mean_L1_x_1000":1000*sum/n,
   "var_retained_25pct_dimensions":retained,
   "constant_dimensions":collapse}));
    }
    out
}
fn emit(x: Value) {
    println!("{x}");
}
fn main() {
    let a = env::args().collect::<Vec<_>>();
    assert_eq!(
        a.len(),
        4,
        "raw decompressed original state receipt; frozen checkpoint; tokenizer"
    );
    let raw = fs::read_to_string(&a[1]).unwrap();
    let modelbytes = fs::read(&a[2]).unwrap();
    let tokbytes = fs::read(&a[3]).unwrap();
    assert_eq!(sha(&modelbytes), MODEL);
    assert_eq!(sha(&tokbytes), TOK);
    let initial: Value = serde_json::from_str(raw.lines().next().unwrap()).unwrap();
    assert_eq!(initial["model_sha256"], MODEL);
    assert_eq!(initial["tokenizer_sha256"], TOK);
    assert_eq!(initial["data_sha256"], DATA);
    let rows = decode(&raw);
    assert_eq!(rows.len(), 192);
    let train = rows.iter().filter(|r| r.article < 2).collect::<Vec<_>>();
    let strict = rows.iter().filter(|r| r.article >= 2).collect::<Vec<_>>();
    assert_eq!(train.len(), 96);
    assert_eq!(strict.len(), 96);
    assert_eq!(rows.iter().map(|r| r.q.len()).sum::<usize>(), 8208);
    emit(
        json!({"stage":"seal","schema":"ar026/native-integer-latent-predictor/1",
  "source_original_state_decompressed_sha256":sha(raw.as_bytes()),
  "original_checkpoint_sha256":MODEL,"tokenizer_sha256":TOK,
  "source_original_BPE_sha256":DATA,"train_articles":[0,1],"strict_articles":[2,3],
  "train_streams":96,"strict_streams":96,"native_input_steps":8208,
  "dim":DIM,"horizons":H,"epochs":EPOCHS,
  "predictor_parameters":128,"original_forward_weights_frozen":true,
  "no_original_BPTT_claim":true,"S21_TEST_unopened":true,
  "no_gold_source_addresses":true}),
    );
    let mut correct = initial_weights();
    let mut shuffled = initial_weights();
    let (c_loss, c_updates, c_pairs) = train_predictor(&mut correct, &train, false);
    let (s_loss, s_updates, s_pairs) = train_predictor(&mut shuffled, &train, true);
    assert_eq!(c_pairs, s_pairs);
    emit(
        json!({"stage":"training_seal","arm":"correct","train_total_L1":c_loss,
  "train_updates":c_updates,"train_pairs":c_pairs,
  "weights_sha256":weights_hash(&correct),"weights":correct.to_vec(),"before_strict":true}),
    );
    emit(
        json!({"stage":"training_seal","arm":"shuffled_target","train_total_L1":s_loss,
  "train_updates":s_updates,"train_pairs":s_pairs,
  "weights_sha256":weights_hash(&shuffled),"weights":shuffled.to_vec(),"before_strict":true}),
    );
    let zero = [0i32; 128];
    let identity = initial_weights();
    let mut metrics = Vec::<Value>::new();
    for (arm, w) in [
        ("zero", &zero),
        ("identity", &identity),
        ("correct", &correct),
        ("shuffled_target", &shuffled),
    ] {
        for metric in evaluate(arm, w, &strict) {
            emit(metric.clone());
            metrics.push(metric);
        }
    }
    let result = |arm: &str, h: usize| {
        metrics
            .iter()
            .find(|v| v["arm"] == arm && v["horizon"] == h)
            .unwrap()
    };
    let mut latent_pass = true;
    for h in H {
        let c = result("correct", h)["total_L1"].as_u64().unwrap();
        let i = result("identity", h)["total_L1"].as_u64().unwrap();
        let s = result("shuffled_target", h)["total_L1"].as_u64().unwrap();
        let variance = result("correct", h)["var_retained_25pct_dimensions"]
            .as_u64()
            .unwrap();
        latent_pass &= c * 100 <= i * 95 && c * 100 <= s * 95 && variance >= 32;
    }
    let mut generated = 0u64;
    let mut reciprocal = 0u64;
    for r in &strict {
        generated += u64::from(r.target == r.greedy);
    }
    for group in strict.chunks_exact(2) {
        if group[0].target == group[0].greedy && group[1].target == group[1].greedy {
            reciprocal += 1;
        }
    }
    let full_pass = latent_pass && generated >= 1 && reciprocal >= 2;
    assert_eq!(sha(&modelbytes), MODEL);
    emit(
        json!({"stage":"summary","latent_feasibility_pass":latent_pass,
  "native_generated_correct_BPE_strict96":generated,
  "native_generated_reciprocal_strict48":reciprocal,
  "full_native_GLM_qualification":full_pass,
  "strict_benchmark_familiar_historical":true,
  "original_model_unchanged":true,"no_checkpoint_promoted":true,
  "S21_TEST_unopened":true}),
    );
}
fn initial_weights() -> [i32; 128] {
    initial()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn int_quant() {
        assert_eq!(compress(-1025), -2);
        assert_eq!(compress(1025), 2);
    }
    #[test]
    fn ring_initial() {
        let w = initial();
        let mut x = [0i32; 64];
        x[63] = 17;
        assert_eq!(predict(&w, &x)[0], 17);
    }
}
