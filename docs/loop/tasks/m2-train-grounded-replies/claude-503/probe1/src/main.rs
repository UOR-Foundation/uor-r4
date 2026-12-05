//! claude-503 probe1: label-given name-end separability probe on frozen trunk frames. Integer only.
//!   probe1 census TRAIN_DIR VAL_DIR   (labels and token ids only: group sizes and stop-and-ask)
//!   probe1 run TRAIN_DIR VAL_DIR CODE_COMMIT TRAIN_MANIFEST VAL_MANIFEST   (prints the result JSON for seeds 1 and 2 and the verdict)
mod data;
mod probe;
mod rng;
mod stats;
use sha2::{Digest, Sha256};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    match a.get(1).map(|s| s.as_str()) {
        Some("census") => {
            let (tr, va) = (data::load(&a[2], false), data::load(&a[3], false));
            println!("{}", serde_json::to_string_pretty(&probe::census(&tr, &va)).unwrap());
        }
        Some("run") => {
            // inputs must be the claude-502 A3 extraction: compare rows and frames hashes with its committed manifests
            let mut inputs = serde_json::Map::new();
            for (dir, man) in [(&a[2], &a[5]), (&a[3], &a[6])] {
                let m: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(man).unwrap()).unwrap();
                for (file, key) in [("rows.jsonl", "rows_sha256"), ("frames.i32le", "frames_sha256")] {
                    let h = format!("{:x}", Sha256::digest(std::fs::read(format!("{}/{}", dir, file)).unwrap()));
                    assert_eq!(m[key].as_str().unwrap(), h, "{}/{} does not match {}", dir, file, man);
                    inputs.insert(format!("{}/{}", dir, file), h.into());
                }
            }
            let (tr, va) = (data::load(&a[2], false), data::load(&a[3], false));
            let cen = probe::census(&tr, &va);
            assert_eq!(cen["stop_and_ask"], false, "census says stop and ask: {}", cen);
            let seeds: Vec<serde_json::Value> = [1u64, 2].iter().map(|&s| probe::run_seed(s, &tr, &va, 4)).collect();
            let v = probe::verdict(&seeds);
            println!("{}", serde_json::to_string_pretty(&serde_json::json!({"unit": "claude-503", "code_commit": a[4], "recipe": {
                "shift": probe::SHIFT, "perceptron_steps": probe::STEPS, "bias_unit": probe::BIAS_UNIT, "knn_refs_per_class": probe::KNN_REF, "knn_k": probe::KNN_K,
                "holdout": "a third (rounded up) of the clause signatures in each stratum, lowest splitmix(sig ^ salt)", "min_group_n": probe::MIN_N}, "inputs_sha256": inputs, "census": cen, "verdict": v, "seeds": seeds})).unwrap());
        }
        _ => eprintln!("usage: probe1 census|run (see the file header)"),
    }
}
