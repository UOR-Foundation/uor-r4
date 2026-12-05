//! claude-495 slot0: bet 4 Step 0. Integer only: no floats, no softmax, no matmul.
//! `slot0 train <seed> <outdir>` trains, freezes tau, writes frozen.json and an A-heldout report.
//! `slot0 score-b <outdir> <panel.jsonl>...` scores a sealed panel with the frozen model.
mod gen;
mod model;
mod stats;
mod train;

use model::*;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Serialize, Deserialize, Clone)]
pub struct Frozen {
    pub seed: u64,
    pub params: Params,
    pub tau: i32,
    pub params_sha256: String,
}

pub fn params_hash(p: &Params) -> String {
    let b = serde_json::to_vec(p).unwrap();
    let mut h = Sha256::new();
    h.update(&b);
    h.finish_hex()
}

trait Hex {
    fn finish_hex(self) -> String;
}
impl Hex for Sha256 {
    fn finish_hex(self) -> String {
        self.finalize().iter().map(|b| format!("{:02x}", b)).collect()
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    match a.get(1).map(|s| s.as_str()) {
        Some("train") => {
            let seed: u64 = a[2].parse().unwrap();
            let out = &a[3];
            std::fs::create_dir_all(out).unwrap();
            let fr = train::train(seed);
            std::fs::write(format!("{}/frozen.json", out), serde_json::to_string_pretty(&fr).unwrap()).unwrap();
            let rep = stats::report_a(&fr);
            std::fs::write(format!("{}/report-a-heldout.json", out), serde_json::to_string_pretty(&rep).unwrap()).unwrap();
            println!("{}", serde_json::to_string_pretty(&rep).unwrap());
        }
        Some("score-b") => {
            let dir = &a[2];
            let fr: Frozen = serde_json::from_str(&std::fs::read_to_string(format!("{}/frozen.json", dir)).unwrap()).unwrap();
            assert_eq!(fr.params_sha256, params_hash(&fr.params), "frozen params changed");
            let mut els = Vec::new();
            for f in &a[3..] {
                for l in std::fs::read_to_string(f).unwrap().lines().filter(|l| !l.trim().is_empty()) {
                    els.push(gen::from_panel_line(l));
                }
            }
            let rep = stats::report(&fr, &els, "B");
            println!("{}", serde_json::to_string_pretty(&rep).unwrap());
        }
        _ => eprintln!("usage: slot0 train <seed> <outdir> | score-b <outdir> <panel.jsonl>..."),
    }
}
