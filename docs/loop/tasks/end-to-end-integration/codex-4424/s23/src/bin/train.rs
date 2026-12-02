#![forbid(unsafe_code)]
#[allow(dead_code)]
#[path = "../roster.rs"]
mod roster;
#[path = "../training.rs"]
mod training;

use roster::Row;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    error::Error,
    fs::{self, File, OpenOptions},
    io::Write,
    path::Path,
};
use training::{gradient, update, Weights};
use uor_r4_native_vector::butterfly_rotor_v4::{
    ButterflyV4AdamState, ButterflyV4FastSession, ButterflyV4Grad, ButterflyV4Model,
    ButterflyV4Prepared,
};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};

type Res<T> = Result<T, Box<dyn Error>>;
const TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const BASE: &str = "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e";
const ARMS: [&str; 7] = [
    "local",
    "trunk",
    "odd",
    "local_exchanged",
    "trunk_exchanged",
    "zero",
    "frozen",
];
fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn fresh(path: &Path) -> Res<File> {
    Ok(OpenOptions::new().write(true).create_new(true).open(path)?)
}
fn checked(path: &str, expected: &str) -> Res<Vec<u8>> {
    let bytes = fs::read(path)?;
    if sha(&bytes) != expected {
        return Err(format!("input SHA mismatch at {path}").into());
    }
    Ok(bytes)
}
fn jsonl(writer: &mut File, value: &Value) -> Res<()> {
    serde_json::to_writer(&mut *writer, value)?;
    writeln!(writer)?;
    writer.flush()?;
    Ok(())
}
struct Example {
    row: Row,
    steps: Vec<usize>,
    prefix_sha: String,
}
fn examples(tok: &ByteBpeTokenizer) -> Res<Vec<Example>> {
    let protocol = DialogueProtocol::literal_roles_v2(tok)?;
    let encoder = protocol.bind(tok)?;
    let mut out = Vec::new();
    for row in roster::rows_for_split(tok, "train")?
        .into_iter()
        .filter(|r| r.task == "actor" && r.form == "literal" && r.load == 2)
    {
        let messages: Vec<_> = row
            .turns
            .iter()
            .map(|t| Message {
                role: "user",
                content: t,
            })
            .collect();
        let mut steps = Vec::new();
        for i in 0..row.load {
            let (partial, range) = encoder.encode_assistant_prefix_with_user_range(&messages[..=i]);
            let range = range.ok_or("missing source turn range")?;
            if !partial.tokens[..range.end]
                .iter()
                .copied()
                .eq(row.tokens[..range.end].iter().copied().map(u32::from))
            {
                return Err("source turn does not match full ordinary prefix".into());
            }
            steps.extend(range);
        }
        if !row
            .value_steps
            .iter()
            .all(|s| steps.binary_search(s).is_ok())
        {
            return Err("source values outside causal candidates".into());
        }
        let prefix_sha = sha(&row
            .tokens
            .iter()
            .flat_map(|v| v.to_le_bytes())
            .collect::<Vec<_>>());
        out.push(Example {
            row,
            steps,
            prefix_sha,
        });
    }
    if out.len() != 16 {
        return Err("expected sixteen distinct paired TRAIN rows".into());
    }
    Ok(out)
}
fn schedule(examples: &[Example], seed: u64) -> Res<Vec<usize>> {
    let mut out = Vec::new();
    for i in 0usize..16 {
        let article = i & 1;
        let side = (i >> 1) & 1;
        let reversed = ((i >> 2) ^ i) & 1 != 0;
        let swapped = ((i >> 3) ^ side ^ article) & 1 != 0;
        let j = examples
            .iter()
            .position(|e| {
                let r = &e.row;
                (r.article, r.side, r.reversed, r.swapped) == (article, side, reversed, swapped)
            })
            .ok_or("missing factorial training row")?;
        if out.contains(&j) {
            return Err("duplicate schedule row".into());
        }
        out.push(j);
    }
    if seed == 29 {
        out.reverse();
    }
    Ok(out)
}
struct Served {
    state: ButterflyV4FastSession,
    history: Vec<uor_r4_native_vector::butterfly_kvread::KvStepCache>,
}
fn replay(model: &ButterflyV4Model, row: &Row) -> Res<Served> {
    let prep = ButterflyV4Prepared::from_model(model)?;
    let mut state = prep.new_session();
    let mut history = Vec::with_capacity(row.tokens.len());
    for &id in &row.tokens {
        prep.step_greedy(id, &mut state)?;
        history.push(state.kv_last.as_ref().ok_or("missing served read")?.clone());
    }
    Ok(Served { state, history })
}
fn grade(model: &ButterflyV4Model, examples: &[Example]) -> Res<Vec<Value>> {
    use uor_r4_native_vector::butterfly_kvread::{kv_score, KV_KEY_DIM};
    let prep = ButterflyV4Prepared::from_model(model)?;
    let mut out = Vec::new();
    for e in examples {
        let mut s = prep.new_session();
        for &id in &e.row.tokens {
            prep.step_greedy(id, &mut s)?;
        }
        let c = s.kv_last.as_ref().ok_or("missing prepared observation")?;
        let q = c.q_out[..KV_KEY_DIM].try_into()?;
        let score = |step: usize| -> Res<i32> {
            let idx = s
                .kv_mem
                .entry_step
                .iter()
                .position(|&t| t == step)
                .ok_or("missing value key")?;
            Ok(kv_score(q, &s.kv_mem.keys[idx]))
        };
        let row = &e.row;
        let gold = score(row.value_steps[row.side])?;
        let other = score(row.value_steps[1 - row.side])?;
        let rank = 1 + e
            .steps
            .iter()
            .map(|&t| Ok((t, score(t)?)))
            .collect::<Res<Vec<_>>>()?
            .iter()
            .filter(|&&(t, z)| z > gold || (z == gold && t < row.value_steps[row.side]))
            .count();
        out.push(json!({"id":row.id,"article":row.article,"reversed":row.reversed,"swapped":row.swapped,
            "side":row.side,"rank":rank,"gold_score":gold,"partner_score":other,"margin":i64::from(gold)-i64::from(other)}));
    }
    Ok(out)
}
fn run_arm(
    base: &ButterflyV4Model,
    examples: &[Example],
    arm: &str,
    seed: u64,
    outdir: &Path,
    steps: &mut File,
) -> Res<Value> {
    let mut model = base.clone();
    let mut adam = ButterflyV4AdamState::zeros_for(&model);
    let mut work = ButterflyV4Grad::zeros_for(&model);
    let trunk = matches!(arm, "trunk" | "trunk_exchanged");
    let zero = matches!(arm, "zero" | "frozen");
    let mut trunk_grad = false;
    let mut moved_trunk = false;
    for (n, j) in schedule(examples, seed)?.into_iter().enumerate() {
        let e = &examples[j];
        let served = replay(&model, &e.row)?;
        let exchanged = arm.ends_with("exchanged");
        let side = if exchanged {
            1 - e.row.side
        } else {
            e.row.side
        };
        let target = (!zero).then_some(e.row.value_steps[side]);
        let (mut g, loss) = gradient(&model, &mut work, &served, e, target, trunk || zero)?;
        let first = g.stats();
        let mut other = Value::Null;
        if arm == "odd" {
            let (mirror, mirror_loss) = gradient(
                &model,
                &mut work,
                &served,
                e,
                Some(e.row.value_steps[1 - side]),
                false,
            )?;
            other = json!({"grad":mirror.stats(),"loss":mirror_loss});
            g.odd(&mirror);
        }
        let stats = g.stats();
        let before = Weights::read(&model)?;
        trunk_grad |= g.trunk_nonzero();
        if zero && !g.zero() {
            return Err("no-label backward produced a nonzero permitted gradient".into());
        }
        if arm != "frozen" {
            update(
                &mut model,
                &mut adam,
                &mut work,
                &g,
                trunk || arm == "zero",
                0x5332_3300 ^ (seed << 16) ^ n as u64,
            )?;
        }
        let after = Weights::read(&model)?;
        let (wq, wk, shift, gate) = before.changes(&after);
        moved_trunk |= gate + shift > 0;
        if (!trunk && gate + shift > 0) || (zero && wq + wk > 0) {
            return Err("parameter permission or zero control failed".into());
        }
        jsonl(
            steps,
            &json!({"arm":arm,"seed":seed,"step":n+1,"id":e.row.id,"prefix_sha":e.prefix_sha,
            "candidate_steps":e.steps,"gold_step":target,"loss":loss,"input_gradient":first,
            "exchanged_same_state":other,"applied_gradient":stats,"before":before.hashes(),
            "after":after.hashes(),"changed_words":{"wq":wq,"wk":wk,"shift_mix":shift,"gate_bias":gate},
            "source_train_serve_equal":true}),
        )?;
    }
    if trunk && (!trunk_grad || !moved_trunk) {
        return Err("no genuine source-gradient recurrent update".into());
    }
    let weights = Weights::read(&model)?;
    let baseline_weights = Weights::read(base)?;
    let mut protected = model.clone();
    baseline_weights.restore(&mut protected)?;
    protected.step = base.step;
    if &protected != base {
        return Err("unpermitted model changes".into());
    }
    let bytes = model.to_bytes();
    if ButterflyV4Model::from_bytes(&bytes)? != model {
        return Err("native state serialization mismatch".into());
    }
    let filename = format!("{arm}-{seed}.uorbfy04");
    fresh(&outdir.join(&filename))?.write_all(&bytes)?;
    let grade = grade(&model, examples)?;
    eprintln!(
        "completed {arm} schedule {seed}, {} TRAIN rows",
        grade.len()
    );
    Ok(
        json!({"arm":arm,"seed":seed,"checkpoint_sha":sha(&bytes),"filename":filename,
        "source_train_serve_equal":true,"protected_weights_equal":true,"model_step":model.step,
        "permitted_weights":weights.hashes(),"train":grade}),
    )
}
fn main() -> Res<()> {
    let args: Vec<_> = std::env::args().collect();
    if args.len() != 4 {
        return Err("usage: train TOKENIZER NCQ_CHECKPOINT NEW_OUTPUT_DIR".into());
    }
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&checked(&args[1], TOKENIZER)?)
        .ok_or("invalid tokenizer")?;
    let base = ButterflyV4Model::from_bytes(&checked(&args[2], BASE)?)?;
    let examples = examples(&tok)?;
    let dir = Path::new(&args[3]);
    fs::create_dir(dir)?;
    let mut steps = fresh(&dir.join("train-steps.jsonl"))?;
    let mut manifest = fresh(&dir.join("endpoints.jsonl"))?;
    let mut models = Vec::new();
    for seed in [11, 29] {
        for arm in ARMS {
            let model = run_arm(&base, &examples, arm, seed, dir, &mut steps)?;
            jsonl(&mut manifest, &model)?;
            models.push(model);
        }
    }
    let receipt = json!({"schema":"ncq-s23-train/v1","base_sha":BASE,"tokenizer_sha":TOKENIZER,"models":models,
        "steps_sha":sha(&fs::read(dir.join("train-steps.jsonl"))?),"lr_q8":8192,"wd_shift":0,"eps":16});
    serde_json::to_writer_pretty(fresh(&dir.join("train-receipt.json"))?, &receipt)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use uor_r4_native_vector::butterfly_rotor::LossKind;
    use uor_r4_native_vector::butterfly_rotor_v4::ButterflyV4Config;
    #[test]
    fn finite_source_is_zero_without_label_and_reaches_trainable_recurrence() -> Res<()> {
        let cfg = ButterflyV4Config {
            vocab: 256,
            dim: 64,
            layers: 2,
            reglu_branches: 1,
            pkm_heads: 4,
            pkm_sub_keys: 4,
            loss_kind: LossKind::HuiBelkinRescaledSquare { pos_weight_k: 64 },
            seed: 33,
        };
        let mut model = ButterflyV4Model::new(cfg)?;
        model.enable_kv_read(71)?;
        let e = Example {
            row: Row {
                id: "fixture".into(),
                split: "fixture",
                task: "fixture",
                article: 0,
                load: 2,
                form: "fixture",
                swapped: false,
                reversed: false,
                side: 0,
                turns: vec![],
                tokens: vec![0, 16, 22, 56, 10, 14, 13],
                actor_steps: vec![],
                value_steps: vec![2, 4],
                values: vec![],
                query_step: 5,
                suffix_step: 5,
                boundary_step: 6,
                expected: vec![],
            },
            steps: vec![1, 2, 3, 4],
            prefix_sha: String::new(),
        };
        let mut served = replay(&model, &e.row)?;
        let mut work = ButterflyV4Grad::zeros_for(&model);
        let (zero, loss) = gradient(&model, &mut work, &served, &e, None, true)?;
        assert_eq!(loss, 0);
        assert!(zero.zero());
        for trunk_permission in [false, true] {
            let mut unchanged = model.clone();
            let mut adam = ButterflyV4AdamState::zeros_for(&unchanged);
            update(
                &mut unchanged,
                &mut adam,
                &mut work,
                &zero,
                trunk_permission,
                9,
            )?;
            assert_eq!(unchanged.step, model.step + 1);
            unchanged.step = model.step;
            assert_eq!(unchanged, model);
        }
        let mut active = None;
        for &address in &e.steps {
            let (local, loss) = gradient(&model, &mut work, &served, &e, Some(address), false)?;
            if loss > 0 {
                let (trunk, same) = gradient(&model, &mut work, &served, &e, Some(address), true)?;
                assert_eq!(same, loss);
                assert!(!local.trunk_nonzero());
                assert_eq!(local.stats()["wq"], trunk.stats()["wq"]);
                assert_eq!(local.stats()["wk"], trunk.stats()["wk"]);
                assert!(trunk.trunk_nonzero());
                active = Some(trunk);
                break;
            }
        }
        let g = active.ok_or("no active synthetic source")?;
        // A mid-prompt projection word invisible to the final query must also be checked.
        served.history[2].q_zmid[0] ^= 1;
        assert!(model
            .accumulate_research_source_grad(
                &e.row.tokens,
                &e.steps,
                None,
                &served.state,
                &served.history,
                &mut work
            )
            .is_err());
        let mut adam = ButterflyV4AdamState::zeros_for(&model);
        let before = Weights::read(&model)?;
        update(&mut model, &mut adam, &mut work, &g, true, 9)?;
        let (q, k, shift, gate) = before.changes(&Weights::read(&model)?);
        assert!(q + k > 0 && shift + gate > 0);
        Ok(())
    }
}
