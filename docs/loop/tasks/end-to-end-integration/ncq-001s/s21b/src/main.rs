//! NCQ-001S.21 bounded original-address optimizer research (no serving change).
mod roster;
use roster::*;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{fs, io::Write, path::Path};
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
const D: usize = KV_KEY_DIM;
fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn locate(hay: &[u16], needle: &[u16]) -> usize {
    assert!(!needle.is_empty());
    let hits: Vec<_> = hay
        .windows(needle.len())
        .enumerate()
        .filter(|(_, v)| *v == needle)
        .map(|(i, _)| i)
        .collect();
    assert_eq!(hits.len(), 1, "source answer occurrence must be unique");
    hits[0]
}
#[derive(Clone)]
struct Record {
    article: usize,
    side: usize,
    reversed: bool,
    tokens: Vec<u16>,
    source_end: usize,
    gold_step: usize,
    partner_step: usize,
}
fn tokenized(tok: &ByteBpeTokenizer, i: usize, side: usize, reversed: bool) -> Record {
    let proto = DialogueProtocol::literal_roles_v2(tok).unwrap();
    let enc = proto.bind(tok).unwrap();
    let z = text(i, side, reversed);
    let out = enc.encode_assistant_prefix(&[Message {
        role: "user",
        content: &z,
    }]);
    assert_eq!(out.special_token_occurrences, 0);
    let tokens: Vec<u16> = out
        .tokens
        .iter()
        .map(|&x| u16::try_from(x).unwrap())
        .collect();
    assert_eq!(&tokens[..4], &[0, 55, 2728, 28]);
    let source: Vec<u16> = tok
        .encode(&format!(" {}", passage(i, reversed)))
        .into_iter()
        .map(|x| u16::try_from(x).unwrap())
        .collect();
    let source_end = source.len() + 4;
    assert_eq!(&tokens[4..source_end], source);
    let answer = |word: &str| {
        let needle: Vec<u16> = tok
            .encode(&format!(" {word}"))
            .into_iter()
            .map(|x| u16::try_from(x).unwrap())
            .collect();
        assert_eq!(
            needle.len(),
            1,
            "S21 source values must be single BPE tokens"
        );
        4 + locate(&tokens[4..source_end], &needle)
    };
    let gold_step = answer(VALUES[2 * i + side]);
    let partner_step = answer(VALUES[2 * i + 1 - side]);
    assert_ne!(gold_step, partner_step);
    Record {
        article: i,
        side,
        reversed,
        tokens,
        source_end,
        gold_step,
        partner_step,
    }
}
#[derive(Clone)]
struct Trace {
    mem: uor_r4_native_vector::butterfly_kvread::KvMemory,
    history: Vec<KvStepCache>,
    source_entries: Vec<usize>,
    gold: usize,
    partner: usize,
}
fn replay(prep: &ButterflyV4Prepared, r: &Record) -> Trace {
    let mut s = prep.new_session();
    let mut history = vec![];
    for &id in &r.tokens {
        prep.step_greedy(id, &mut s).unwrap();
        history.push(s.kv_last.as_ref().unwrap().clone());
    }
    let query = history.last().unwrap();
    let q: &[i32; D] = query.q_out[..D].try_into().unwrap();
    let scores: Vec<_> = (s.kv_mem.start..s.kv_mem.keys.len())
        .map(|j| kv_score(q, &s.kv_mem.keys[j]))
        .collect();
    let selected = kv_top_k(&scores);
    assert_eq!(
        selected
            .iter()
            .map(|&(j, _)| j + s.kv_mem.start)
            .collect::<Vec<_>>(),
        query.picked
    );
    assert_eq!(
        selected.iter().map(|&(_, z)| z).collect::<Vec<_>>(),
        query.z
    );
    assert_eq!(kv_sparsemax(&query.z).0, query.p);
    let source_entries: Vec<_> = (s.kv_mem.start..s.kv_mem.keys.len())
        .filter(|&e| {
            let t = s.kv_mem.entry_step[e];
            t >= 4 && t < r.source_end
        })
        .collect();
    let get = |step| {
        source_entries
            .iter()
            .copied()
            .find(|&e| s.kv_mem.entry_step[e] == step)
            .unwrap()
    };
    let gold = get(r.gold_step);
    let partner = get(r.partner_step);
    assert_eq!(s.kv_mem.tokens[gold], r.tokens[r.gold_step]);
    assert_eq!(s.kv_mem.tokens[partner], r.tokens[r.partner_step]);
    for &e in &source_entries {
        let t = s.kv_mem.entry_step[e];
        assert_eq!(&s.kv_mem.keys[e][..], &history[t - 1].c_out[..D]);
    }
    Trace {
        mem: s.kv_mem,
        history,
        source_entries,
        gold,
        partner,
    }
}
fn grad_for(m: &ButterflyV4Model, record: &Record, exchanged: bool) -> (KvReadGrad, i64) {
    let prep = ButterflyV4Prepared::from_model(m).unwrap();
    let trace = replay(&prep, record);
    let target = if exchanged { trace.partner } else { trace.gold };
    let last = trace.history.last().unwrap();
    let credit = source_credit(&trace.mem, last, target, &trace.source_entries).unwrap();
    let mut grads = KvReadGrad::zeros_for(m.kv.as_ref().unwrap());
    let mut backward = KvBackState::new(trace.history.len(), m.cfg.dim);
    for t in (0..trace.history.len()).rev() {
        let mut dx = vec![0; m.cfg.dim];
        kv_backward_step_with_source_credit(
            m.kv.as_ref().unwrap(),
            &trace.mem,
            &trace.history[t],
            &mut dx,
            None,
            &mut backward,
            &mut grads,
            if t + 1 == trace.history.len() {
                Some(&credit)
            } else {
                None
            },
        )
        .unwrap();
    }

    (grads, credit.loss)
}
fn grade_one(m: &ButterflyV4Model, r: &Record) -> (usize, i64, bool) {
    let prep = ButterflyV4Prepared::from_model(m).unwrap();
    let trace = replay(&prep, r);
    let last = trace.history.last().unwrap();
    let q: &[i32; D] = last.q_out[..D].try_into().unwrap();
    let scores: Vec<_> = trace
        .source_entries
        .iter()
        .map(|&e| kv_score(q, &trace.mem.keys[e]))
        .collect();
    let gi = trace
        .source_entries
        .iter()
        .position(|&e| e == trace.gold)
        .unwrap();
    let pi = trace
        .source_entries
        .iter()
        .position(|&e| e == trace.partner)
        .unwrap();
    let g = scores[gi];
    let other = scores[pi];
    let rank = 1 + scores
        .iter()
        .enumerate()
        .filter(|&(j, &z)| z > g || (z == g && j < gi))
        .count();
    (rank, i64::from(g) - i64::from(other), rank <= 8)
}
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Grade {
    reciprocal: usize,
    rank1: usize,
    top8: usize,
    mean_rank: f64,
    articles: usize,
    questions: usize,
}
fn grade(m: &ButterflyV4Model, r: &[Record]) -> Grade {
    let mut rank1 = 0;
    let mut top8 = 0;
    let mut reciprocal = 0;
    let mut rank_sum = 0usize;
    assert_eq!(r.len() % 4, 0);
    for block in r.chunks_exact(4) {
        assert!(block.iter().all(|x| x.article == block[0].article));
        assert_eq!(
            (
                block[0].reversed,
                block[1].reversed,
                block[2].reversed,
                block[3].reversed
            ),
            (false, false, true, true)
        );
        assert_eq!(
            (block[0].side, block[1].side, block[2].side, block[3].side),
            (0, 1, 0, 1)
        );
        let mut good = [false; 4];
        for (j, row) in block.iter().enumerate() {
            let (rank, margin, in8) = grade_one(m, row);
            rank_sum += rank;
            rank1 += usize::from(rank == 1);
            top8 += usize::from(in8);
            good[j] = margin > 0;
        }
        reciprocal += usize::from(good.iter().all(|&v| v));
    }
    Grade {
        reciprocal,
        rank1,
        top8,
        mean_rank: rank_sum as f64 / r.len() as f64,
        articles: r.len() / 4,
        questions: r.len(),
    }
}
fn digest_parameters(m: &ButterflyV4Model) -> String {
    let k = m.kv.as_ref().unwrap();
    let mut bytes = Vec::new();
    for l in [&k.wq, &k.wk] {
        for &w in l
            .b_in
            .shears
            .iter()
            .chain(&l.diag_q12)
            .chain(&l.b_out.shears)
        {
            bytes.extend_from_slice(&w.to_le_bytes());
        }
    }
    sha(&bytes)
}
fn other_parameters_digest(m: &ButterflyV4Model) -> String {
    let mut c = m.clone();
    let kv = c.kv.as_mut().unwrap();
    kv.wq.b_in.shears.fill(0);
    kv.wq.b_out.shears.fill(0);
    kv.wq.diag_q12.fill(0);
    kv.wk.b_in.shears.fill(0);
    kv.wk.b_out.shears.fill(0);
    kv.wk.diag_q12.fill(0);
    c.step = 0;
    sha(&c.to_bytes())
}
fn train_step(
    m: &mut ButterflyV4Model,
    adam: &mut KvAdamStateV4,
    r: &Record,
    exchanged: bool,
    seed: u64,
) -> uor_r4_native_vector::Result<(i64, String, String)> {
    let before = digest_parameters(m);
    let other = other_parameters_digest(m);
    let (grad, hinge) = grad_for(m, r, exchanged);
    m.apply_research_source_wq_wk_step(&grad, adam, 8192, 20, 16, seed)?;
    assert_eq!(other, other_parameters_digest(m), "only WQ/WK may change");
    Ok((hinge, before, digest_parameters(m)))
}
fn population(tok: &ByteBpeTokenizer, start: usize, end: usize) -> Vec<Record> {
    let mut out = Vec::new();
    for article in start..end {
        for reversed in [false, true] {
            for side in [0, 1] {
                out.push(tokenized(tok, article, side, reversed));
            }
        }
    }
    out
}
fn all_roster_digest() -> String {
    let mut lines = vec![];
    for i in 0..TOTAL {
        for reversed in [false, true] {
            for side in [0, 1] {
                lines.push(format!(
                    "{}|{}|{}|{}|{}|{}|{}",
                    split(i),
                    i,
                    u8::from(reversed),
                    side,
                    ACTORS[2 * i + side],
                    VALUES[2 * i + side],
                    text(i, side, reversed)
                ));
            }
        }
    }
    sha(lines.join("\n").as_bytes())
}
fn main() -> uor_r4_native_vector::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    assert_eq!(
        args.len(),
        5,
        "usage: s21b TOKENIZER CHECKPOINT SOURCE_PATH OUTPUT_DIR"
    );
    let tokbytes = fs::read(&args[1]).unwrap();
    let ckbytes = fs::read(&args[2]).unwrap();
    assert_eq!(
        sha(&tokbytes),
        "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
    );
    assert_eq!(
        sha(&ckbytes),
        "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
    );
    let original = ButterflyV4Model::from_bytes(&ckbytes).unwrap();
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&tokbytes).unwrap();
    let source_sha = sha(&fs::read(&args[3]).unwrap());
    let outdir = Path::new(&args[4]);
    fs::create_dir_all(outdir).unwrap();
    let evidence = outdir.join("S21B-ONE-ARTICLE.jsonl");
    let mut f = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&evidence)
        .expect("S21b cannot overwrite evidence");
    let original_other = other_parameters_digest(&original);
    let data = population(&tok, 0, 1);
    assert_eq!(data.len(), 4);
    let baseline = grade(&original, &data);
    writeln!(f,"{}",json!({"event":"baseline","grade":baseline,"roster_sha":all_roster_digest(),"source_sha":source_sha})).unwrap();
    for arm in ["correct", "exchanged", "disabled"] {
        let mut model = original.clone();
        let mut adam = KvAdamStateV4::zeros(original.cfg.dim);
        let first = digest_parameters(&model);
        for step in 0..4u64 {
            let row = &data[(step as usize) % 4];
            let (hinge, prev, next) = if arm == "disabled" {
                (0i64, digest_parameters(&model), digest_parameters(&model))
            } else {
                train_step(
                    &mut model,
                    &mut adam,
                    row,
                    arm == "exchanged",
                    0x5342_0021 ^ step,
                )?
            };
            assert_eq!(original_other, other_parameters_digest(&model));
            let result = grade(&model, &data);
            let changed = first != digest_parameters(&model);
            writeln!(f,"{}",json!({"event":"step","arm":arm,"step":step+1,"hinge":hinge,"prev_parameter_sha":prev,"next_parameter_sha":next,"parameter_changed_from_frozen":changed,"grade":result,"original_non_wq_wk_unchanged":true})).unwrap();
        }
    }
    let unchanged = original.to_bytes() == ckbytes;
    assert!(unchanged);
    println!(
        "{}",
        json!({"stage":"complete","records":13,"original_checkpoint_unchanged":true,"evidence_sha":sha(&fs::read(&evidence).unwrap())})
    );
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dataset_distinct() {
        use std::collections::BTreeSet;
        assert_eq!(ACTORS.iter().collect::<BTreeSet<_>>().len(), 60);
        assert_eq!(VALUES.iter().collect::<BTreeSet<_>>().len(), 60);
    }
}
