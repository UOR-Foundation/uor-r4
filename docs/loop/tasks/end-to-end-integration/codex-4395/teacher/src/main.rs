//! Read the stock integer writer at each authentic answer-prefix boundary.
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    env,
    error::Error,
    fs,
};
type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[cfg(feature = "cuda")]
#[allow(dead_code)]
#[path = "../../../antigravity-7/butterfly-v4/src/cuda_backend.rs"]
mod stock;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Side {
    id: u64,
    prefix: Vec<u16>,
    expected: Vec<u16>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Pair {
    pair: u64,
    a: Side,
    b: Side,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Roster {
    schema: String,
    pairs: Vec<Pair>,
}
#[derive(Deserialize)]
struct Release {
    schema: String,
    roster_sha256: String,
    teacher_sha256: String,
    gpu_uuid: String,
    eval_go_sha256: String,
}
#[derive(Deserialize)]
struct EvalRelease {
    schema: String,
    gpu_uuid: String,
    cubin_sha256: String,
    checkpoints: std::collections::BTreeMap<String, String>,
}
#[derive(Serialize, Deserialize)]
struct Read {
    id: u64,
    pair: u64,
    assignment: String,
    prefix_sha256: String,
    expected: Vec<u16>,
    predicted: Vec<u16>,
}
#[derive(Serialize, Deserialize)]
struct Trace {
    schema: String,
    release_sha256: String,
    roster_sha256: String,
    eval_go_sha256: String,
    checkpoint_sha256: String,
    arm: String,
    rows: Vec<Read>,
}
#[derive(Deserialize)]
struct ColdRow {
    id: u64,
    prefix_u16le_sha256: String,
    emitted: Vec<u16>,
    stop: String,
}
#[derive(Deserialize)]
struct Cold {
    backend: String,
    release_sha256: String,
    checkpoint_sha256: String,
    rows: Vec<ColdRow>,
}

fn token_content(ids: &[u16]) -> bool {
    ids.iter().all(|id| (2..4096).contains(id))
}

fn complete_answer(ids: &[u16]) -> bool {
    (2..=32).contains(&ids.len()) && ids.last() == Some(&1) && token_content(&ids[..ids.len() - 1])
}

fn valid_stop(row: &ColdRow) -> bool {
    match row.stop.as_str() {
        "eos" => {
            (1..=32).contains(&row.emitted.len())
                && row.emitted.last() == Some(&1)
                && token_content(&row.emitted[..row.emitted.len() - 1])
        }
        "cap" => row.emitted.len() == 32 && token_content(&row.emitted),
        _ => false,
    }
}

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn pinned(path: &str, expected: &str) -> Result<Vec<u8>> {
    let bytes = fs::read(path)?;
    if digest(&bytes) != expected {
        return Err(format!("identity mismatch for {path}").into());
    }
    Ok(bytes)
}
fn prefix_digest(ids: &[u16]) -> String {
    let mut h = Sha256::new();
    for x in ids {
        h.update(x.to_le_bytes())
    }
    format!("{:x}", h.finalize())
}

struct Batch {
    tokens: Vec<u16>,
    mask: Vec<u8>,
    offsets: Vec<u64>,
    lengths: Vec<u32>,
    answers: Vec<std::ops::Range<usize>>,
    reads: Vec<Read>,
}
fn prepare(roster: &Roster) -> Result<Batch> {
    if roster.schema != "uor-v4-full-reply-roster-v1" || roster.pairs.len() != 8 {
        return Err("wrong roster schema or pair count".into());
    }
    let mut b = Batch {
        tokens: vec![],
        mask: vec![],
        offsets: vec![],
        lengths: vec![],
        answers: vec![],
        reads: vec![],
    };
    let mut ids = BTreeSet::new();
    let mut pairs = BTreeSet::new();
    for p in &roster.pairs {
        if p.pair == 0 || !pairs.insert(p.pair) || p.a.expected == p.b.expected {
            return Err("invalid pair identity or identical answers".into());
        }
        for (s, other) in [(&p.a, &p.b), (&p.b, &p.a)] {
            if s.id == 0
                || !ids.insert(s.id)
                || s.prefix.first() != Some(&0)
                || s.prefix.len() < 2
                || s.prefix.len() > 4063
                || s.prefix[1..].iter().any(|x| !(1..4096).contains(x))
            {
                return Err("invalid or duplicate prefix".into());
            }
            for (assignment, expected) in [("own", &s.expected), ("exchanged", &other.expected)] {
                if !complete_answer(expected) {
                    return Err("invalid original answer through EOS".into());
                }
                let start = b.tokens.len();
                b.offsets.push(start as u64);
                b.tokens.extend(&s.prefix);
                b.mask.resize(b.tokens.len(), 0);
                let reply = b.tokens.len();
                b.tokens.extend(expected);
                b.mask.resize(b.tokens.len(), 1);
                b.lengths.push((b.tokens.len() - start) as u32);
                b.answers.push(reply..b.tokens.len());
                b.reads.push(Read {
                    id: s.id,
                    pair: p.pair,
                    assignment: assignment.into(),
                    prefix_sha256: prefix_digest(&s.prefix),
                    expected: expected.clone(),
                    predicted: vec![],
                });
            }
        }
    }
    Ok(b)
}

#[cfg(feature = "cuda")]
fn device(model_bytes: &[u8], b: &Batch, gpu: &str) -> Result<Vec<u16>> {
    use uor_r4_native_vector::butterfly_rotor_v4::{ButterflyV4AdamState, ButterflyV4Model};
    if env::var("CUDA_VISIBLE_DEVICES").as_deref() != Ok(gpu)
        || !gpu.starts_with("GPU-")
        || env::var("CUDA_DISABLE_PTX_JIT").as_deref() != Ok("1")
        || env::var("CUDA_DISABLE_JIT").as_deref() != Ok("1")
        || env::var_os("CUDA_FORCE_PTX_JIT").is_some()
        || env::var_os("CUDA_FORCE_JIT").is_some()
        || digest(stock::gpu::INT_V4_CUBIN_BYTES) != CUBIN
    {
        return Err("device, JIT policy or embedded kernel identity mismatch".into());
    }
    let m = ButterflyV4Model::from_bytes(model_bytes)?;
    if (m.cfg.dim, m.cfg.layers, m.cfg.vocab) != (512, 10, 4096) {
        return Err("wrong model layout".into());
    }
    let engine =
        stock::gpu::CudaV4ButterflyEngine::new(&m, &ButterflyV4AdamState::zeros(m.cfg), 1, 1)?;
    let (_, greedy) = engine.eval_records(&b.tokens, &b.mask, &b.offsets, &b.lengths, false)?;
    Ok(greedy)
}
#[cfg(not(feature = "cuda"))]
fn device(_: &[u8], _: &Batch, _: &str) -> Result<Vec<u16>> {
    Err("CUDA feature required".into())
}

const CUBIN: &str = "1fe03bac04c8b3b07e506c4e212a6cc70534a7ec1f5f619eeabcec14fac49df5";
const PARENT: &str = "7d364328d18fe79adb4ca0644ad848116eb8156a0851d6818aa3899cf6ee8cb8";

fn read(go: &str, pin: &str, eval_go: &str, roster: &str, arm: &str, model: &str) -> Result<Trace> {
    let r: Release = serde_json::from_slice(&pinned(go, pin)?)?;
    let e: EvalRelease = serde_json::from_slice(&pinned(eval_go, &r.eval_go_sha256)?)?;
    if r.schema != "uor-r4.4395-teacher-release/1"
        || e.schema != "uor-r4.4390-eval-release/1"
        || e.gpu_uuid != r.gpu_uuid
        || e.cubin_sha256 != CUBIN
        || e.checkpoints.get("frozen").map(String::as_str) != Some(PARENT)
        || !["frozen", "true", "exchanged"].contains(&arm)
        || r.teacher_sha256 != digest(&fs::read(env::current_exe()?)?)
    {
        return Err("release mismatch".into());
    }
    let cp = e.checkpoints.get(arm).ok_or("missing arm")?;
    let mut b = prepare(&serde_json::from_slice(&pinned(roster, &r.roster_sha256)?)?)?;
    let ids = device(&pinned(model, cp)?, &b, &r.gpu_uuid)?;
    if ids.len() != b.tokens.len() {
        return Err("device output length mismatch".into());
    }
    for (row, range) in b.reads.iter_mut().zip(b.answers) {
        row.predicted = ids[range].to_vec();
        if row.predicted.iter().any(|x| !(1..4096).contains(x)) {
            return Err("invalid device greedy ID".into());
        }
    }
    Ok(Trace {
        schema: "uor-r4.4395-teacher-trace/1".into(),
        release_sha256: pin.into(),
        roster_sha256: r.roster_sha256,
        eval_go_sha256: r.eval_go_sha256,
        checkpoint_sha256: cp.clone(),
        arm: arm.into(),
        rows: b.reads,
    })
}

#[derive(Default, Serialize)]
struct Counts {
    replies: usize,
    targets: usize,
    correct: usize,
    first_correct: usize,
    interior_targets: usize,
    interior_correct: usize,
    eos_correct: usize,
    all_teacher_correct: usize,
    common_history_steps_verified: usize,
}
fn add(c: &mut Counts, teacher: &Read, cold: &ColdRow) -> Result<()> {
    let n = teacher.expected.len();
    if teacher.id != cold.id
        || teacher.prefix_sha256 != cold.prefix_u16le_sha256
        || !complete_answer(&teacher.expected)
        || teacher.predicted.len() != n
        || !teacher.predicted.iter().all(|id| (1..4096).contains(id))
        || !valid_stop(cold)
    {
        return Err("invalid cold/teacher row or stop".into());
    }
    for ((&gold, &pred), &emitted) in teacher
        .expected
        .iter()
        .zip(&teacher.predicted)
        .zip(&cold.emitted)
    {
        if pred != emitted {
            return Err("cold and teacher choices differ under identical history".into());
        }
        c.common_history_steps_verified += 1;
        if gold != emitted {
            break;
        }
    }
    let correct = teacher
        .expected
        .iter()
        .zip(&teacher.predicted)
        .filter(|(x, y)| x == y)
        .count();
    c.replies += 1;
    c.targets += n;
    c.correct += correct;
    c.all_teacher_correct += usize::from(correct == n);
    let first = usize::from(teacher.predicted[0] == teacher.expected[0]);
    let end = usize::from(teacher.predicted[n - 1] == 1);
    c.first_correct += first;
    c.eos_correct += end;
    c.interior_targets += n - 2;
    c.interior_correct += correct - first - end;
    Ok(())
}

fn verify(trace: &Trace, cold: &Cold, batch: Batch) -> Result<BTreeMap<String, Counts>> {
    if trace.schema != "uor-r4.4395-teacher-trace/1"
        || trace.eval_go_sha256 != cold.release_sha256
        || trace.checkpoint_sha256 != cold.checkpoint_sha256
        || cold.backend != "ordinary-uor-chat"
        || !["frozen", "true", "exchanged"].contains(&trace.arm.as_str())
        || trace.rows.len() != batch.reads.len()
    {
        return Err("cold/teacher identity mismatch".into());
    }
    let mut cold_by_id = BTreeMap::new();
    for row in &cold.rows {
        if cold_by_id.insert(row.id, row).is_some() {
            return Err("duplicate cold reply".into());
        }
    }
    let mut counts = BTreeMap::<String, Counts>::new();
    for (row, truth) in trace.rows.iter().zip(batch.reads) {
        if (
            row.id,
            row.pair,
            &row.assignment,
            &row.expected,
            &row.prefix_sha256,
        ) != (
            truth.id,
            truth.pair,
            &truth.assignment,
            &truth.expected,
            &truth.prefix_sha256,
        ) {
            return Err("teacher row identity mismatch".into());
        }
        let capture = cold_by_id.get(&row.id).ok_or("missing cold reply")?;
        add(
            counts.entry(row.assignment.clone()).or_default(),
            row,
            capture,
        )?;
    }
    Ok(counts)
}

fn main() -> Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    let value=match args.as_slice() {
        [cmd,g,h,e,r,a,m] if cmd=="capture"=>serde_json::to_value(read(g,h,e,r,a,m)?)?,
        [cmd,t,h,file,pin,roster] if cmd=="verify"=>{
            let trace:Trace=serde_json::from_slice(&pinned(t,h)?)?;
            let cold:Cold=serde_json::from_slice(&pinned(file,pin)?)?;
            let b=prepare(&serde_json::from_slice(&pinned(roster,&trace.roster_sha256)?)?)?;
            let counts = verify(&trace, &cold, b)?;
            serde_json::json!({"arm":trace.arm,"trace_sha256":h,"ordinary_sha256":pin,"by_assignment":counts})
        },
        _=>return Err("capture GO GO_SHA EVAL_GO ROSTER ARM MODEL | verify TRACE TRACE_SHA ORDINARY ORDINARY_SHA ROSTER".into())
    };
    println!("{}", serde_json::to_string(&value)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prior_assistant_eos_and_following_prompt_stay_masked_in_both_assignments() {
        let roster = Roster {
            schema: "uor-v4-full-reply-roster-v1".into(),
            pairs: (1..=8)
                .map(|pair| Pair {
                    pair,
                    a: Side {
                        id: 2 * pair - 1,
                        prefix: vec![0, 2, 1, 3],
                        expected: vec![4, 1],
                    },
                    b: Side {
                        id: 2 * pair,
                        prefix: vec![0, 5, 1, 3],
                        expected: vec![6, 7, 1],
                    },
                })
                .collect(),
        };
        let batch = prepare(&roster).unwrap();
        assert_eq!(&batch.offsets[..4], &[0, 6, 13, 20]);
        assert_eq!(&batch.lengths[..4], &[6, 7, 7, 6]);
        assert_eq!(&batch.answers[..4], &[4..6, 10..13, 17..20, 24..26]);
        assert_eq!(
            &batch.tokens[..13],
            &[0, 2, 1, 3, 4, 1, 0, 2, 1, 3, 6, 7, 1]
        );
        for (index, reply) in batch.answers.iter().enumerate() {
            let prompt = batch.offsets[index] as usize..reply.start;
            assert!(batch.mask[prompt].iter().all(|&mask| mask == 0));
            assert!(batch.mask[reply.clone()].iter().all(|&mask| mask == 1));
            assert_eq!(batch.tokens[reply.end - 1], 1);
        }
    }

    #[test]
    fn diagnostic_keeps_own_eos_and_checks_the_first_mistake() {
        let r = Read {
            id: 1,
            pair: 1,
            assignment: "own".into(),
            prefix_sha256: "h".into(),
            expected: vec![2, 4, 1],
            predicted: vec![2, 5, 1],
        };
        let mut c = ColdRow {
            id: 1,
            prefix_u16le_sha256: "h".into(),
            emitted: vec![2, 5, 1],
            stop: "eos".into(),
        };
        let mut stats = Counts::default();
        add(&mut stats, &r, &c).unwrap();
        assert_eq!(
            (
                stats.correct,
                stats.common_history_steps_verified,
                stats.all_teacher_correct
            ),
            (2, 2, 0)
        );
        c.emitted[1] = 6;
        assert!(add(&mut Counts::default(), &r, &c).is_err());
    }

    #[test]
    fn rejects_invalid_tokens_or_stops_even_after_history_diverges() {
        let r = Read {
            id: 1,
            pair: 1,
            assignment: "own".into(),
            prefix_sha256: "h".into(),
            expected: vec![2, 4, 1],
            predicted: vec![3, 5, 1],
        };
        let mut cold = ColdRow {
            id: 1,
            prefix_u16le_sha256: "h".into(),
            emitted: vec![3; 32],
            stop: "cap".into(),
        };
        assert!(add(&mut Counts::default(), &r, &cold).is_ok());
        for invalid in [0, 1, 4096] {
            cold.emitted[2] = invalid;
            assert!(add(&mut Counts::default(), &r, &cold).is_err());
        }
        cold.emitted[2] = 3;
        cold.id = 2;
        assert!(add(&mut Counts::default(), &r, &cold).is_err());
        cold.id = 1;
        cold.emitted = vec![3, 1, 1];
        cold.stop = "eos".into();
        assert!(add(&mut Counts::default(), &r, &cold).is_err());
    }
}
