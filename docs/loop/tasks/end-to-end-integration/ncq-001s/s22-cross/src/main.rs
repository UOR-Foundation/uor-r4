//! Read-only, retrospective D84 S22 DEV WQ/WK checkpoint intervention.
#[path = "../../s22/src/grade.rs"]
mod grade;
#[path = "../../s22/src/replay.rs"]
mod replay;
#[path = "../../s22/src/roster.rs"]
mod roster;
use replay::{replay, Record};
use roster::*;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::Write,
    path::Path,
};
use uor_r4_native_vector::{
    butterfly_kvread::{kv_score, kv_sparsemax, kv_top_k, KvStepCache, KV_KEY_DIM},
    butterfly_rotor::ButterflyLinear,
    butterfly_rotor_v4::{ButterflyV4Model, ButterflyV4Prepared},
};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};
type RunResult<T> = Result<T, Box<dyn std::error::Error>>;
const D: usize = KV_KEY_DIM;
const ARCHIVE: &[u8] = include_bytes!("../../s22/evidence/train-dev.jsonl");
const LOCK: &[u8] = include_bytes!("../../s22/evidence/TRAIN-DEV-LOCK.json");
const LOCK_SHA: &str = "a88881a9264767a805dd37daf6d94322835c5fbc4f9346999e1939aee3116437";
const ARCHIVE_SHA: &str = "748b2a175bc201a537e354e8106f62961101912865491729716b25e4e929c324";
const SEEDS: [u64; 2] = [41, 73];
const ARMS: [&str; 3] = ["frozen", "paired", "exchanged"];
fn sha(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn fresh(p: &Path) -> RunResult<File> {
    Ok(File::options().write(true).create_new(true).open(p)?)
}
fn emit(f: &mut File, row: Value) -> RunResult<()> {
    serde_json::to_writer(&mut *f, &row)?;
    writeln!(f)?;
    Ok(())
}
fn rows(b: &[u8]) -> RunResult<Vec<Value>> {
    Ok(b.split(|&x| x == b'\n')
        .filter(|x| !x.is_empty())
        .map(serde_json::from_slice)
        .collect::<Result<_, _>>()?)
}
fn weight_bytes(l: &ButterflyLinear) -> Vec<u8> {
    l.b_in
        .shears
        .iter()
        .chain(&l.diag_q12)
        .chain(&l.b_out.shears)
        .flat_map(|w| w.to_le_bytes())
        .collect()
}
fn registry(
    lock: &Value,
    archive: &[Value],
    custody: &Path,
    tok: &[u8],
    orig: &[u8],
) -> RunResult<()> {
    if sha(LOCK) != LOCK_SHA
        || fs::read(custody.join("TRAIN-DEV-LOCK.json"))? != LOCK
        || fs::read(custody.join("train-dev.jsonl"))? != ARCHIVE
        || sha(ARCHIVE) != ARCHIVE_SHA
        || lock["evidence_sha"] != ARCHIVE_SHA
        || archive.first() != Some(&lock["identity"])
        || lock["identity"]["checkpoint_sha"] != sha(orig)
        || lock["identity"]["tokenizer_sha"] != sha(tok)
        || lock["identity"]["roster_sha"] != sha(include_bytes!("../../s22/src/roster.rs"))
        || lock["identity"]["source_sha"] != env!("S22_ORIGINAL_SOURCE_SHA")
    {
        return Err("original S22 custody/hash mismatch".into());
    }
    Ok(())
}
fn inputs(
    original: &ButterflyV4Model,
    custody: &Path,
    lock: &Value,
) -> RunResult<BTreeMap<(u64, &'static str), ButterflyV4Model>> {
    let mut models = BTreeMap::new();
    let src = original.kv.as_ref().ok_or("missing reader")?;
    for seed in SEEDS {
        for arm in ARMS {
            let id = format!("{arm}-{seed}");
            let bytes = fs::read(custody.join(format!("{id}.uorbfy04")))?;
            let model = ButterflyV4Model::from_bytes(&bytes)?;
            if lock["model_shas"][&id] != sha(&bytes) || model.to_bytes() != bytes {
                return Err("endpoint checkpoint digest or roundtrip mismatch".into());
            }
            let mut restored = model.clone();
            let kv = restored.kv.as_mut().ok_or("missing reader")?;
            kv.wq = src.wq.clone();
            kv.wk = src.wk.clone();
            restored.step = original.step;
            if sha(&restored.to_bytes()) != lock["identity"]["checkpoint_sha"]
                || model.step != original.step + if arm == "frozen" { 0 } else { 8 }
                || arm == "frozen" && sha(&bytes) != lock["identity"]["checkpoint_sha"]
            {
                return Err("endpoint differs outside WQ/WK and registered optimizer clock".into());
            }
            models.insert((seed, arm), model);
        }
    }
    Ok(models)
}
fn matching(v: &Value, arm: &str, seed: u64) -> bool {
    v["arm"] == arm
        && v["seed"] == seed
        && v["split"] == "dev"
        && matches!(v["event"].as_str(), Some("grade" | "pair" | "endpoint"))
}
fn parity(actual: &[Value], archive: &[Value], arm: &str, seed: u64) -> RunResult<()> {
    let expected: Vec<_> = archive.iter().filter(|v| matching(v, arm, seed)).collect();
    if expected.len() != 25 || actual.len() != 25 {
        return Err("wrong parity cardinality".into());
    }
    for (actual, expected) in actual.iter().zip(expected) {
        let mut a = actual.clone();
        let mut b = expected.clone();
        if a["event"] == "endpoint" {
            a.as_object_mut().unwrap().remove("eval_us");
            b.as_object_mut().unwrap().remove("eval_us");
        }
        if a != b {
            return Err(format!("archive mismatch at {arm} {seed} {}", actual["event"]).into());
        }
    }
    Ok(())
}
fn evaluate(
    model: &ButterflyV4Model,
    data: &[Record],
    arm: &str,
    seed: u64,
    out: &Path,
) -> RunResult<(Vec<Value>, Value)> {
    let kv = model.kv.as_ref().ok_or("missing reader")?;
    let q = weight_bytes(&kv.wq);
    let k = weight_bytes(&kv.wk);
    let ph = sha(&[q.as_slice(), k.as_slice()].concat());
    let mh = sha(&model.to_bytes());
    let path = out.join(format!("{arm}-{seed}.jsonl"));
    let mut f = fresh(&path)?;
    grade::grade(
        &ButterflyV4Prepared::from_model(model)?,
        data,
        arm,
        seed,
        "dev",
        &ph,
        &mh,
        &mut f,
    )?;
    f.sync_all()?;
    Ok((
        rows(&fs::read(path)?)?,
        json!({"arm":arm,"seed":seed,"model_sha":mh,"wq_sha":sha(&q),"wk_sha":sha(&k),"parameter_sha":ph,"optimizer_clock":model.step}),
    ))
}
fn integer(row: &Value, field: &str) -> RunResult<i64> {
    row[field]
        .as_i64()
        .ok_or_else(|| format!("missing {field}").into())
}
fn contrasts(z: i64, q: i64, k: i64, both: i64) -> Value {
    json!({"base":z,"q_only":q-z,"k_only":k-z,"both":both-z,"interaction":both-q-k+z})
}
fn factorial(arm: &str, seed: u64, cells: [&[Value]; 4], f: &mut File) -> RunResult<()> {
    let mut raw_a = [0; 4];
    let mut raw_b = [0; 4];
    for (i, base) in cells[0].iter().enumerate() {
        let event = base["event"].as_str().ok_or("missing event")?;
        for cell in &cells {
            let row = &cell[i];
            for id in ["event", "seed", "split", "article", "reversed", "side"] {
                if row[id] != base[id] {
                    return Err("factorial row mismatch".into());
                }
            }
        }
        let mut delta = json!({"event":event,"arm":arm,"seed":seed,"article":base["article"],"reversed":base["reversed"],"side":base["side"],"effects":{}});
        let fields: &[&str] = match event {
            "grade" => &[
                "margin",
                "raw_margin_dot",
                "own_score",
                "partner_score",
                "passage_rank",
                "full_rank",
                "sparse_weight",
                "residual_q18",
            ],
            "pair" => &["d_twice", "b_twice", "alignment_raw", "residual_q18"],
            "endpoint" => &["reciprocal", "rank1", "top8", "full_rank1"],
            _ => return Err("unexpected grade event".into()),
        };
        for &field in fields {
            let mut x = [0; 4];
            for (j, cell) in cells.iter().enumerate() {
                x[j] = integer(&cell[i], field)?
            }
            delta["effects"][field] = contrasts(x[0], x[1], x[2], x[3]);
            if field == "raw_margin_dot" {
                if base["side"] == 0 {
                    raw_a = x
                } else {
                    raw_b = x
                }
            }
        }
        if event == "pair" {
            let b: [i64; 4] = std::array::from_fn(|j| raw_a[j] - raw_b[j]);
            delta["effects"]["bias_twice_raw"] = contrasts(b[0], b[1], b[2], b[3]);
        }
        emit(f, delta)?;
    }
    Ok(())
}
fn main() -> RunResult<()> {
    let a: Vec<_> = std::env::args_os().skip(1).collect();
    if a.len() != 4 {
        return Err(
            "usage: ncq001s22cross TOKENIZER ORIGINAL_CHECKPOINT S22_CUSTODY_DIR FRESH_OUTPUT_DIR"
                .into(),
        );
    }
    let tok = fs::read(&a[0])?;
    let orig = fs::read(&a[1])?;
    let custody = Path::new(&a[2]).canonicalize()?;
    let out = Path::new(&a[3]);
    let archive = rows(ARCHIVE)?;
    let lock: Value = serde_json::from_slice(LOCK)?;
    registry(&lock, &archive, &custody, &tok, &orig)?;
    let original = ButterflyV4Model::from_bytes(&orig)?;
    let models = inputs(&original, &custody, &lock)?;
    let out_parent = out
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."))
        .canonicalize()?;
    if out_parent.starts_with(&custody) {
        return Err("new output must be outside S22 custody".into());
    }
    fs::create_dir(out)?;
    let tokenizer = ByteBpeTokenizer::from_tokenizer_json_bytes(&tok).ok_or("tokenizer")?;
    let data = replay::population(&tokenizer, TRAIN, TRAIN + DEV);
    let mut receipt = Vec::new();
    let mut effects = fresh(&out.join("factorial-deltas.jsonl"))?;
    for seed in SEEDS {
        let (frozen, mut meta) = evaluate(&models[&(seed, "frozen")], &data, "frozen", seed, out)?;
        parity(&frozen, &archive, "frozen", seed)?;
        meta["archived_parity"] = true.into();
        receipt.push(meta);
        for arm in ["paired", "exchanged"] {
            let donor = &models[&(seed, arm)];
            let trained = donor.kv.as_ref().unwrap();
            let (both, mut meta) = evaluate(donor, &data, arm, seed, out)?;
            parity(&both, &archive, arm, seed)?;
            meta["archived_parity"] = true.into();
            receipt.push(meta);
            let mut hybrids = Vec::new();
            for axis in ["q", "k"] {
                let mut hybrid = original.clone();
                let kv = hybrid.kv.as_mut().unwrap();
                if axis == "q" {
                    kv.wq = trained.wq.clone()
                } else {
                    kv.wk = trained.wk.clone()
                }
                let (measure, meta) =
                    evaluate(&hybrid, &data, &format!("{arm}-{axis}"), seed, out)?;
                receipt.push(meta);
                hybrids.push(measure);
            }
            factorial(
                arm,
                seed,
                [&frozen, &hybrids[0], &hybrids[1], &both],
                &mut effects,
            )?;
        }
    }
    effects.sync_all()?;
    let mut done = fresh(&out.join("verified.json"))?;
    emit(
        &mut done,
        json!({"original_identity":lock["identity"],"archive_sha":sha(ARCHIVE),"custody_lock_sha":LOCK_SHA,"build_source_pin":"1e9e1503a119746708667c462ccb665b11a4f3cc","instrument_sha":sha(include_bytes!("main.rs")),"dev_articles":DEV,"native_forwards":224,"parity_configurations":6,"cases":receipt}),
    )?;
    done.sync_all()?;
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nonlinear_interaction() {
        assert_eq!(
            contrasts(-3, 1, 2, -8),
            json!({"base":-3,"q_only":4,"k_only":5,"both":-5,"interaction":-14})
        );
    }
}
