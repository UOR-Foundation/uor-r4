//! claude-504 slot4 (punctuation-anchored read; from claude-502 slot3). USAGE:
//!   slot4 gen joined SEED BASES                 reported-only joined/unclosed wordings (3 families x BASES x 2 twins)
//!   slot4 probe SEED PARAMS TRAIN_DIR VAL_DIR   reported-only per-coordinate distance probe at the anchors
//!   slot4 joined PARAMS ITEMS_DIR               reported-only read on the joined wordings, by family
//!   slot4 gen <train|val> SEED BASES            items.jsonl to stdout, sha256 to stderr
//!   slot4 train SEED TRAIN_DIR VAL_DIR OUT_DIR CODE_COMMIT  registered recipe (TrainCfg::default()); writes params.json, train.log, frozen.json
//!   slot4 score SEED PARAMS ITEMS_DIR TRAIN_DIR rows, controls and gates on one item set
//!   slot4 strict PARAMS ITEMS_DIR               strict-panel slot-correct count over surviving rows
mod data;
mod gen;
mod model;
mod rng;
mod score;
mod stats;
use sha2::{Digest, Sha256};
use std::io::Write;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    match a.get(1).map(String::as_str) {
        Some("gen") => {
            let items = if a[2] == "joined" { gen::gen_joined(a[3].parse().unwrap(), a[4].parse().unwrap()) } else { gen::gen(a[3].parse().unwrap(), a[2] == "val", a[4].parse().unwrap()) };
            let b = gen::to_jsonl(&items);
            eprintln!("sha256 {:x} items {} identities {}", Sha256::digest(&b), items.len(), gen::identity_hash());
            std::io::stdout().write_all(&b).unwrap();
        }
        Some("train") => {
            let seed: u64 = a[2].parse().unwrap();
            let (tr, va) = (data::load(&a[3], false), data::load(&a[4], false));
            let out = &a[5];
            std::fs::create_dir_all(out).unwrap();
            let mut log = std::fs::File::create(format!("{}/train.log", out)).unwrap();
            let cfg = model::TrainCfg::default();
            let (mut p, last) = model::train2(seed, &tr, &va, &cfg, &mut |s| {
                writeln!(log, "{}", s).unwrap();
            });
            p.tau = model::choose_tau(&p, &tr);
            let rate = |q: &model::Params, it: &[data::Item]| it.iter().filter(|i| i.lab.real).filter(|i| model::correct(&model::predict(q, &i.obs), model::gold_of(&i.lab))).count();
            let nreal = |it: &[data::Item]| it.iter().filter(|i| i.lab.real).count();
            let (kt, kv, nt, nv) = (rate(&p, &tr), rate(&p, &va), nreal(&tr), nreal(&va));
            let nrej = va.iter().filter(|i| !i.lab.real).filter(|i| model::predict(&p, &i.obs).rejected).count();
            let pj = serde_json::to_string(&p).unwrap();
            let res = serde_json::json!({"seed": seed, "code_commit": a[6], "recipe": cfg, "selection": "A3 validation slot-correct, rejection off, at sweeps divisible by 25, ties to the earlier state", "margins": "b,c,d,e = 2c", "tau": p.tau, "c": p.c,
                "mu_sha256": format!("{:x}", Sha256::digest(serde_json::to_string(&p.mu).unwrap().as_bytes())),
                "params_sha256": format!("{:x}", Sha256::digest(pj.as_bytes())),
                "train_slot_correct_with_tau": [kt, nt], "val_slot_correct_with_tau": [kv, nv],
                "train_slot_correct_rejection_off": model::acc(&p, &tr).0, "val_slot_correct_rejection_off": model::acc(&p, &va).0,
                "val_nosrc_rejected": [nrej, va.iter().filter(|i| !i.lab.real).count()],
                "preread_gate_80": kt * 100 >= nt * 80 && kv * 100 >= nv * 80,
                "diag_selected_val": model::diag(&p, &va), "diag_last_val": model::diag(&last, &va)});
            std::fs::write(format!("{}/params.json", out), pj).unwrap();
            std::fs::write(format!("{}/frozen.json", out), serde_json::to_string_pretty(&res).unwrap()).unwrap();
            println!("{}", serde_json::to_string_pretty(&res).unwrap());
        }
        Some("score") => {
            let seed: u64 = a[2].parse().unwrap();
            let p: model::Params = serde_json::from_str(&std::fs::read_to_string(&a[3]).unwrap()).unwrap();
            let (it, st, tr) = (data::load(&a[4], false), data::load(&a[4], true), data::load(&a[5], false));
            println!("{}", serde_json::to_string_pretty(&score::score(&p, seed, &it, &st, &tr)).unwrap());
        }
        Some("strict") => {
            let p: model::Params = serde_json::from_str(&std::fs::read_to_string(&a[2]).unwrap()).unwrap();
            println!("{}", serde_json::to_string_pretty(&score::strict(&p, &data::load(&a[3], false))).unwrap());
        }
        Some("breakdown") => {
            let p: model::Params = serde_json::from_str(&std::fs::read_to_string(&a[2]).unwrap()).unwrap();
            println!("{}", serde_json::to_string_pretty(&model::breakdown(&p, &data::load(&a[3], false))).unwrap());
        }
        Some("probe") => {
            let p: model::Params = serde_json::from_str(&std::fs::read_to_string(&a[3]).unwrap()).unwrap();
            let (tr, va) = (data::load(&a[4], false), data::load(&a[5], false));
            println!("{}", serde_json::to_string_pretty(&score::coord_probe(&p, a[2].parse().unwrap(), &tr, &va)).unwrap());
        }
        Some("joined") => {
            let p: model::Params = serde_json::from_str(&std::fs::read_to_string(&a[2]).unwrap()).unwrap();
            let fam = |id: &str| id.split('-').nth(1).unwrap_or("?").to_string();
            println!("{}", serde_json::to_string_pretty(&score::joined(&p, &data::load(&a[3], false), &fam)).unwrap());
        }
        _ => eprintln!("usage: slot4 gen|train|score|strict (see the file header)"),
    }
}
