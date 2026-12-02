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
    butterfly_rotor::{ButterflyLinear, ButterflyLinearGrad},
    butterfly_rotor_v4::{ButterflyV4Model, ButterflyV4Prepared},
    source_credit::{kv_backward_step_with_source_credit, source_credit},
};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};
const D: usize = KV_KEY_DIM;
const EPOCHS: [usize; 5] = [0, 1, 2, 4, 8];
const SEEDS: [u64; 3] = [11, 23, 37];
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
fn update_lin(
    l: &mut ButterflyLinear,
    g: &ButterflyLinearGrad,
    m: &mut LinMom,
    lr: i32,
    seed: u64,
) {
    // Q8 AdamW moments / exact integer stochastic rounding, scoped WQ/WK only.
    update_slice(
        &mut l.b_in.shears,
        &g.b_in,
        &mut m.a,
        &mut m.va,
        lr,
        seed,
        32767,
        false,
    );
    update_slice(
        &mut l.diag_q12,
        &g.diag_q12,
        &mut m.d,
        &mut m.vd,
        lr,
        seed ^ 2,
        16384,
        true,
    );
    update_slice(
        &mut l.b_out.shears,
        &g.b_out,
        &mut m.b,
        &mut m.vb,
        lr,
        seed ^ 3,
        32767,
        false,
    );
}
fn isqrt_u64(x: u64) -> u64 {
    let mut rem = 0u64;
    let mut root = 0u64;
    for shift in (0..32).rev() {
        root <<= 1;
        rem = (rem << 2) | ((x >> (shift * 2)) & 3);
        let candidate = (root << 1) + 1;
        if rem >= candidate {
            rem -= candidate;
            root += 1;
        }
    }
    root
}
fn splitmix(mut x: u64) -> u64 {
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
    x ^ (x >> 31)
}
fn update_slice(
    w: &mut [i16],
    g: &[i64],
    mom: &mut [i32],
    v: &mut [u64],
    lr_q8: i32,
    seed: u64,
    cap: i32,
    is_diag: bool,
) {
    assert_eq!(w.len(), g.len());
    assert_eq!(w.len(), mom.len());
    assert_eq!(w.len(), v.len());
    for i in 0..w.len() {
        let gi = g[i].clamp(-(1i64 << 28), 1i64 << 28);
        let m = (7i64 * i64::from(mom[i]) + gi) / 8;
        let vv = (63u64.wrapping_mul(v[i]).wrapping_add((gi * gi) as u64)) / 64;
        mom[i] = m as i32;
        v[i] = vv;
        let den = isqrt_u64(vv) + 16;
        let lr = if is_diag { (lr_q8 >> 3).max(1) } else { lr_q8 };
        let ratio = (m * i64::from(lr)) / (den.max(1) as i64);
        let d = ratio.clamp(-4 * i64::from(lr), 4 * i64::from(lr));
        let sign = if d < 0 { -1 } else { 1 };
        let absolute = d.unsigned_abs();
        let base = (absolute / 256) as i64;
        let residue = absolute % 256;
        let round = base + i64::from(u8::from((splitmix(seed ^ (i as u64)) & 255) < residue));
        w[i] = (i64::from(w[i]) - sign * round).clamp(-i64::from(cap), i64::from(cap)) as i16;
    }
}
struct LinMom {
    a: Vec<i32>,
    va: Vec<u64>,
    d: Vec<i32>,
    vd: Vec<u64>,
    b: Vec<i32>,
    vb: Vec<u64>,
}
impl LinMom {
    fn new(l: &ButterflyLinear) -> Self {
        Self {
            a: vec![0; l.b_in.shears.len()],
            va: vec![0; l.b_in.shears.len()],
            d: vec![0; l.diag_q12.len()],
            vd: vec![0; l.diag_q12.len()],
            b: vec![0; l.b_out.shears.len()],
            vb: vec![0; l.b_out.shears.len()],
        }
    }
}
fn shuffled(seed: u64, epoch: usize, n: usize) -> Vec<usize> {
    let mut ids: Vec<usize> = (0..n).collect();
    let mut state = seed ^ ((epoch as u64 + 1).wrapping_mul(0x9e3779b97f4a7c15));
    for j in (1..n).rev() {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        ids.swap(j, state as usize % (j + 1));
    }
    ids
}
fn train_step(
    m: &mut ButterflyV4Model,
    mq: &mut LinMom,
    mk: &mut LinMom,
    r: &Record,
    arm: &str,
    seed: u64,
) {
    if arm == "disabled" {
        return;
    }
    let (grad, _) = grad_for(m, r, arm == "exchanged");
    let kv = m.kv.as_mut().unwrap();
    update_lin(&mut kv.wq, &grad.wq, mq, 8192, seed);
    update_lin(&mut kv.wk, &grad.wk, mk, 8192, seed ^ 7);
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
#[derive(Clone, Serialize, Deserialize)]
struct Selection {
    arm: String,
    seed: u64,
    epoch: usize,
    wq: ButterflyParams,
    wk: ButterflyParams,
    dev: Grade,
    parameter_hash: String,
}
#[derive(Clone, Serialize, Deserialize)]
struct ButterflyParams {
    a: Vec<i16>,
    d: Vec<i16>,
    b: Vec<i16>,
}
impl ButterflyParams {
    fn from(l: &ButterflyLinear) -> Self {
        Self {
            a: l.b_in.shears.clone(),
            d: l.diag_q12.clone(),
            b: l.b_out.shears.clone(),
        }
    }
    fn apply(&self, l: &mut ButterflyLinear) {
        assert_eq!(self.a.len(), l.b_in.shears.len());
        assert_eq!(self.b.len(), l.b_out.shears.len());
        assert_eq!(self.d.len(), l.diag_q12.len());
        l.b_in.shears.clone_from(&self.a);
        l.diag_q12.clone_from(&self.d);
        l.b_out.shears.clone_from(&self.b);
    }
}
#[derive(Serialize, Deserialize)]
struct Seal {
    schema: String,
    code_sha: String,
    roster_sha: String,
    checkpoint_sha: String,
    tokenizer_sha: String,
    train_articles: usize,
    dev_articles: usize,
    test_articles: usize,
    choices: Vec<Selection>,
}
fn apply_params(m: &mut ButterflyV4Model, c: &Selection) {
    let k = m.kv.as_mut().unwrap();
    c.wq.apply(&mut k.wq);
    c.wk.apply(&mut k.wk);
    assert_eq!(digest_parameters(m), c.parameter_hash);
}
fn choose(train: &[Record], dev: &[Record], orig: &ButterflyV4Model) -> Vec<Selection> {
    let mut out = vec![];
    let clean = other_parameters_digest(orig);
    for &seed in &SEEDS {
        for arm in ["aligned", "exchanged", "disabled"] {
            let mut m = orig.clone();
            let kv = m.kv.as_ref().unwrap();
            let mut mq = LinMom::new(&kv.wq);
            let mut mk = LinMom::new(&kv.wk);
            let mut candidates = vec![(0usize, m.clone(), grade(&m, dev))];
            for epoch in 1..=8 {
                for idx in shuffled(seed, epoch, train.len()) {
                    train_step(
                        &mut m,
                        &mut mq,
                        &mut mk,
                        &train[idx],
                        arm,
                        seed ^ ((epoch as u64) << 32) ^ idx as u64,
                    );
                }
                assert_eq!(
                    other_parameters_digest(&m),
                    clean,
                    "native trunk and lexical head were modified"
                );
                if EPOCHS.contains(&epoch) {
                    candidates.push((epoch, m.clone(), grade(&m, dev)));
                }
            }
            let chosen = candidates
                .iter()
                .max_by(|a, b| {
                    (a.2.reciprocal, a.2.rank1, a.2.top8)
                        .cmp(&(b.2.reciprocal, b.2.rank1, b.2.top8))
                        .then_with(|| b.2.mean_rank.total_cmp(&a.2.mean_rank))
                        .then_with(|| b.0.cmp(&a.0))
                })
                .unwrap();
            let selected = &chosen.1;
            let kv = selected.kv.as_ref().unwrap();
            let hash = digest_parameters(selected);
            if arm == "disabled" {
                assert_eq!(hash, digest_parameters(orig));
            }
            println!(
                "{}",
                json!({"split":"dev","arm":arm,"seed":seed,"chosen_epoch":chosen.0,"grade":chosen.2,"updated_weights":hash!=digest_parameters(orig)})
            );
            out.push(Selection {
                arm: arm.to_owned(),
                seed,
                epoch: chosen.0,
                wq: ButterflyParams::from(&kv.wq),
                wk: ButterflyParams::from(&kv.wk),
                dev: chosen.2.clone(),
                parameter_hash: hash,
            });
        }
    }
    out
}
fn main() {
    let args: Vec<String> = std::env::args().collect();
    assert_eq!(
        args.len(),
        6,
        "usage: ncq-s21 train|test TOKENIZER CHECKPOINT SOURCE SCRATCH"
    );
    let mode = &args[1];
    let tokbytes = fs::read(&args[2]).unwrap();
    let ckbytes = fs::read(&args[3]).unwrap();
    assert_eq!(
        sha(&tokbytes),
        "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
    );
    assert_eq!(
        sha(&ckbytes),
        "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
    );
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&tokbytes).unwrap();
    let orig = ButterflyV4Model::from_bytes(&ckbytes).unwrap();
    let code_sha = sha(&fs::read(&args[4]).unwrap());
    let roster_sha = all_roster_digest();
    let scratch = Path::new(&args[5]);
    fs::create_dir_all(scratch).unwrap();
    let sealpath = scratch.join("TRAIN-DEV-LOCK.json");
    match mode.as_str() {
        "train" => {
            assert!(!sealpath.exists(), "existing training lock: no refit");
            let train = population(&tok, 0, TRAIN);
            let dev = population(&tok, TRAIN, TRAIN + DEV);
            assert_eq!((train.len(), dev.len()), (72, 24));
            let base_dev = grade(&orig, &dev);
            println!("{}", json!({"split":"dev","arm":"frozen","grade":base_dev}));
            let choices = choose(&train, &dev, &orig);
            let seal = Seal {
                schema: "ncq001s21/1".into(),
                code_sha,
                roster_sha,
                checkpoint_sha: sha(&ckbytes),
                tokenizer_sha: sha(&tokbytes),
                train_articles: TRAIN,
                dev_articles: DEV,
                test_articles: TOTAL - TRAIN - DEV,
                choices,
            };
            let mut bytes = serde_json::to_vec_pretty(&seal).unwrap();
            bytes.push(b'\n');
            fs::OpenOptions::new()
                .create_new(true)
                .write(true)
                .open(&sealpath)
                .unwrap()
                .write_all(&bytes)
                .unwrap();
            println!(
                "{}",
                json!({"stage":"sealed","sha256":sha(&bytes),"choices":seal.choices.len(),"roster":seal.roster_sha})
            );
        }
        "test" => {
            let bytes = fs::read(&sealpath).expect("train/dev must seal before TEST");
            let seal: Seal = serde_json::from_slice(&bytes).unwrap();
            assert_eq!(seal.schema, "ncq001s21/1");
            assert_eq!(seal.code_sha, code_sha);
            assert_eq!(seal.roster_sha, roster_sha);
            assert_eq!(
                (seal.train_articles, seal.dev_articles, seal.test_articles),
                (TRAIN, DEV, TOTAL - TRAIN - DEV)
            );
            assert_eq!(seal.checkpoint_sha, sha(&ckbytes));
            assert_eq!(seal.tokenizer_sha, sha(&tokbytes));
            assert_eq!(seal.choices.len(), 9);
            fs::OpenOptions::new()
                .create_new(true)
                .write(true)
                .open(scratch.join("TEST-OPENED.lock"))
                .expect("TEST already opened")
                .write_all(sha(&bytes).as_bytes())
                .unwrap();
            let test = population(&tok, TRAIN + DEV, TOTAL);
            assert_eq!(test.len(), 24);
            println!(
                "{}",
                json!({"split":"test","arm":"frozen","grade":grade(&orig,&test)})
            );
            for c in seal.choices {
                let mut m = orig.clone();
                apply_params(&mut m, &c);
                assert_eq!(other_parameters_digest(&m), other_parameters_digest(&orig));
                println!(
                    "{}",
                    json!({"split":"test","arm":c.arm,"seed":c.seed,"epoch":c.epoch,"grade":grade(&m,&test),"parameters_differ_from_frozen":digest_parameters(&m)!=digest_parameters(&orig)})
                );
            }
            println!(
                "{}",
                json!({"stage":"test_consumed","manifest_sha":sha(&bytes)})
            );
        }
        _ => panic!("mode must be train or test"),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn distinct_roster() {
        use std::collections::BTreeSet;
        assert_eq!(ACTORS.iter().collect::<BTreeSet<_>>().len(), 60);
        assert_eq!(VALUES.iter().collect::<BTreeSet<_>>().len(), 60);
        assert_ne!(all_roster_digest(), "");
    }
    #[test]
    fn integer_root() {
        for x in [0, 1, 2, 3, 4, 15, 16, 17, 1 << 30, u64::MAX] {
            let r = isqrt_u64(x);
            assert!(u128::from(r) * u128::from(r) <= u128::from(x));
            assert!(u128::from(r + 1) * u128::from(r + 1) > u128::from(x));
        }
    }
}
