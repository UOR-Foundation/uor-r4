//! Regrade TRAIN endpoint margins, verify native checkpoint custody and per-update receipts.
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fs,
    path::Path,
};
#[allow(dead_code)]
#[path = "../src/roster.rs"]
mod roster;
use uor_r4_native_vector::{
    butterfly_kvread::{kv_score, KV_KEY_DIM},
    butterfly_rotor::ButterflyLinear,
    butterfly_rotor_v4::{ButterflyV4Model, ButterflyV4Prepared},
};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};
type Res<T> = Result<T, Box<dyn Error>>;
const ARMS: [&str; 7] = [
    "local",
    "trunk",
    "odd",
    "local_exchanged",
    "trunk_exchanged",
    "zero",
    "frozen",
];
const BASE: &str = "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e";
fn hash(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn grouped(m: &ButterflyV4Model) -> Res<Value> {
    fn digest<'a>(v: impl Iterator<Item = &'a i16>) -> String {
        let mut h = Sha256::new();
        for x in v {
            h.update(x.to_le_bytes());
        }
        format!("{:x}", h.finalize())
    }
    let lin = |l: &ButterflyLinear| {
        digest(
            l.b_in
                .shears
                .iter()
                .chain(&l.diag_q12)
                .chain(&l.b_out.shears),
        )
    };
    let kv = m.kv.as_ref().ok_or("missing native reader")?;
    Ok(json!({"wq":lin(&kv.wq),"wk":lin(&kv.wk),
        "shift_mix":digest(m.layers.iter().flat_map(|l|&l.shift_mix_q15)),
        "gate_bias":digest(m.layers.iter().flat_map(|l|&l.gate_bias_q15))}))
}
struct Input {
    row: roster::Row,
    prefix_sha: String,
    candidates: Vec<usize>,
}
fn surfaces(tok: &ByteBpeTokenizer) -> Res<BTreeMap<String, Input>> {
    let protocol = DialogueProtocol::literal_roles_v2(tok)?;
    let enc = protocol.bind(tok)?;
    let mut out = BTreeMap::new();
    for row in roster::rows_for_split(tok, "train")?
        .into_iter()
        .filter(|r| r.task == "actor" && r.form == "literal" && r.load == 2)
    {
        let msg: Vec<_> = row
            .turns
            .iter()
            .map(|t| Message {
                role: "user",
                content: t,
            })
            .collect();
        let mut candidates = Vec::new();
        for i in 0..row.load {
            let (p, range) = enc.encode_assistant_prefix_with_user_range(&msg[..=i]);
            let range = range.ok_or("source missing")?;
            check(
                p.tokens[..range.end]
                    .iter()
                    .copied()
                    .eq(row.tokens[..range.end].iter().map(|&x| u32::from(x))),
                "partial token mismatch",
            )?;
            candidates.extend(range);
        }
        let prefix_sha = hash(
            &row.tokens
                .iter()
                .flat_map(|t| t.to_le_bytes())
                .collect::<Vec<_>>(),
        );
        out.insert(
            row.id.clone(),
            Input {
                row,
                prefix_sha,
                candidates,
            },
        );
    }
    check(out.len() == 16, "TRAIN surface incomplete")?;
    Ok(out)
}
fn regrade(prep: &ButterflyV4Prepared, input: &Input, r: &Value) -> Res<()> {
    let row = &input.row;
    check(
        r["article"] == row.article
            && r["reversed"] == row.reversed
            && r["swapped"] == row.swapped
            && r["side"] == row.side,
        "TRAIN grade metadata mismatch",
    )?;
    let mut s = prep.new_session();
    for &id in &row.tokens {
        prep.step_greedy(id, &mut s)?;
    }
    let q = s.kv_last.as_ref().ok_or("no final cache")?.q_out[..KV_KEY_DIM].try_into()?;
    let scores: BTreeMap<_, _> = s
        .kv_mem
        .entry_step
        .iter()
        .copied()
        .zip(&s.kv_mem.keys)
        .filter(|(step, _)| input.candidates.binary_search(step).is_ok())
        .map(|(step, k)| (step, kv_score(q, k)))
        .collect();
    check(
        scores.len() == input.candidates.len(),
        "TRAIN source occurrence missing",
    )?;
    let target = row.value_steps[row.side];
    let gold = scores[&target];
    let other = scores[&row.value_steps[1 - row.side]];
    let rank = 1 + scores
        .iter()
        .filter(|&(&t, &v)| v > gold || (v == gold && t < target))
        .count();
    check(
        r["gold_score"] == gold && r["partner_score"] == other && r["rank"] == rank,
        "checkpoint grade replay mismatch",
    )
}
fn u(v: &Value) -> Res<u64> {
    v.as_u64().ok_or_else(|| "missing unsigned integer".into())
}
fn string(v: &Value) -> Res<&str> {
    v.as_str().ok_or_else(|| "missing string".into())
}
fn check(ok: bool, msg: &str) -> Res<()> {
    if ok {
        Ok(())
    } else {
        Err(msg.to_owned().into())
    }
}
fn scrub(m: &mut ButterflyV4Model, base: &ButterflyV4Model, trunk: bool) -> Res<()> {
    let k = m.kv.as_mut().ok_or("no candidate KV")?;
    let orig = base.kv.as_ref().ok_or("no original KV")?;
    k.wq.clone_from(&orig.wq);
    k.wk.clone_from(&orig.wk);
    if trunk {
        for (l, b) in m.layers.iter_mut().zip(&base.layers) {
            l.gate_bias_q15.clone_from(&b.gate_bias_q15);
            l.shift_mix_q15.clone_from(&b.shift_mix_q15);
        }
    }
    m.step = base.step;
    Ok(())
}
fn main() -> Res<()> {
    let args: Vec<_> = std::env::args().collect();
    if args.len() != 4 {
        return Err("usage: audit_train ORIGINAL_MODEL TOKENIZER COMPLETED_RUN_DIR".into());
    }
    let bytes = fs::read(&args[1])?;
    check(hash(&bytes) == BASE, "wrong base")?;
    let base = ButterflyV4Model::from_bytes(&bytes)?;
    let tb = fs::read(&args[2])?;
    let tokenizer_sha = hash(&tb);
    check(
        tokenizer_sha == "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377",
        "wrong tokenizer",
    )?;
    let inputs =
        surfaces(&ByteBpeTokenizer::from_tokenizer_json_bytes(&tb).ok_or("bad tokenizer")?)?;
    let initial = grouped(&base)?;
    let dir = Path::new(&args[3]);
    let receipt: Value = serde_json::from_slice(&fs::read(dir.join("train-receipt.json"))?)?;
    let raw = fs::read(dir.join("train-steps.jsonl"))?;
    check(
        receipt["base_sha"] == BASE
            && receipt["steps_sha"] == hash(&raw)
            && receipt["tokenizer_sha"] == tokenizer_sha,
        "receipt hash mismatch",
    )?;
    let lines: Vec<Value> = std::str::from_utf8(&raw)?
        .lines()
        .map(serde_json::from_str)
        .collect::<Result<_, _>>()?;
    let models = receipt["models"].as_array().ok_or("no endpoints")?;
    check(
        models.len() == 14 && lines.len() == 224,
        "incomplete factorial grid",
    )?;
    let mut schedule = BTreeMap::new();
    let mut baselines = vec![];
    for seed in [11, 29] {
        let mut first = BTreeMap::new();
        for arm in ARMS {
            let trunk = arm.starts_with("trunk");
            let inert = matches!(arm, "zero" | "frozen");
            let is_cell = |v: &&Value| v["arm"] == arm && v["seed"] == seed;
            let events: Vec<_> = lines.iter().filter(is_cell).collect();
            check(events.len() == 16, "missing updates")?;
            let ids: Vec<_> = events
                .iter()
                .map(|v| string(&v["id"]))
                .collect::<Res<_>>()?;
            check(
                ids.iter().collect::<BTreeSet<_>>().len() == 16,
                "duplicate TRAIN update",
            )?;
            check(
                schedule.entry(seed).or_insert_with(|| ids.clone()) == &ids,
                "arm schedule differs",
            )?;
            let mut words = [0; 4];
            for (n, e) in events.iter().enumerate() {
                let input = inputs
                    .get(string(&e["id"])?)
                    .ok_or("unregistered update row")?;
                let row = &input.row;
                let side = if arm.ends_with("exchanged") {
                    1 - row.side
                } else {
                    row.side
                };
                let target = (!inert).then_some(row.value_steps[side]);
                check(
                    e["gold_step"] == json!(target)
                        && e["prefix_sha"] == input.prefix_sha
                        && e["candidate_steps"] == json!(input.candidates),
                    "training row identity or labels mismatch",
                )?;
                check(
                    e["step"] == (n + 1) && e["source_train_serve_equal"] == true,
                    "sequence or replay mismatch",
                )?;
                if n > 0 {
                    check(
                        e["before"] == events[n - 1]["after"],
                        "weights do not form a chain",
                    )?;
                } else {
                    check(
                        e["before"] == initial,
                        "initial weights differ from original model",
                    )?;
                }
                for (i, name) in ["wq", "wk", "shift_mix", "gate_bias"].iter().enumerate() {
                    let moved = u(&e["changed_words"][name])?;
                    check(
                        (e["before"][name] == e["after"][name]) == (moved == 0),
                        "movement digest inconsistent",
                    )?;
                    if inert || (i >= 2 && !trunk) {
                        check(
                            moved == 0 && e["applied_gradient"][name]["nonzero"] == 0,
                            "masked update or gradient",
                        )?;
                    }
                    words[i] += moved;
                }
            }
            if trunk {
                check(words[2] + words[3] > 0, "trunk parameter did not move")?;
            }
            first.insert(arm, events[0]);
            let endpoint: Vec<_> = models.iter().filter(is_cell).collect();
            check(endpoint.len() == 1, "ambiguous endpoint")?;
            let e = endpoint[0];
            let file = format!("{arm}-{seed}.uorbfy04");
            check(e["filename"] == file, "unexpected endpoint name")?;
            let bytes = fs::read(dir.join(&file))?;
            check(
                e["checkpoint_sha"] == hash(&bytes),
                "checkpoint SHA mismatch",
            )?;
            let mut model = ButterflyV4Model::from_bytes(&bytes)?;
            let final_groups = grouped(&model)?;
            check(
                final_groups == events[15]["after"] && final_groups == e["permitted_weights"],
                "final checksum chain differs from candidate file",
            )?;
            let prep = ButterflyV4Prepared::from_model(&model)?;
            check(
                model.step
                    == if arm == "frozen" {
                        base.step
                    } else {
                        base.step + 16
                    },
                "wrong optimizer clock",
            )?;
            if inert {
                model.step = base.step;
                check(model == base, "zero/frozen parameters differ")?;
            }
            scrub(&mut model, &base, trunk)?;
            check(model == base, "out-of-scope native weight movement")?;
            let grades = e["train"].as_array().ok_or("missing TRAIN grades")?;
            check(grades.len() == 16, "wrong TRAIN grade denominator")?;
            if inert {
                baselines.push(grades);
            }
            let mut primary: BTreeMap<u64, Vec<bool>> = BTreeMap::new();
            let mut rank1 = 0;
            let mut grade_ids = BTreeSet::new();
            for r in grades {
                let id = string(&r["id"])?;
                check(grade_ids.insert(id), "duplicate grade ID")?;
                regrade(&prep, inputs.get(id).ok_or("unknown grade row")?, r)?;
                let m = r["gold_score"].as_i64().ok_or("gold")?
                    - r["partner_score"].as_i64().ok_or("partner")?;
                check(r["margin"] == m, "margin wrong")?;
                primary.entry(u(&r["article"])?).or_default().push(m > 0);
                rank1 += usize::from(r["rank"] == 1);
            }
            check(
                primary.len() == 2 && primary.values().all(|p| p.len() == 8),
                "wrong article grouping",
            )?;
            println!(
                "{}",
                json!({"arm":arm,"seed":seed,"strict_train_articles":primary.values().filter(|p|p.iter().all(|&v|v)).count(),
                "train_articles":2,"train_positive_margins":primary.values().flatten().filter(|&&v|v).count(),"train_rank_one":rank1,"train_rows":16,
                "changed_word_operations":{"wq":words[0],"wk":words[1],"shift_mix":words[2],"gate_bias":words[3]}})
            );
        }
        for key in ["wq", "wk"] {
            let gold = &first["local"]["input_gradient"][key];
            let exchanged = &first["local_exchanged"]["input_gradient"][key];
            check(
                first["odd"]["input_gradient"][key] == *gold
                    && first["trunk"]["input_gradient"][key] == *gold,
                "initial aligned gradients differ under matched initialization",
            )?;
            check(
                first["trunk_exchanged"]["input_gradient"][key] == *exchanged
                    && first["odd"]["exchanged_same_state"]["grad"][key] == *exchanged,
                "initial exchanged gradients differ under matched initialization",
            )?;
        }
    }
    check(
        schedule[&11].iter().eq(schedule[&29].iter().rev()),
        "schedules must be reverses",
    )?;
    check(
        baselines.windows(2).all(|p| p[0] == p[1]),
        "zero and frozen grade mismatch",
    )?;
    Ok(())
}
