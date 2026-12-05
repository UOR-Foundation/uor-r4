//! claude-501 slot2. USAGE: slot2 gen <train|val> SEED BASES   (prints items.jsonl to stdout, sha256 to stderr)
mod data;
mod gen;
mod model;
mod rng;
mod score;
mod stats;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    match a.get(1).map(String::as_str) {
        Some("gen") => {
            let val = a[2] == "val";
            let items = gen::gen(a[3].parse().unwrap(), val, a[4].parse().unwrap());
            let b = gen::to_jsonl(&items);
            use sha2::{Digest, Sha256};
            eprintln!("sha256 {:x} items {} identities {}", Sha256::digest(&b), items.len(), gen::identity_hash());
            use std::io::Write;
            std::io::stdout().write_all(&b).unwrap();
        }
        Some("train") => {
            // train SEED TRAIN_DIR VAL_DIR OUT_DIR  (recipe = TrainCfg::default(); frozen.json copies it)
            let seed: u64 = a[2].parse().unwrap();
            let (tr, va) = (data::load(&a[3], false), data::load(&a[4], false));
            let out = &a[5];
            std::fs::create_dir_all(out).unwrap();
            let mut log = std::fs::File::create(format!("{}/train.log", out)).unwrap();
            use std::io::Write;
            let cfg = model::TrainCfg::default();
            let mut p = model::train(seed, &tr, &va, &cfg, &mut |s| {
                writeln!(log, "{}", s).unwrap();
            });
            p.tau = model::choose_tau(&p, &tr);
            let (kt, nt) = model::acc(&p, &tr);
            let (kv, nv) = model::acc(&p, &va);
            let mut q = p.clone();
            q.tau = p.tau;
            let rate = |it: &[data::Item]| it.iter().filter(|i| i.lab.real).filter(|i| model::correct(&model::predict(&q, &i.obs, model::Mode::Gate), model::gold_of(&i.lab))).count();
            let res = serde_json::json!({"seed": seed, "train_slot_correct_rejection_off": [kt, nt], "val_slot_correct_rejection_off": [kv, nv],
                "train_slot_correct_with_tau": rate(&tr), "val_slot_correct_with_tau": rate(&va), "tau": p.tau, "theta": p.theta, "c": p.c,
                "preread_gate_80": kt * 100 >= nt * 80 && kv * 100 >= nv * 80});
            std::fs::write(format!("{}/params.json", out), serde_json::to_string(&p).unwrap()).unwrap();
            std::fs::write(format!("{}/train-result.json", out), serde_json::to_string_pretty(&res).unwrap()).unwrap();
            println!("{}", serde_json::to_string_pretty(&res).unwrap());
        }
        Some("diag") => {
            // diag SEED TRAIN_DIR VAL_DIR : A2 only. Trains with the registered recipe, then reports the init, last and selected states.
            let seed: u64 = a[2].parse().unwrap();
            let (tr, va) = (data::load(&a[3], false), data::load(&a[4], false));
            let cfg = model::TrainCfg::default();
            let (sel, last) = model::train2(seed, &tr, &va, &cfg, &mut |_| {});
            let init = model::init(seed, &tr);
            let sub: Vec<data::Item> = Vec::new();
            let _ = sub;
            println!("{}", serde_json::to_string_pretty(&serde_json::json!({
                "init_val": model::diag(&init, &va), "last_val": model::diag(&last, &va), "selected_val": model::diag(&sel, &va),
                "last_val_acc_rejection_off": model::acc(&last, &va).0})).unwrap());
        }
        Some("gatefit") => {
            // gatefit SEED TRAIN_DIR VAL_DIR NUM DEN : A2-only diagnosis. Trains the gate alone (hinge a, balanced) with margin c*NUM/DEN.
            let seed: u64 = a[2].parse().unwrap();
            let (tr, va) = (data::load(&a[3], false), data::load(&a[4], false));
            let cfg = model::TrainCfg { gate_margin_c_num: a[5].parse().unwrap(), gate_margin_c_den: a[6].parse().unwrap(), gate_balance: true, gate_only: true, ..Default::default() };
            let (sel, last) = model::train2(seed, &tr, &va, &cfg, &mut |_| {});
            let d = |p: &model::Params| { let v = model::diag(p, &va); serde_json::json!({"exact_items": model::gate_score(p, &va), "items": va.len(),
                "name_ends_written": v["name_ends_written"], "written_total": v["written_total"], "query_pos_correct": v["query_pos_correct"],
                "gate_minus_theta_over_c": v["gate_minus_theta_over_c"], "theta_over_c": v["theta_over_c"]}) };
            println!("{}", serde_json::to_string(&serde_json::json!({"seed": seed, "margin_c": [cfg.gate_margin_c_num, cfg.gate_margin_c_den], "selected": d(&sel), "last": d(&last)})).unwrap());
        }
        Some("score") => {
            // score SEED PARAMS_JSON ITEMS_DIR TRAIN_DIR
            let seed: u64 = a[2].parse().unwrap();
            let p: model::Params = serde_json::from_str(&std::fs::read_to_string(&a[3]).unwrap()).unwrap();
            let (it, st, tr) = (data::load(&a[4], false), data::load(&a[4], true), data::load(&a[5], false));
            println!("{}", serde_json::to_string_pretty(&score::score(&p, seed, &it, &st, &tr)).unwrap());
        }
        _ => eprintln!("usage: slot2 gen <train|val> SEED BASES | train SEED TRAIN VAL OUT | score SEED PARAMS ITEMS TRAIN"),
    }
}
