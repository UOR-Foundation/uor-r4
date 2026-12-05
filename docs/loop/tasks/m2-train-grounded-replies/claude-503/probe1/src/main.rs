//! claude-503 probe1: label-given name-end separability probe on frozen trunk frames. Integer only.
//!   probe1 run TRAIN_DIR VAL_DIR CODE_COMMIT   (extractor output dirs; prints the result JSON for seeds 1 and 2 and the verdict)
mod data;
mod probe;
mod rng;
mod stats;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    match a.get(1).map(|s| s.as_str()) {
        Some("run") => {
            let (tr, va) = (data::load(&a[2], false), data::load(&a[3], false));
            let seeds: Vec<serde_json::Value> = [1u64, 2].iter().map(|&s| probe::run_seed(s, &tr, &va, 4)).collect();
            let v = probe::verdict(&seeds);
            println!("{}", serde_json::to_string_pretty(&serde_json::json!({"unit": "claude-503", "code_commit": a[4], "recipe": {
                "shift": probe::SHIFT, "perceptron_steps": probe::STEPS, "bias_unit": probe::BIAS_UNIT, "knn_refs_per_class": probe::KNN_REF, "knn_k": probe::KNN_K,
                "holdout": "clause signature, splitmix(sig ^ salt) % 3 == 0"}, "verdict": v, "seeds": seeds})).unwrap());
        }
        _ => eprintln!("usage: probe1 run TRAIN_DIR VAL_DIR CODE_COMMIT"),
    }
}
