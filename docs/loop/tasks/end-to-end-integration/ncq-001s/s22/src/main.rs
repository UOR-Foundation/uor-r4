//! S22 training-only actor/source-binding experiment. Only training and offline scoring see addresses.
mod grade;
mod replay;
mod roster;
mod train;

use grade::grade;
use replay::{population, replay, Record};
use roster::*;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs::{self, File, OpenOptions},
    io::Write,
    path::Path,
    time::Instant,
};
use train::{compare, other_sha, parameter_sha, training_step};
use uor_r4_native_vector::{
    butterfly_kvread::{
        kv_score, kv_sparsemax, kv_top_k, KvBackState, KvReadGrad, KvStepCache, KV_KEY_DIM,
    },
    butterfly_rotor_v4::{ButterflyV4Model, ButterflyV4Prepared, KvAdamStateV4},
    source_credit::{kv_backward_step_with_source_credit, source_credit},
};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};
type RunResult<T> = Result<T, Box<dyn std::error::Error>>;
const D: usize = KV_KEY_DIM;
const SEEDS: [u64; 2] = [41, 73];
const ARMS: [&str; 5] = ["frozen", "s20", "paired", "exchanged", "disabled"];
const TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const CHECKPOINT: &str = "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e";

fn sha(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn new_file(p: &Path) -> RunResult<File> {
    Ok(OpenOptions::new().write(true).create_new(true).open(p)?)
}
fn save_new(p: &Path, b: &[u8]) -> RunResult<()> {
    let mut f = new_file(p)?;
    f.write_all(b)?;
    f.sync_all()?;
    Ok(())
}
fn emit(f: &mut File, v: Value) -> RunResult<()> {
    serde_json::to_writer(&mut *f, &v)?;
    writeln!(f)?;
    f.flush()?;
    Ok(())
}
fn id(arm: &str, seed: u64) -> String {
    format!("{arm}-{seed}")
}
fn sources() -> String {
    let mut h = Sha256::new();
    for b in [
        include_bytes!("main.rs").as_slice(),
        include_bytes!("grade.rs").as_slice(),
        include_bytes!("train.rs").as_slice(),
        include_bytes!("replay.rs").as_slice(),
        include_bytes!("roster.rs").as_slice(),
        include_bytes!("../Cargo.toml").as_slice(),
        include_bytes!("../Cargo.lock").as_slice(),
        include_bytes!("../../../../../../../crates/uor-r4-native-vector/src/source_credit.rs")
            .as_slice(),
        include_bytes!(
            "../../../../../../../crates/uor-r4-native-vector/src/butterfly_rotor_v4.rs"
        )
        .as_slice(),
        include_bytes!("../../../../../../../crates/uor-r4-native-vector/src/butterfly_kvread.rs")
            .as_slice(),
        include_bytes!("../../../../../../../crates/uor-r4-native-vector/src/butterfly_rotor.rs")
            .as_slice(),
    ] {
        h.update((b.len() as u64).to_le_bytes());
        h.update(b);
    }
    format!("{:x}", h.finalize())
}
fn identity() -> Value {
    json!({"event":"identity","roster_sha":sha(include_bytes!("roster.rs")),"source_sha":sources(),
           "tokenizer_sha":TOKENIZER,"checkpoint_sha":CHECKPOINT,"seeds":SEEDS,
           "train":TRAIN,"dev":DEV,"test":TOTAL-TRAIN-DEV})
}
type Scores = BTreeMap<String, usize>;
fn gate(scores: &Scores, threshold: usize) -> bool {
    SEEDS.iter().all(|&seed| {
        let p = scores[&id("paired", seed)];
        p >= threshold
            && ["frozen", "s20", "exchanged", "disabled"]
                .iter()
                .all(|a| p > scores[&id(a, seed)])
    })
}
fn schedule(seed: u64) -> Vec<(usize, bool)> {
    let mut result = Vec::new();
    for n in 0..TRAIN {
        let i = if seed == 41 { n } else { TRAIN - 1 - n };
        for reverse in [false, true] {
            result.push((i, reverse ^ (seed == 73)));
        }
    }
    result
}
fn fit(original: &ButterflyV4Model, tok: &ByteBpeTokenizer, out: &Path) -> RunResult<()> {
    let train = population(tok, 0, TRAIN);
    let dev = population(tok, TRAIN, TRAIN + DEV);
    let path = out.join("train-dev.jsonl");
    let mut evidence = new_file(&path)?;
    emit(&mut evidence, identity())?;
    let expected_other = other_sha(original);
    let mut scores = Scores::new();
    let mut model_shas = BTreeMap::new();
    for seed in SEEDS {
        let mut first = BTreeMap::new();
        for arm in ARMS {
            let start = Instant::now();
            let mut model = original.clone();
            let mut adam = KvAdamStateV4::zeros(model.cfg.dim);
            emit(
                &mut evidence,
                json!({"event":"init","arm":arm,"seed":seed,"parameter_sha":parameter_sha(&model),
                "model_sha":CHECKPOINT,"setup_us":start.elapsed().as_micros() as u64}),
            )?;
            if arm != "frozen" {
                for (j, (article, reversed)) in schedule(seed).into_iter().enumerate() {
                    let offset = article * 4 + 2 * usize::from(reversed);
                    let (g, d) = training_step(
                        &mut model,
                        &mut adam,
                        &train[offset..offset + 2],
                        arm,
                        seed,
                        j + 1,
                        &expected_other,
                        &mut evidence,
                    )?;
                    if j == 0 {
                        first.insert(arm, (g, d));
                    }
                    if j + 1 == TRAIN {
                        let p = out.join(format!("{}-step{}.uorbfy04", id(arm, seed), j + 1));
                        save_new(&p, &model.to_bytes())?;
                    }
                }
            }
            let start = Instant::now();
            let bytes = model.to_bytes();
            let model_sha = sha(&bytes);
            let parameter_sha = parameter_sha(&model);
            if arm == "frozen" && model_sha != CHECKPOINT {
                return Err("original cannot roundtrip exactly".into());
            }
            let key = id(arm, seed);
            save_new(&out.join(format!("{key}.uorbfy04")), &bytes)?;
            model_shas.insert(key.clone(), model_sha.clone());
            let serialization_us = start.elapsed().as_micros() as u64;
            let start = Instant::now();
            let prepared = ButterflyV4Prepared::from_model(&model)?;
            emit(
                &mut evidence,
                json!({"event":"endpoint_prepare","arm":arm,"seed":seed,
                "serialization_us":serialization_us,"prepare_us":start.elapsed().as_micros() as u64}),
            )?;
            grade(
                &prepared,
                &train,
                arm,
                seed,
                "train",
                &parameter_sha,
                &model_sha,
                &mut evidence,
            )?;
            let strict = grade(
                &prepared,
                &dev,
                arm,
                seed,
                "dev",
                &parameter_sha,
                &model_sha,
                &mut evidence,
            )?;
            scores.insert(key, strict);
        }
        for a in ["s20", "paired", "exchanged", "disabled"] {
            for b in ["paired", "exchanged", "disabled"] {
                if a == b || ARMS.iter().position(|v| *v == a) > ARMS.iter().position(|v| *v == b) {
                    continue;
                }
                emit(
                    &mut evidence,
                    json!({"event":"gradient_comparison","seed":seed,"step":1,
                      "arm_a":a,"arm_b":b,"parameter_sha":parameter_sha(original),
                      "gradient":compare(&first[a].0,&first[b].0),"update":compare(&first[a].1,&first[b].1)}),
                )?;
            }
        }
    }
    evidence.sync_all()?;
    let pass = gate(&scores, 2);
    let lock = json!({"identity":identity(),"dev_pass":pass,"dev_strict":scores,"model_shas":model_shas,
                    "evidence_sha":sha(&fs::read(path)?)});
    save_new(
        &out.join("TRAIN-DEV-LOCK.json"),
        &serde_json::to_vec_pretty(&lock)?,
    )?;
    println!("{lock}");
    Ok(())
}

fn test(tok: &ByteBpeTokenizer, out: &Path) -> RunResult<()> {
    // A copy of the research output directory must never authorize a second prospective read.
    let custody = Path::new("/Users/casey.allard/uor-r4/local/codex/ncq-s22-session");
    if out.canonicalize()? != custody.join("001s-22").canonicalize()? {
        return Err("TEST requires the registered Mac custody directory".into());
    }
    let bytes = fs::read(out.join("TRAIN-DEV-LOCK.json"))?;
    let lock: Value = serde_json::from_slice(&bytes)?;
    let ev = fs::read(out.join("train-dev.jsonl"))?;
    if lock["identity"] != identity() || lock["evidence_sha"] != sha(&ev) {
        return Err("training identity or evidence mismatch".into());
    }
    let mut scores = Scores::new();
    for l in ev.split(|&x| x == b'\n').filter(|l| !l.is_empty()) {
        let v: Value = serde_json::from_slice(l)?;
        if v["event"] == "endpoint" && v["split"] == "dev" {
            let key = id(
                v["arm"].as_str().ok_or("arm missing")?,
                v["seed"].as_u64().ok_or("seed missing")?,
            );
            if scores
                .insert(
                    key,
                    v["reciprocal"].as_u64().ok_or("missing count")? as usize,
                )
                .is_some()
            {
                return Err("duplicate DEV endpoint".into());
            }
        }
    }
    if lock["dev_pass"] != true
        || scores.len() != ARMS.len() * SEEDS.len()
        || !gate(&scores, 2)
        || serde_json::to_value(&scores)? != lock["dev_strict"]
    {
        return Err("TEST remains unopened: DEV gate failed".into());
    }
    for seed in SEEDS {
        for arm in ARMS {
            let key = id(arm, seed);
            let bytes = fs::read(out.join(format!("{key}.uorbfy04")))?;
            if lock["model_shas"][&key] != sha(&bytes) {
                return Err("fitted model digest wrong".into());
            }
        }
    }
    let lock_sha = sha(&bytes);
    save_new(
        &custody.join("001s-22.TEST-OPENED.lock"),
        lock_sha.as_bytes(),
    )?;
    save_new(&out.join("TEST-OPENED.lock"), lock_sha.as_bytes())?;
    let rows = population(tok, TRAIN + DEV, TOTAL);
    let mut outlog = new_file(&out.join("test.jsonl"))?;
    emit(&mut outlog, identity())?;
    let mut test_scores = Scores::new();
    for seed in SEEDS {
        for arm in ARMS {
            let key = id(arm, seed);
            let bytes = fs::read(out.join(format!("{key}.uorbfy04")))?;
            let mh = sha(&bytes);
            if lock["model_shas"][&key] != mh {
                return Err("checkpoint changed after lock".into());
            }
            let m = ButterflyV4Model::from_bytes(&bytes)?;
            let prep = ButterflyV4Prepared::from_model(&m)?;
            let strict = grade(
                &prep,
                &rows,
                arm,
                seed,
                "test",
                &parameter_sha(&m),
                &mh,
                &mut outlog,
            )?;
            test_scores.insert(key, strict);
        }
    }
    let pass = gate(&test_scores, 3);
    emit(
        &mut outlog,
        json!({"event":"test_verdict","test_pass":pass,"strict":test_scores}),
    )?;
    outlog.sync_all()?;
    Ok(())
}

fn main() -> RunResult<()> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() != 4 {
        return Err("usage: ncq001s22 preflight|fit|test TOKENIZER CHECKPOINT OUTPUT_DIR".into());
    }
    let token_bytes = fs::read(&args[1])?;
    let model_bytes = fs::read(&args[2])?;
    if sha(&token_bytes) != TOKENIZER || sha(&model_bytes) != CHECKPOINT {
        return Err("frozen input identity mismatch".into());
    }
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&token_bytes)
        .ok_or("pinned tokenizer could not be decoded")?;
    let out = Path::new(&args[3]);
    match args[0].to_str() {
        Some("preflight") => {
            println!("{}", identity());
            Ok(())
        }
        Some("fit") => {
            fs::create_dir_all(out)?;
            fit(&ButterflyV4Model::from_bytes(&model_bytes)?, &tok, out)
        }
        Some("test") => test(&tok, out),
        _ => Err("unknown stage".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reciprocal_gate_requires_two_seeds_and_beating_every_control() {
        let mut scores = Scores::new();
        for s in SEEDS {
            for a in ARMS {
                scores.insert(id(a, s), if a == "paired" { 2 } else { 1 });
            }
        }
        assert!(gate(&scores, 2));
        scores.insert(id("exchanged", 73), 2);
        assert!(!gate(&scores, 2));
    }
    #[test]
    fn both_schedules_visit_each_order_once() {
        let a = schedule(41);
        let mut b = schedule(73);
        b.reverse();
        assert_eq!(a, b);
        assert_eq!(a.len(), 2 * TRAIN);
    }
}
