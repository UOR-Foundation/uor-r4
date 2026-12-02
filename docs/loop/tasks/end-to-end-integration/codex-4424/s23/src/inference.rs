use crate::{hash, DynResult};
use serde::Serialize;
use uor_r4_native_vector::{
    butterfly_kvread::{kv_score, kv_sparsemax, kv_top_k, KV_KEY_DIM},
    butterfly_rotor_v4::{ButterflyV4FastSession, ButterflyV4Prepared},
};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};

pub const CAP: usize = 32;

pub fn prefix(tok: &ByteBpeTokenizer, turns: &[String]) -> DynResult<Vec<u16>> {
    if turns.is_empty() || turns.iter().any(|turn| turn.trim().is_empty()) {
        return Err("empty ordinary user turns".into());
    }
    let proto = DialogueProtocol::literal_roles_v2(tok)?;
    let enc = proto.bind(tok)?;
    let messages: Vec<_> = turns
        .iter()
        .map(|content| Message {
            role: "user",
            content,
        })
        .collect();
    let (enc, _) = enc.encode_assistant_prefix_with_user_range(&messages);
    if enc.emitted_turns != turns.len()
        || enc.special_token_occurrences != 0
        || enc.tokens.contains(&proto.eos_id)
        || enc.tokens.len() > 32768
    {
        return Err("invalid ordinary per-turn prefix".into());
    }
    Ok(enc
        .tokens
        .into_iter()
        .map(u16::try_from)
        .collect::<Result<_, _>>()?)
}

pub fn prefix_hash(ids: &[u16]) -> String {
    hash(
        &ids.iter()
            .flat_map(|id| id.to_le_bytes())
            .collect::<Vec<_>>(),
    )
}

#[derive(Serialize)]
pub struct Step {
    next: u16,
    gate: i32,
    visible: usize,
    // Absolute native input step, original token ID, integer dot score, Q15 sparse mass.
    picks: Vec<(usize, u16, i32, i32)>,
    // The native cursor supersedes sparse picks for copy voting when nonempty.
    cursor: Vec<(usize, u16, i32)>,
    // For canonically ordered value occurrences: step, token, score, full rank, mass, copy vote.
    values: Vec<(usize, u16, i32, usize, i32, i32)>,
}

fn observe(
    s: &ButterflyV4FastSession,
    next: u16,
    prefix: &[u16],
    value_steps: &[usize],
) -> DynResult<Step> {
    let c = s.kv_last.as_ref().ok_or("native read has no cache")?;
    let mem = &s.kv_mem;
    let query = c
        .q_out
        .get(..KV_KEY_DIM)
        .ok_or("short projected query")?
        .try_into()?;
    let scores: Vec<_> = mem.keys[mem.start..]
        .iter()
        .map(|key| kv_score(query, key))
        .collect();
    let native = kv_top_k(&scores);
    if native.len() != c.picked.len()
        || native
            .iter()
            .zip(&c.picked)
            .zip(&c.z)
            .any(|((p, i), z)| p.0 + mem.start != *i || p.1 != *z)
        || kv_sparsemax(&c.z).0 != c.p
    {
        return Err("recomputed top-k or sparse mass differs from actual native read".into());
    }
    let picks = c
        .picked
        .iter()
        .zip(&c.z)
        .zip(&c.p)
        .map(|((&e, &z), &m)| (mem.entry_step[e], mem.tokens[e], z, m))
        .collect();
    let cursor = c
        .cursor
        .iter()
        .map(|&(e, v)| (mem.entry_step[e], mem.tokens[e], v))
        .collect();
    let mut values = Vec::new();
    for &step in value_steps {
        let e = mem.entry_step[mem.start..]
            .iter()
            .position(|&x| x == step)
            .map(|i| i + mem.start)
            .ok_or("known source value not visible in native memory")?;
        if prefix.get(step) != Some(&mem.tokens[e]) {
            return Err("source address/token mismatch".into());
        }
        let score = scores[e - mem.start];
        let rank = 1 + scores
            .iter()
            .enumerate()
            .filter(|&(i, &x)| x > score || (x == score && i + mem.start < e))
            .count();
        let mass = c.picked.iter().position(|&i| i == e).map_or(0, |j| c.p[j]);
        let vote = if c.cursor.is_empty() {
            mass
        } else {
            c.cursor.iter().find(|(i, _)| *i == e).map_or(0, |p| p.1)
        };
        values.push((step, mem.tokens[e], score, rank, mass, vote));
    }
    Ok(Step {
        next,
        gate: c.g,
        visible: scores.len(),
        picks,
        cursor,
        values,
    })
}

#[derive(Serialize)]
pub struct Reply {
    pub stop: &'static str,
    pub ids: Vec<u16>,
    pub text: String,
    pub bytes_hex: String,
    pub steps: Vec<Step>,
    #[serde(skip)]
    bytes: Vec<u8>,
}
impl Reply {
    pub fn exact(&self, expected: &[String]) -> bool {
        self.stop == "eos" && expected.iter().any(|x| x.as_bytes() == self.bytes)
    }
}

// Observation is read-only and never participates in selecting or advancing a token.
pub fn generate(
    model: &ButterflyV4Prepared,
    tok: &ByteBpeTokenizer,
    prefix: &[u16],
    value_steps: &[usize],
) -> DynResult<Reply> {
    if prefix.is_empty() {
        return Err("empty inference prefix".into());
    }
    let mut s = model.new_session();
    let mut next = 0;
    for &id in prefix {
        next = model.step_greedy(id, &mut s)?;
    }
    let mut ids = Vec::new();
    let mut steps = Vec::new();
    let mut stop = "cap";
    for _ in 0..CAP {
        steps.push(observe(&s, next, prefix, value_steps)?);
        match next {
            0 => {
                stop = "invalid_bos";
                break;
            }
            1 => {
                stop = "eos";
                break;
            }
            _ => {
                ids.push(next);
                next = model.step_greedy(next, &mut s)?;
            }
        }
    }
    let bytes = tok.decode_bytes(&ids.iter().map(|&i| u32::from(i)).collect::<Vec<_>>());
    let text = String::from_utf8_lossy(&bytes).into_owned();
    let bytes_hex = bytes.iter().map(|b| format!("{b:02x}")).collect::<String>();
    Ok(Reply {
        stop,
        ids,
        text,
        bytes_hex,
        steps,
        bytes,
    })
}
