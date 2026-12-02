//! Retrospective causal interventions on fixed native states. Receives development rows only.
#[path = "../roster.rs"]
mod roster;

use roster::Row;
use serde::Serialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::error::Error;
use std::fs::{self, OpenOptions};
use std::io::{BufWriter, Write};
use std::path::Path;
use uor_r4_native_vector::butterfly_kvread::{
    kv_score, kv_sparsemax, kv_top_k, KvMemory, KV_KEY_DIM,
};
use uor_r4_native_vector::butterfly_rotor_v4::{
    ButterflyV4FastSession, ButterflyV4Model, ButterflyV4Prepared,
};
use uor_r4_tokenizer::ByteBpeTokenizer;

type Word = [i32; KV_KEY_DIM];
type Session = ButterflyV4FastSession;
type Prepared = ButterflyV4Prepared;
type R<T> = Result<T, Box<dyn Error>>;

const NCQ: &str = "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e";
const WICK: &str = "2770e0d00d5ed5dc7b1f1d1e42e667069941ca4a463abc7025e076b7ffb4b66d";
const TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";

fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn prefix(v: &[i32]) -> R<Word> {
    Ok(v.get(..KV_KEY_DIM)
        .ok_or("short native projection")?
        .try_into()?)
}

#[derive(Clone)]
struct Recurrent {
    carry: Vec<Vec<i32>>,
    shift: Vec<Vec<i32>>,
}

enum Parts {
    Carry,
    Shift,
    Both,
}

impl Recurrent {
    fn from_session(s: &Session) -> Self {
        Self {
            carry: s.carry.clone(),
            shift: s.shift_hist.clone(),
        }
    }
    fn implant(&self, session: &mut Session, parts: Parts) {
        if matches!(parts, Parts::Carry | Parts::Both) {
            session.carry.clone_from(&self.carry);
        }
        if matches!(parts, Parts::Shift | Parts::Both) {
            session.shift_hist.clone_from(&self.shift);
        }
    }
}

#[derive(Clone)]
struct Landmark {
    recurrent: Recurrent,
    query: Word,
}

impl Landmark {
    fn from_session(s: &Session) -> R<Self> {
        Ok(Self {
            recurrent: Recurrent::from_session(s),
            query: prefix(&s.kv_last.as_ref().ok_or("missing native cache")?.q_out)?,
        })
    }
}

struct Donor {
    cue: Landmark,
    suffix: Landmark,
    last_query: Word,
    actor_key: [Word; 2],
    original_key: [Word; 2],
}

fn entries(mem: &KvMemory, row: &Row) -> R<[usize; 2]> {
    let find = |side: usize| -> R<usize> {
        let step = row.value_steps[side];
        let i = mem
            .entry_step
            .binary_search(&step)
            .map_err(|_| "value source entry missing")?;
        if i < mem.start || mem.tokens[i] != row.tokens[step] {
            return Err("value token or visibility mismatch".into());
        }
        Ok(i)
    };
    Ok([find(0)?, find(1)?])
}

fn donor(prep: &Prepared, row: &Row) -> R<Donor> {
    let mut s = prep.new_session();
    let mut cue = None;
    let mut suffix = None;
    let mut actor_key = [None, None];
    let mut original_key = [None, None];
    for (t, &id) in row.tokens.iter().enumerate() {
        prep.step_greedy(id, &mut s)?;
        let c = s.kv_last.as_ref().ok_or("missing native source cache")?;
        for j in 0..2 {
            if t == row.actor_steps[j] {
                actor_key[j] = Some(prefix(&c.c_out)?);
            }
            if t.checked_add(1) == Some(row.value_steps[j]) {
                original_key[j] = Some(prefix(&c.c_out)?);
            }
        }
        if t == row.query_step {
            cue = Some(Landmark::from_session(&s)?);
        }
        if t == row.suffix_step {
            suffix = Some(Landmark::from_session(&s)?);
        }
    }
    let e = entries(&s.kv_mem, row)?;
    let original_key = [
        original_key[0].ok_or("missing key A")?,
        original_key[1].ok_or("missing key B")?,
    ];
    if e[0] == e[1] || original_key != [s.kv_mem.keys[e[0]], s.kv_mem.keys[e[1]]] {
        return Err("prior-step source provenance mismatch".into());
    }
    Ok(Donor {
        cue: cue.ok_or("no question cue")?,
        suffix: suffix.ok_or("no suffix")?,
        last_query: prefix(&s.kv_last.as_ref().ok_or("no final cache")?.q_out)?,
        actor_key: [
            actor_key[0].ok_or("no actor A")?,
            actor_key[1].ok_or("no actor B")?,
        ],
        original_key,
    })
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
struct Read {
    // Always relative to the factual target of THIS recipient, including during donor exchange.
    margin: i64,
    rank: usize,
    own_mass: i32,
    partner_mass: i32,
    picked: Vec<usize>,
    picked_scores: Vec<i32>,
    weights: Vec<i32>,
}

fn score(mem: &KvMemory, q: &Word, key_patch: &[Word; 2], e: [usize; 2], side: usize) -> Read {
    let values: Vec<_> = (mem.start..mem.keys.len())
        .map(|i| {
            let k = if i == e[0] {
                &key_patch[0]
            } else if i == e[1] {
                &key_patch[1]
            } else {
                &mem.keys[i]
            };
            kv_score(q, k)
        })
        .collect();
    let own = e[side];
    let other = e[1 - side];
    let own_score = values[own - mem.start];
    let other_score = values[other - mem.start];
    let rank = 1 + values
        .iter()
        .enumerate()
        .filter(|&(i, z)| *z > own_score || (*z == own_score && i + mem.start < own))
        .count();
    let top = kv_top_k(&values);
    let picked: Vec<_> = top.iter().map(|(i, _)| i + mem.start).collect();
    let picked_scores: Vec<_> = top.iter().map(|(_, z)| *z).collect();
    let weights = kv_sparsemax(&picked_scores).0;
    let mass = |key| {
        picked
            .iter()
            .position(|i| *i == key)
            .map(|i| weights[i])
            .unwrap_or(0)
    };
    Read {
        margin: i64::from(own_score) - i64::from(other_score),
        rank,
        own_mass: mass(own),
        partner_mass: mass(other),
        picked,
        picked_scores,
        weights,
    }
}

#[derive(Debug, PartialEq, Eq, Serialize)]
struct Outcome {
    first_id: u16,
    read: Read,
    cursor: Vec<(usize, i32)>,
    gate: i32,
}

fn observe(s: &Session, first_id: u16, row: &Row) -> R<Outcome> {
    let e = entries(&s.kv_mem, row)?;
    let cache = s.kv_last.as_ref().ok_or("missing observer cache")?;
    let q = prefix(&cache.q_out)?;
    let keys = [s.kv_mem.keys[e[0]], s.kv_mem.keys[e[1]]];
    let read = score(&s.kv_mem, &q, &keys, e, row.side);
    if read.picked != cache.picked || read.weights != cache.p || read.picked_scores != cache.z {
        return Err("full sparse read fails native parity".into());
    }
    Ok(Outcome {
        first_id,
        read,
        cursor: cache.cursor.clone(),
        gate: cache.g,
    })
}

fn resume(prep: &Prepared, mut s: Session, row: &Row, cut: usize) -> R<(Session, u16)> {
    let mut next = None;
    for &id in row.tokens.get(cut + 1..).ok_or("invalid cut")? {
        next = Some(prep.step_greedy(id, &mut s)?);
    }
    Ok((s, next.ok_or("cut must precede assistant boundary")?))
}

fn same_state(a: &Session, b: &Session) -> R<()> {
    let ca = a.kv_last.as_ref().ok_or("missing no-op cache")?;
    let cb = b.kv_last.as_ref().ok_or("missing no-op cache")?;
    if a.tokens_seen != b.tokens_seen
        || a.carry != b.carry
        || a.shift_hist != b.shift_hist
        || a.kv_mem != b.kv_mem
        || ca.q_out != cb.q_out
        || ca.c_out != cb.c_out
        || a.last_hidden_coarse_q15() != b.last_hidden_coarse_q15()
        || a.last_hidden_fine_q15() != b.last_hidden_fine_q15()
    {
        return Err("no-op intervention altered native state".into());
    }
    Ok(())
}

fn compact(read: &Read) -> Value {
    json!({"margin":read.margin,"rank":read.rank,"own_mass":read.own_mass,"partner_mass":read.partner_mass})
}

fn apply_recurrent(
    prep: &Prepared,
    row: &Row,
    cut: usize,
    origin: &Session,
    from: &Recurrent,
    parts: Parts,
) -> R<(Session, u16)> {
    let mut patched = origin.clone();
    from.implant(&mut patched, parts);
    resume(prep, patched, row, cut)
}

fn apply_keys(prep: &Prepared, row: &Row, origin: &Session, keys: [Word; 2]) -> R<(Session, u16)> {
    let mut patched = origin.clone();
    let e = entries(&patched.kv_mem, row)?;
    for j in 0..2 {
        patched.kv_mem.keys[e[j]] = keys[j];
    }
    resume(prep, patched, row, row.boundary_step - 1)
}

type Group = (String, usize, String, bool, bool, usize, usize);
fn group(r: &Row) -> Group {
    (
        r.task.to_string(),
        r.load,
        r.form.to_string(),
        r.swapped,
        r.reversed,
        r.side,
        r.article,
    )
}

struct Context<'a> {
    row: &'a Row,
    own: &'a Donor,
    alternate: &'a Donor,
    exchanged: &'a Donor,
    unrelated: &'a Donor,
    unrelated_id: &'a str,
}

fn probe(prep: &Prepared, ctx: Context<'_>) -> R<Value> {
    let Context {
        row,
        own,
        alternate,
        exchanged,
        unrelated,
        unrelated_id,
    } = ctx;
    let mut s = prep.new_session();
    let mut cue = None;
    let mut suffix = None;
    let mut before = None;
    let mut original = None;
    for (t, &id) in row.tokens.iter().enumerate() {
        if t == row.boundary_step {
            before = Some(s.clone());
        }
        let first = prep.step_greedy(id, &mut s)?;
        if t == row.query_step {
            cue = Some(s.clone());
        }
        if t == row.suffix_step {
            suffix = Some(s.clone());
        }
        if t == row.boundary_step {
            original = Some(observe(&s, first, row)?);
        }
    }
    let (cue, suffix, before, baseline) = (
        cue.ok_or("no cue session")?,
        suffix.ok_or("no suffix session")?,
        before.ok_or("no boundary session")?,
        original.ok_or("no baseline")?,
    );
    let mut real = BTreeMap::new();
    for (name, cut, origin, state, part) in [
        (
            "noop_cue",
            row.query_step,
            &cue,
            &own.cue.recurrent,
            Parts::Both,
        ),
        (
            "noop_suffix",
            row.suffix_step,
            &suffix,
            &own.suffix.recurrent,
            Parts::Both,
        ),
        (
            "question_cue_carry",
            row.query_step,
            &cue,
            &alternate.cue.recurrent,
            Parts::Carry,
        ),
        (
            "question_cue_shift",
            row.query_step,
            &cue,
            &alternate.cue.recurrent,
            Parts::Shift,
        ),
        (
            "question_cue_both",
            row.query_step,
            &cue,
            &alternate.cue.recurrent,
            Parts::Both,
        ),
        (
            "question_suffix_both",
            row.suffix_step,
            &suffix,
            &alternate.suffix.recurrent,
            Parts::Both,
        ),
        (
            "unrelated_cue_both",
            row.query_step,
            &cue,
            &unrelated.cue.recurrent,
            Parts::Both,
        ),
    ] {
        let (patched, id) = apply_recurrent(prep, row, cut, origin, state, part)?;
        let obs = observe(&patched, id, row)?;
        if name.starts_with("noop") {
            same_state(&s, &patched)?;
            if obs != baseline {
                return Err("recurrent no-op changed outcome".into());
            }
        }
        real.insert(name, obs);
    }
    for (name, keys) in [
        ("noop_keys", own.original_key),
        ("source_actor_keys", own.actor_key),
        (
            "same_value_swapped_fact_keys",
            [exchanged.original_key[1], exchanged.original_key[0]],
        ),
        ("same_actor_swapped_fact_keys", exchanged.original_key),
        ("unrelated_actor_position_keys", unrelated.original_key),
        (
            "within_passage_exchanged_keys",
            [own.original_key[1], own.original_key[0]],
        ),
    ] {
        let (patched, id) = apply_keys(prep, row, &before, keys)?;
        let obs = observe(&patched, id, row)?;
        let query = prefix(
            &patched
                .kv_last
                .as_ref()
                .ok_or("missing patched cache")?
                .q_out,
        )?;
        if query != own.last_query || patched.kv_mem.tokens != s.kv_mem.tokens {
            return Err("key intervention changed the query or presented token identities".into());
        }
        if name == "within_passage_exchanged_keys" && obs.read.margin != -baseline.read.margin {
            return Err("within-passage two-key exchange did not reverse native margin".into());
        }
        if name == "noop_keys" {
            same_state(&s, &patched)?;
            if obs != baseline {
                return Err("key no-op changed outcome".into());
            }
        }
        real.insert(name, obs);
    }
    let e = entries(&s.kv_mem, row)?;
    let mut read_factorial = BTreeMap::new();
    for (qname, q) in [
        ("cue", &own.cue.query),
        ("suffix", &own.suffix.query),
        ("answer", &own.last_query),
        ("other_answer", &alternate.last_query),
        ("unrelated_answer", &unrelated.last_query),
    ] {
        let mut keyed = BTreeMap::new();
        for (kname, k) in [
            ("value_predecessor", &own.original_key),
            ("source_actor", &own.actor_key),
        ] {
            let result = score(&s.kv_mem, q, k, e, row.side);
            if qname == "answer" && kname == "value_predecessor" && result != baseline.read {
                return Err("factored no-op differs from native boundary read".into());
            }
            keyed.insert(kname, compact(&result));
        }
        read_factorial.insert(qname, keyed);
    }
    Ok(
        json!({"id":row.id,"article":row.article,"task":row.task,"load":row.load,"form":row.form,
        "swapped":row.swapped,"reversed":row.reversed,"side":row.side,
        "target_steps":row.value_steps,"actor_steps":row.actor_steps,
        "cue_step":row.query_step,"suffix_step":row.suffix_step,"answer_step":row.boundary_step,
        "value_entries":e,"unrelated_donor":unrelated_id,"baseline":baseline,
        "native_interventions":real,"fixed_boundary_reads":read_factorial}),
    )
}

fn main() -> R<()> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() != 3 {
        return Err("usage: probe TOKENIZER CHECKPOINT NEW_OUTPUT_JSONL".into());
    }
    let tok_bytes = fs::read(&args[0])?;
    let model_bytes = fs::read(&args[1])?;
    let model_sha = hash(&model_bytes);
    if hash(&tok_bytes) != TOKENIZER || (model_sha != NCQ && model_sha != WICK) {
        return Err("unregistered tokenizer or checkpoint".into());
    }
    let tok =
        ByteBpeTokenizer::from_tokenizer_json_bytes(&tok_bytes).ok_or("tokenizer decode failed")?;
    let rows = roster::rows_for_split(&tok, "dev")?;
    if rows.len() != 192 {
        return Err("expected 192 DEV rows".into());
    }
    let mut index = BTreeMap::new();
    let mut donors = Vec::new();
    let model = ButterflyV4Model::from_bytes(&model_bytes)?;
    let prep = Prepared::from_model(&model)?;
    let output = Path::new(&args[2]);
    let file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(output)?;
    let mut out = BufWriter::new(file);
    for (i, row) in rows.iter().enumerate() {
        if row.boundary_step + 1 != row.tokens.len()
            || row.query_step > row.suffix_step
            || row.suffix_step >= row.boundary_step
            || row.side > 1
            || row.actor_steps.len() != row.load
            || row.value_steps.len() != row.load
            || row.values.len() != row.load
            || !matches!(row.load, 2 | 4)
        {
            return Err("invalid roster landmarks".into());
        }
        if index.insert(group(row), i).is_some() {
            return Err("duplicate design cell".into());
        }
        donors.push(donor(&prep, row)?);
    }
    for (i, row) in rows.iter().enumerate() {
        let k = group(row);
        let mut a = k.clone();
        a.5 = 1 - row.side;
        let a = *index.get(&a).ok_or("missing paired question")?;
        let mut b = k.clone();
        b.3 = !row.swapped;
        let b = *index.get(&b).ok_or("missing assigned-fact donor")?;
        let mut other = k.clone();
        let mut others: Vec<_> = rows
            .iter()
            .filter(|r| {
                r.task == row.task
                    && r.load == row.load
                    && r.form == row.form
                    && r.swapped == row.swapped
                    && r.reversed == row.reversed
                    && r.side == row.side
            })
            .map(|r| r.article)
            .collect();
        others.sort_unstable();
        others.dedup();
        if others.len() < 2 {
            return Err("no distinct article donor".into());
        }
        let where_i = others
            .binary_search(&row.article)
            .map_err(|_| "recipient article missing")?;
        other.6 = others[(where_i + 1) % others.len()];
        let n = *index.get(&other).ok_or("missing unrelated donor")?;
        if row.values[0] != rows[b].values[1]
            || row.values[1] != rows[b].values[0]
            || row.value_steps != rows[a].value_steps
            || row.actor_steps != rows[a].actor_steps
            || row.actor_steps != rows[n].actor_steps
            || row.value_steps != rows[n].value_steps
            || row.query_step != rows[n].query_step
            || row.suffix_step != rows[n].suffix_step
            || row.boundary_step != rows[n].boundary_step
            || donors[i].original_key != donors[a].original_key
        {
            return Err("donor identity or common passage key mismatch".into());
        }
        let measurement = probe(
            &prep,
            Context {
                row,
                own: &donors[i],
                alternate: &donors[a],
                exchanged: &donors[b],
                unrelated: &donors[n],
                unrelated_id: &rows[n].id,
            },
        )?;
        serde_json::to_writer(
            &mut out,
            &json!({"model_sha":model_sha,"measurement":measurement}),
        )?;
        writeln!(out)?;
    }
    out.flush()?;
    out.get_ref().sync_all()?;
    Ok(())
}
