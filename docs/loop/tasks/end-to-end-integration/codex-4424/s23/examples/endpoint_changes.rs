//! Descriptive signed parameter movement on sealed S23 endpoints, without model execution.
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{error::Error, fs, path::Path};
use uor_r4_native_vector::{
    butterfly_rotor::ButterflyLinear, butterfly_rotor_v4::ButterflyV4Model,
};

type Res<T> = Result<T, Box<dyn Error>>;
fn load(path: &Path, sha: &str) -> Res<ButterflyV4Model> {
    let bytes = fs::read(path)?;
    if format!("{:x}", Sha256::digest(&bytes)) != sha {
        return Err("model checksum mismatch".into());
    }
    Ok(ButterflyV4Model::from_bytes(&bytes)?)
}
fn groups(model: &ButterflyV4Model) -> Res<[Vec<i16>; 4]> {
    let kv = model.kv.as_ref().ok_or("missing read")?;
    let projection = |p: &ButterflyLinear| {
        p.b_in
            .shears
            .iter()
            .chain(&p.diag_q12)
            .chain(&p.b_out.shears)
            .copied()
            .collect()
    };
    Ok([
        projection(&kv.wq),
        projection(&kv.wk),
        model
            .layers
            .iter()
            .flat_map(|l| l.shift_mix_q15.iter().copied())
            .collect(),
        model
            .layers
            .iter()
            .flat_map(|l| l.gate_bias_q15.iter().copied())
            .collect(),
    ])
}
fn main() -> Res<()> {
    let args: Vec<_> = std::env::args().collect();
    if args.len() != 4 {
        return Err("usage: endpoint_changes BASE RUN_DIR RECEIPT_SHA".into());
    }
    let dir = Path::new(&args[2]);
    let bytes = fs::read(dir.join("train-receipt.json"))?;
    if format!("{:x}", Sha256::digest(&bytes)) != args[3] {
        return Err("receipt checksum mismatch".into());
    }
    let doc: Value = serde_json::from_slice(&bytes)?;
    let base = "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e";
    if doc["base_sha"] != base {
        return Err("wrong base".into());
    }
    let base = groups(&load(Path::new(&args[1]), base)?)?;
    let entries = doc["models"].as_array().ok_or("missing models")?;
    for seed in [11, 29] {
        for (arm, control) in [
            ("local", "local_exchanged"),
            ("trunk", "trunk_exchanged"),
            ("odd", "local_exchanged"),
            ("zero", "frozen"),
        ] {
            let endpoint = |name: &str| -> Res<[Vec<i16>; 4]> {
                let file = format!("{name}-{seed}.uorbfy04");
                let e = entries
                    .iter()
                    .find(|e| e["arm"] == name && e["seed"] == seed && e["filename"] == file)
                    .ok_or("missing endpoint")?;
                groups(&load(
                    &dir.join(file),
                    e["checkpoint_sha"].as_str().ok_or("missing sha")?,
                )?)
            };
            let active = endpoint(arm)?;
            let swapped = endpoint(control)?;
            for (i, group) in ["wq", "wk", "shift_mix", "gate_bias"]
                .into_iter()
                .enumerate()
            {
                if base[i].len() != active[i].len() || base[i].len() != swapped[i].len() {
                    return Err("native groups have different lengths".into());
                }
                let (mut pos, mut neg, mut gain, mut loss, mut common, mut opposite, mut equal) =
                    (0u64, 0u64, 0i64, 0i64, 0u64, 0u64, 0u64);
                for ((&b, &a), &e) in base[i].iter().zip(&active[i]).zip(&swapped[i]) {
                    let d = i64::from(a) - i64::from(b);
                    let c = i64::from(e) - i64::from(b);
                    pos += u64::from(d > 0);
                    neg += u64::from(d < 0);
                    gain += d.max(0);
                    loss += d.min(0);
                    common += u64::from(d != 0 && c != 0);
                    opposite += u64::from(d != 0 && c != 0 && d.signum() != c.signum());
                    equal += u64::from(d == c && d != 0);
                }
                println!(
                    "{}",
                    json!({"arm":arm,"control":control,"seed":seed,"group":group,"words":base[i].len(),
                    "positive_words":pos,"negative_words":neg,"positive_native_units":gain,"negative_native_units":loss,
                    "jointly_changed_words":common,"jointly_changed_opposite_sign":opposite,"identical_nonzero_delta":equal})
                );
            }
        }
    }
    Ok(())
}
