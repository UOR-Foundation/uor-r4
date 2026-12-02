//! Native D84 development experiment. The prepared read receives only ordinary token IDs.
mod fit;
mod gradients;
#[path = "../../../ncq-001s/s22/src/replay.rs"]
mod replay;
use replay::{population, replay, Record, Trace};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{BufWriter, Write},
    path::Path,
};
use uor_r4_native_vector::{
    butterfly_kvread::{kv_score, kv_sparsemax, kv_top_k, KvReadGrad, KvStepCache, KV_KEY_DIM},
    butterfly_rotor_v4::{ButterflyV4Model, ButterflyV4Prepared, KvAdamStateV4},
};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};
type Res<T> = Result<T, Box<dyn std::error::Error>>;
const D: usize = KV_KEY_DIM;
const MODEL: &str = "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e";
const TOK: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const NAMES: [[&str; 2]; 3] = [
    ["Adela", "Alaric"],
    ["Nathan", "Truman"],
    ["Brett", "Erica"],
];
// Each adjacent pair of articles keeps both actors but exchanges which value each one carries.
const VALUES: [&str; 12] = [
    "arrow", "balloon", "balloon", "arrow", "rod", "penny", "penny", "rod", "kayak", "nail",
    "nail", "kayak",
];
fn passage(i: usize, reversed: bool) -> String {
    let a = usize::from(reversed);
    let names = NAMES[i / 2];
    format!(
        "{} carried the {}. {} carried the {}.",
        names[a],
        VALUES[2 * i + a],
        names[1 - a],
        VALUES[2 * i + 1 - a]
    )
}
fn text(i: usize, side: usize, reversed: bool) -> String {
    format!(
        "{} What did {} carry?",
        passage(i, reversed),
        NAMES[i / 2][side]
    )
}
fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn emit(out: &mut impl Write, v: Value) -> Res<()> {
    serde_json::to_writer(&mut *out, &v)?;
    writeln!(out)?;
    Ok(())
}

fn read_scores(t: &Trace) -> Res<(i32, i32, usize, usize, i32)> {
    let c = t.history.last().ok_or("missing last read")?;
    let q = c.q_out[..D].try_into()?;
    let score = |i: usize| kv_score(q, &t.mem.keys[i]);
    let g = score(t.gold);
    let p = score(t.partner);
    let outranks = |i: usize| score(i) > g || (score(i) == g && i < t.gold);
    let rank = 1 + t.source_entries.iter().filter(|&&i| outranks(i)).count();
    let full = 1
        + (t.mem.start..t.mem.keys.len())
            .filter(|&i| outranks(i))
            .count();
    let mass = c
        .picked
        .iter()
        .position(|&i| i == t.gold)
        .map_or(0, |i| c.p[i]);
    Ok((g, p, rank, full, mass))
}
fn margins(m: &ButterflyV4Model, rows: &[Record]) -> Res<Vec<i64>> {
    let p = ButterflyV4Prepared::from_model(m)?;
    rows.iter()
        .map(|r| {
            let (a, b, _, _, _) = read_scores(&replay(&p, r))?;
            Ok(i64::from(a) - i64::from(b))
        })
        .collect()
}
fn inspect(
    m: &ButterflyV4Model,
    rows: &[Record],
    arm: &str,
    stage: &str,
    out: &mut impl Write,
) -> Res<(usize, usize)> {
    let p = ButterflyV4Prepared::from_model(m)?;
    let mut n = 0;
    let mut pairs = 0;
    for pair in rows.chunks_exact(2) {
        let mut signed = [0i64; 2];
        let mut values = Vec::new();
        for (side, r) in pair.iter().enumerate() {
            if side != r.side || r.article != pair[0].article || r.reversed != pair[0].reversed {
                return Err("unaligned pair".into());
            }
            let (g, b, rank, full, mass) = read_scores(&replay(&p, r))?;
            signed[side] = i64::from(g) - i64::from(b);
            n += usize::from(rank == 1);
            values.push(json!({"gold_score":g,"partner_score":b,"passage_rank":rank,"memory_rank":full,"sparse_mass":mass}));
        }
        let reciprocal = signed.iter().all(|v| *v > 0);
        pairs += usize::from(reciprocal);
        emit(
            out,
            json!({"event":"pair","arm":arm,"stage":stage,"article":NAMES[pair[0].article/2],"swapped_facts":pair[0].article%2==1,"reversed":pair[0].reversed,"signed":signed,"interaction_twice":signed[0]+signed[1],"bias_twice":signed[0]-signed[1],"reciprocal":reciprocal,"rows":values}),
        )?;
    }
    Ok((n, pairs))
}
fn verify_reloaded(a: &ButterflyV4Model, b: &ButterflyV4Model, rows: &[Record]) -> Res<usize> {
    let left = ButterflyV4Prepared::from_model(a)?;
    let right = ButterflyV4Prepared::from_model(b)?;
    let mut checked = 0;
    for r in rows {
        let mut s = left.new_session();
        let mut t = right.new_session();
        for &id in &r.tokens {
            let x = left.step_greedy(id, &mut s)?;
            let y = right.step_greedy(id, &mut t)?;
            if x != y
                || s.carry != t.carry
                || s.shift_hist != t.shift_hist
                || s.kv_last != t.kv_last
                || s.kv_mem != t.kv_mem
            {
                return Err("serialized ordinary forward diverged".into());
            }
            checked += 1;
        }
    }
    Ok(checked)
}
fn main() -> Res<()> {
    let a: Vec<_> = std::env::args().collect();
    if a.len() != 4 {
        return Err("usage: ncq001s24 TOKENIZER ORIGINAL_MODEL NEW_OUTPUT_DIRECTORY".into());
    }
    let tokb = fs::read(&a[1])?;
    let raw = fs::read(&a[2])?;
    if sha(&tokb) != TOK || sha(&raw) != MODEL {
        return Err("input hash mismatch".into());
    }
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&tokb).ok_or("invalid tokenizer")?;
    let orig = ButterflyV4Model::from_bytes(&raw)?;
    let outdir = Path::new(&a[3]);
    fs::create_dir(outdir)?;
    let mut log = BufWriter::new(
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(outdir.join("observations.jsonl"))?,
    );
    let train = population(&tok, 0, 2);
    gradients::historical(&orig, &train[..4], &mut log)?;
    emit(&mut log, json!({"event":"historical_checked"}))?;
    log.flush()?;
    let mut endpoints = vec![];
    for sign in [1, -1] {
        let arm = if sign == 1 { "correct" } else { "exchanged" };
        let (m, n) = fit::run(&orig, &train, sign, arm, &mut log)?;
        let bytes = m.to_bytes();
        let file = outdir.join(format!("{arm}.uorbfy04"));
        fs::write(&file, &bytes)?;
        let loaded = ButterflyV4Model::from_bytes(&fs::read(file)?)?;
        if loaded.to_bytes() != bytes
            || margins(&m, &train)? != margins(&loaded, &train)?
            || gradients::other(&orig)? != gradients::other(&loaded)?
        {
            return Err("endpoint round trip or scope mismatch".into());
        }
        emit(
            &mut log,
            json!({"event":"endpoint","arm":arm,"steps":n,"identical_prompt_steps":verify_reloaded(&m,&loaded,&train)?,"sha256":sha(&bytes),"projection_sha":gradients::weight_hash(&loaded)?}),
        )?;
        endpoints.push((arm, loaded));
    }
    // Transfer data are constructed only after both fit endpoints are final.
    let dev = population(&tok, 2, 6);
    for (arm, m) in std::iter::once(("frozen", &orig)).chain(endpoints.iter().map(|(a, m)| (*a, m)))
    {
        inspect(m, &train, arm, "fit-end", &mut log)?;
        inspect(m, &dev, arm, "transfer", &mut log)?;
    }
    if orig.to_bytes() != raw || sha(&fs::read(&a[2])?) != MODEL || sha(&fs::read(&a[1])?) != TOK {
        return Err("original input changed".into());
    }
    emit(
        &mut log,
        json!({"event":"finished","original_sha":MODEL,"tokenizer_sha":TOK}),
    )?;
    log.flush()?;
    Ok(())
}
