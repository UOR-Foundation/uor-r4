mod experiment;
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs,
    io::{BufWriter, Write},
    path::Path,
};
use uor_r4_native_vector::{
    butterfly_kvread::{kv_score, kv_sparsemax, kv_top_k, KvStepCache, KV_KEY_DIM},
    butterfly_rotor_v4::{ButterflyV4FastSession, ButterflyV4Model, ButterflyV4Prepared},
};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};
type Res<T> = Result<T, Box<dyn std::error::Error>>;
const D: usize = KV_KEY_DIM;
const ORIGINAL: &str = "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e";
const TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const RECORD: &str = "bab471e1f418bdd527956573b61d6991c08b5c3108482e417634e0d437e27af9";
fn sha(x: &[u8]) -> String {
    format!("{:x}", Sha256::digest(x))
}
fn pinned(path: &str, expected: &str) -> Res<Vec<u8>> {
    let x = fs::read(path)?;
    if sha(&x) != expected {
        return Err(format!("wrong digest for {path}").into());
    }
    Ok(x)
}
fn log(w: &mut impl Write, v: Value) -> Res<()> {
    serde_json::to_writer(&mut *w, &v)?;
    writeln!(w)?;
    Ok(())
}
#[derive(Deserialize)]
struct Vectors {
    n: Vec<i32>,
    q: Vec<i32>,
    k: Vec<i32>,
}
#[derive(Deserialize)]
struct Writer {
    actor: String,
    value: String,
    source_actor_end_step: usize,
    source_value_step: usize,
    writer_step: usize,
    source_token_id: u16,
    source_actor_end: Vectors,
    writer: Vectors,
    native_source_score: i32,
    full_memory_rank: usize,
    native_sparse_weight: i32,
}
#[derive(Deserialize)]
struct Row {
    article: usize,
    reversed: bool,
    swapped_assignment: bool,
    side: usize,
    writers: [Writer; 2],
    query_actor_end_step: usize,
    question_mark_step: usize,
    assistant_end_step: usize,
    prompt_token_count: usize,
    same_final_subtoken_id: u16,
    native_gold_margin: i64,
    question_after_actor: Vectors,
    question_after_mark: Vectors,
    question_assistant_end: Vectors,
}
type Id = (usize, bool, bool, usize);
struct Point {
    s: ButterflyV4FastSession,
    next: u16,
}
impl Point {
    fn c(&self) -> Res<&KvStepCache> {
        self.s.kv_last.as_ref().ok_or("no KV observation".into())
    }
}
struct Case {
    r: Row,
    ids: Vec<u16>,
    points: BTreeMap<usize, Point>,
    entries: [usize; 2],
}
impl Case {
    fn id(&self) -> Id {
        (
            self.r.article,
            self.r.reversed,
            self.r.swapped_assignment,
            self.r.side,
        )
    }
    fn point(&self, i: usize) -> Res<&Point> {
        self.points.get(&i).ok_or("stage missing".into())
    }
    fn final_point(&self) -> Res<&Point> {
        self.point(self.r.assistant_end_step)
    }
    fn steps(&self, write: bool, actor: usize) -> (usize, usize) {
        if write {
            let w = &self.r.writers[actor];
            (w.source_actor_end_step, w.writer_step)
        } else {
            (self.r.query_actor_end_step, self.r.assistant_end_step)
        }
    }
}
type Cases = BTreeMap<Id, Case>;
fn get(all: &Cases, id: Id) -> Res<&Case> {
    all.get(&id).ok_or("required counterfactual absent".into())
}
fn range64(v: &[i32]) -> Res<&[i32; D]> {
    v.get(..D)
        .ok_or("short vector")?
        .try_into()
        .map_err(Into::into)
}
fn check_vectors(c: &KvStepCache, v: &Vectors) -> Res<()> {
    if range64(&c.n)?.as_slice() != v.n
        || range64(&c.q_out)?.as_slice() != v.q
        || range64(&c.c_out)?.as_slice() != v.k
    {
        return Err("archived 64D vector mismatch".into());
    }
    Ok(())
}
pub struct Grade {
    scores: [i32; 2],
    ranks: [usize; 2],
    masses: [i32; 2],
    picked: Vec<usize>,
    z: Vec<i32>,
    mass: Vec<i32>,
}
impl Grade {
    fn margin(&self, side: usize) -> i64 {
        i64::from(self.scores[side]) - i64::from(self.scores[1 - side])
    }
}
fn grade(
    mem: &uor_r4_native_vector::butterfly_kvread::KvMemory,
    entries: [usize; 2],
    keys: [&[i32; D]; 2],
    q: &[i32; D],
) -> Res<Grade> {
    let all: Vec<_> = (mem.start..mem.keys.len())
        .map(|e| {
            let k = if e == entries[0] {
                keys[0]
            } else if e == entries[1] {
                keys[1]
            } else {
                &mem.keys[e]
            };
            kv_score(q, k)
        })
        .collect();
    let top = kv_top_k(&all);
    let picked: Vec<_> = top.iter().map(|(e, _)| e + mem.start).collect();
    let z: Vec<_> = top.iter().map(|(_, s)| *s).collect();
    let (mass, _) = kv_sparsemax(&z);
    let scores = entries.map(|e| all[e - mem.start]);
    let ranks = std::array::from_fn(|a| {
        1 + all
            .iter()
            .enumerate()
            .filter(|(e, s)| **s > scores[a] || (**s == scores[a] && *e + mem.start < entries[a]))
            .count()
    });
    let masses = entries.map(|e| picked.iter().position(|&p| p == e).map_or(0, |p| mass[p]));
    Ok(Grade {
        scores,
        ranks,
        masses,
        picked,
        z,
        mass,
    })
}
fn load_case(prep: &ButterflyV4Prepared, tok: &ByteBpeTokenizer, r: Row) -> Res<Case> {
    let first = usize::from(r.reversed);
    let a = &r.writers[first];
    let b = &r.writers[1 - first];
    let msg = format!(
        "{} carried the {}. {} carried the {}. What did {} carry?",
        a.actor, a.value, b.actor, b.value, r.writers[r.side].actor
    );
    let protocol = DialogueProtocol::literal_roles_v2(tok)?;
    let enc = protocol.bind(tok)?;
    let msg = [Message {
        role: "user",
        content: &msg,
    }];
    let prefix = enc.encode_assistant_prefix(&msg);
    let ids: Vec<_> = prefix
        .tokens
        .into_iter()
        .map(u16::try_from)
        .collect::<Result<_, _>>()?;
    if prefix.special_token_occurrences != 0
        || ids.len() != r.prompt_token_count
        || r.assistant_end_step + 1 != ids.len()
        || r.query_actor_end_step >= r.assistant_end_step
    {
        return Err("invalid original prefix".into());
    }
    let mut s = prep.new_session();
    let mut points = BTreeMap::new();
    for (i, &id) in ids.iter().enumerate() {
        let next = prep.step_greedy(id, &mut s)?;
        if [
            r.query_actor_end_step,
            r.question_mark_step,
            r.assistant_end_step,
        ]
        .contains(&i)
            || r.writers
                .iter()
                .any(|w| w.source_actor_end_step == i || w.writer_step == i)
        {
            points.insert(i, Point { s: s.clone(), next });
        }
    }
    let mut entries = [0; 2];
    for (a, w) in r.writers.iter().enumerate() {
        if ids[w.source_value_step] != w.source_token_id
            || w.writer_step + 1 != w.source_value_step
            || ids[w.source_actor_end_step] != r.same_final_subtoken_id
        {
            return Err("writer provenance drift".into());
        }
        entries[a] = s
            .kv_mem
            .entry_step
            .iter()
            .position(|&i| i == w.source_value_step)
            .ok_or("missing source")?;
    }
    let c = Case {
        r,
        ids,
        points,
        entries,
    };
    let out = c.final_point()?.c()?;
    let q = range64(&out.q_out)?;
    let keys = [&s.kv_mem.keys[entries[0]], &s.kv_mem.keys[entries[1]]];
    let g = grade(&s.kv_mem, entries, keys, q)?;
    if g.margin(c.r.side) != c.r.native_gold_margin
        || g.picked != out.picked
        || g.z != out.z
        || g.mass != out.p
    {
        return Err("ordinary native read mismatch".into());
    }
    for (i, w) in c.r.writers.iter().enumerate() {
        let late = c.point(w.writer_step)?.c()?;
        check_vectors(c.point(w.source_actor_end_step)?.c()?, &w.source_actor_end)?;
        check_vectors(late, &w.writer)?;
        if range64(&late.c_out)? != keys[i]
            || g.scores[i] != w.native_source_score
            || g.ranks[i] != w.full_memory_rank
            || g.masses[i] != w.native_sparse_weight
        {
            return Err("original writer/grade mismatch".into());
        }
    }
    for (i, v) in [
        (c.r.query_actor_end_step, &c.r.question_after_actor),
        (c.r.question_mark_step, &c.r.question_after_mark),
        (c.r.assistant_end_step, &c.r.question_assistant_end),
    ] {
        check_vectors(c.point(i)?.c()?, v)?;
    }
    Ok(c)
}
fn main() -> Res<()> {
    let a: Vec<_> = std::env::args().collect();
    if a.len() != 5 {
        return Err(
            "usage: ncq-causal-transport TOKENIZER MODEL PUBLIC_S25_JSONL NEW_DIRECTORY".into(),
        );
    }
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&pinned(&a[1], TOKENIZER)?)
        .ok_or("invalid tokenizer")?;
    let raw = pinned(&a[2], ORIGINAL)?;
    let m = ButterflyV4Model::from_bytes(&raw)?;
    let prep = ButterflyV4Prepared::from_model(&m)?;
    fs::create_dir(&a[4])?;
    let mut file = BufWriter::new(fs::File::create_new(
        Path::new(&a[4]).join("transport.jsonl"),
    )?);
    let archived = pinned(&a[3], RECORD)?;
    let mut cases = Cases::new();
    for line in std::str::from_utf8(&archived)?.lines() {
        let c = load_case(&prep, &tok, serde_json::from_str(line)?)?;
        if cases.insert(c.id(), c).is_some() {
            return Err("duplicate case".into());
        }
    }
    if cases.len() != 56 {
        return Err("incomplete crossing".into());
    }
    for c in cases.values() {
        let id = c.id();
        log(
            &mut file,
            json!({"event":"case","id":id,"names":c.r.writers.iter().map(|w|&w.actor).collect::<Vec<_>>(),"values":c.r.writers.iter().map(|w|&w.value).collect::<Vec<_>>(),"ordinary_first_id":c.final_point()?.next,"baseline_scores":c.r.writers.iter().map(|w|w.native_source_score).collect::<Vec<_>>(),"steps":[c.steps(true,0),c.steps(true,1),c.steps(false,c.r.side)]}),
        )?;
        experiment::intervene(&prep, c, &cases, &mut file)?;
        experiment::recover(c, &cases, &mut file)?;
        experiment::contrast(&m, c, &cases, &mut file)?;
    }
    if m.to_bytes() != raw
        || sha(&fs::read(&a[2])?) != ORIGINAL
        || sha(&fs::read(&a[1])?) != TOKENIZER
    {
        return Err("source artifact changed".into());
    }
    log(
        &mut file,
        json!({"event":"complete","count":cases.len(),"model":ORIGINAL,"tokenizer":TOKENIZER,"s25":RECORD}),
    )?;
    file.flush()?;
    Ok(())
}
