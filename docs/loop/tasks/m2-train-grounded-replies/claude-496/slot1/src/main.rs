//! claude-496 slot1: bet 4 Step 1a scorer. Integer arithmetic only.
//! slot1 gen-a1 <outdir> <seed>            writes a1-train.jsonl, a1-val.jsonl, a1-identity.sha256
//! slot1 train <seed> <train_dir> <val_dir> <outdir>   trains, freezes tau, writes frozen.json
//! slot1 score <outdir> <frames_dir> <label>           scores extractor output with the frozen model
mod data;
mod gen;
mod model;
mod stats;
use model::Params;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs;

#[derive(Serialize, Deserialize)]
struct Frozen {
    seed: u64,
    params: Params,
    params_sha256: String,
}
fn phash(p: &Params) -> String {
    format!("{:x}", Sha256::digest(serde_json::to_vec(p).unwrap()))
}
fn write_jsonl(path: &str, v: &[serde_json::Value]) {
    let s: String = v.iter().map(|x| serde_json::to_string(x).unwrap() + "\n").collect();
    fs::write(path, s).unwrap();
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    match a.get(1).map(|s| s.as_str()) {
        Some("gen-a1") => {
            let seed: u64 = a[3].parse().unwrap();
            fs::create_dir_all(&a[2]).unwrap();
            let bases_t: usize = std::env::var("A1_TRAIN_BASES").ok().and_then(|v| v.parse().ok()).unwrap_or(4000);
            let bases_v: usize = std::env::var("A1_VAL_BASES").ok().and_then(|v| v.parse().ok()).unwrap_or(600);
            write_jsonl(&format!("{}/a1-train.jsonl", a[2]), &gen::gen(seed, false, bases_t));
            write_jsonl(&format!("{}/a1-val.jsonl", a[2]), &gen::gen(seed, true, bases_v));
            fs::write(format!("{}/a1-identity.sha256", a[2]), gen::identity_hash() + "\n").unwrap();
            println!("identity sha256 {}", gen::identity_hash());
        }
        Some("train") => {
            let seed: u64 = a[2].parse().unwrap();
            let tr = data::load(&a[3]);
            let vl = data::load(&a[4]);
            let p = model::train(seed, &tr, &vl);
            fs::create_dir_all(&a[5]).unwrap();
            let fr = Frozen { seed, params_sha256: phash(&p), params: p };
            fs::write(format!("{}/frozen.json", a[5]), serde_json::to_string_pretty(&fr).unwrap()).unwrap();
            let init0 = model::init(seed, &tr);
            let rep = stats::report(&fr.params, &vl, &init0, "A1-val (not a gate)");
            fs::write(format!("{}/report-a1-val.json", a[5]), serde_json::to_string_pretty(&rep).unwrap()).unwrap();
            let sub: Vec<data::Item> = tr.iter().take(1500).cloned().collect();
            let rep_t = stats::report(&fr.params, &sub, &init0, "A1-train first 1500 rows (diagnostic)");
            fs::write(format!("{}/report-a1-trainsub.json", a[5]), serde_json::to_string_pretty(&rep_t).unwrap()).unwrap();
            println!("{}", serde_json::to_string_pretty(&rep).unwrap());
        }
        Some("score") => {
            let fr: Frozen = serde_json::from_str(&fs::read_to_string(format!("{}/frozen.json", a[2])).unwrap()).unwrap();
            assert_eq!(fr.params_sha256, phash(&fr.params), "frozen params changed");
            let items = data::load(&a[3]);
            // R3 baseline: untrained masks at this seed, mu and c from the frozen file (no panel statistics)
            let mut init0 = model::init(fr.seed, &[]) ;
            init0.mu = fr.params.mu.clone();
            init0.c = fr.params.c;
            let rep = stats::report(&fr.params, &items, &init0, &a[4]);
            println!("{}", serde_json::to_string_pretty(&rep).unwrap());
            if let Ok(f) = std::env::var("SLOT1_SUBSET_IDS") {
                let keep: std::collections::HashSet<String> = fs::read_to_string(f).unwrap().lines().map(|l| l.to_string()).collect();
                let sub: Vec<data::Item> = items.iter().filter(|i| keep.contains(&i.id)).cloned().collect();
                let rep2 = stats::report(&fr.params, &sub, &init0, &format!("{} (subset disjoint from A1 TRAIN identities)", a[4]));
                println!("{}", serde_json::to_string_pretty(&rep2).unwrap());
            }
        }
        _ => eprintln!("usage: slot1 gen-a1 <out> <seed> | train <seed> <train_dir> <val_dir> <out> | score <out> <frames_dir> <label>"),
    }
}
