//! AR026 original frozen native Q64 integer local predictive-latent feasibility.
//! This trains only a standalone 128-parameter integer predictive head, not
//! original ButterflyV4Model, JEPA integration, actor/source oracle or serving.
mod anti;
mod contrast;
mod experiment;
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
    experiment::run();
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
