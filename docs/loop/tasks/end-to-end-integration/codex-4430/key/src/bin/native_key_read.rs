//! Inference-only replay. Each stdin line is a JSON array of ordinary user-turn strings.
//! Source steps are zero-based token positions in the serialized prompt. The source is
//! present only for a unique maximum. With writes, decoded is the first maximizing
//! vocabulary ID and decode_ties counts all maximizers. Without writes, decoded is null.
//! ordinary_first_id is the separate frozen model's prediction at the answer boundary.
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::VecDeque;
use std::io::{self, BufRead, Write};
use std::{env, fs};
use uor_r4_native_vector::butterfly_rotor_v4::{ButterflyV4Model, ButterflyV4Prepared};
use uor_r4_tokenizer::dialogue::{DialogueEncoder, DialogueProtocol, Message};
use uor_r4_tokenizer::ByteBpeTokenizer;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const HISTORY: usize = 13;
const TOKENIZER_SHA: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const MODEL_SHA: &str = "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e";
const KEY_SHA: &str = "7b693ea067aefe1e8fa6feae01950673f27539c2849c989346825c2aa50c4d5f";
const GATE_SHA: &str = "8647a842aa6c20c2b95804b16a51f7a7b18493032f55753a7e34eff04a21b3a2";

fn pinned(path: &str, expected: &str) -> Result<Vec<u8>> {
    let bytes = fs::read(path)?;
    if format!("{:x}", Sha256::digest(&bytes)) != expected {
        return Err(format!("SHA-256 mismatch for {path}").into());
    }
    Ok(bytes)
}

#[derive(Deserialize)]
struct View {
    a: usize,
    b: usize,
    lag: usize,
    center: i64,
}
impl View {
    fn bit(&self, newest_first: &VecDeque<Vec<i32>>) -> bool {
        let raw = newest_first
            .get(self.lag)
            .map_or(0, |x| i64::from(x[self.a]) - i64::from(x[self.b]));
        raw > self.center
    }
}

#[derive(Deserialize)]
struct Bit {
    w: View,
    q: View,
    flip: bool,
}
#[derive(Deserialize)]
struct Encoder {
    bits: Vec<Bit>,
}
impl Encoder {
    fn key(&self, history: &VecDeque<Vec<i32>>, query: bool) -> u64 {
        let mut word = 0u64;
        for (i, bit) in self.bits.iter().enumerate() {
            let sign = if query {
                bit.q.bit(history) ^ bit.flip
            } else {
                bit.w.bit(history)
            };
            word |= u64::from(sign) << i;
        }
        word
    }
}

#[derive(Deserialize)]
struct Rule {
    a: usize,
    b: usize,
    threshold: i64,
    above: bool,
}
#[derive(Deserialize)]
struct Gate {
    rules: Vec<Rule>,
    votes: usize,
}
impl Gate {
    fn admits(&self, previous: &[i32]) -> bool {
        self.rules
            .iter()
            .filter(|r| {
                let d = i64::from(previous[r.a]) - i64::from(previous[r.b]);
                (d > r.threshold) == r.above
            })
            .count()
            >= self.votes
    }
}

/// The pinned endpoint's SplitMix64 token code and signed coordinate permutation.
fn token_word(id: u16) -> u64 {
    let mut z = (0xce71b53 ^ u64::from(id)).wrapping_add(0x9e3779b97f4a7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
    z ^ (z >> 31)
}

#[derive(Clone, Copy, Serialize)]
struct Source {
    step: usize,
    token_id: u16,
}

fn maximum<T>(candidates: impl Iterator<Item = (T, i64)>) -> (Option<T>, usize) {
    let mut best = i64::MIN;
    let mut first = None;
    let mut ties = 0;
    for (item, score) in candidates {
        if score > best {
            best = score;
            first = Some(item);
            ties = 1;
        } else if score == best {
            ties += 1;
        }
    }
    (first, ties)
}

#[derive(Serialize)]
struct Output {
    source: Option<Source>,
    source_ties: usize,
    decoded: Option<u16>,
    decode_ties: usize,
    admitted: usize,
    ordinary_first_id: u16,
    prefix_sha256: String,
}

fn infer(
    dialogue: &DialogueEncoder<'_>,
    model: &ButterflyV4Prepared,
    keys: &Encoder,
    gate: &Gate,
    vocab: &[(u16, u64)],
    turns: &[String],
) -> Result<Output> {
    let messages: Vec<_> = turns
        .iter()
        .map(|text| Message {
            role: "user",
            content: text,
        })
        .collect();
    let prompt = dialogue.encode_assistant_prefix(&messages);
    if turns.is_empty()
        || prompt.emitted_turns != turns.len()
        || prompt.special_token_occurrences != 0
    {
        return Err("expected nonempty ordinary user turns".into());
    }

    let mut session = model.new_session();
    let mut history = VecDeque::with_capacity(HISTORY);
    let mut entries = Vec::new();
    let mut memory = [0_i64; 64];
    let mut next_write: Option<u64> = None;
    let mut ordinary_first_id = 0;
    let mut prefix = Sha256::new();
    for (step, token) in prompt.tokens.into_iter().enumerate() {
        let token_id = u16::try_from(token)?;
        prefix.update(token_id.to_le_bytes());
        // This decision was sealed before the token being stored was observed.
        if let Some(key) = next_write.take() {
            entries.push((Source { step, token_id }, key));
            let bound: u64 = (key ^ token_word(token_id)).rotate_left(17);
            for (j, sum) in memory.iter_mut().enumerate() {
                *sum += if bound & (1u64 << j) == 0 { 1 } else { -1 };
            }
        }
        ordinary_first_id = model.step_greedy(token_id, &mut session)?;
        let cache = session
            .kv_last
            .as_ref()
            .ok_or("missing native trunk observation")?;
        // A single ordinary prefix has BOS only at the start and one eligible write
        // for each later token. Refuse a model/protocol with different visibility.
        if cache.step != step
            || session.kv_mem.start != 0
            || session.kv_mem.entry_step.len() != step
            || (step > 0 && session.kv_mem.entry_step.last() != Some(&step))
        {
            return Err("unexpected native write visibility".into());
        }
        let admit = gate.admits(&cache.x_trunk);
        if history.len() == HISTORY {
            history.pop_back();
        }
        history.push_front(cache.x_trunk.clone());
        if admit {
            next_write = Some(keys.key(&history, false));
        }
    }

    let query = keys.key(&history, true);
    let (first, source_ties) = maximum(
        entries
            .iter()
            .map(|&(source, key)| (source, 64 - i64::from((query ^ key).count_ones()))),
    );
    // Score in bound coordinates: <Bq(candidate), memory> = <candidate, Bq^-1(memory)>.
    // This direct signed sum is independent of the research bit-plane decoder.
    let (decoded, decode_ties) = maximum(vocab.iter().map(|&(id, word)| {
        let candidate = (query ^ word).rotate_left(17);
        let score = memory
            .iter()
            .enumerate()
            .map(|(j, &sum)| {
                if candidate & (1u64 << j) == 0 {
                    sum
                } else {
                    -sum
                }
            })
            .sum();
        (id, score)
    }));
    Ok(Output {
        source: first.filter(|_| source_ties == 1),
        source_ties,
        decoded: decoded.filter(|_| !entries.is_empty()),
        decode_ties,
        admitted: entries.len(),
        ordinary_first_id,
        prefix_sha256: format!("{:x}", prefix.finalize()),
    })
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args().collect();
    let [_, tokenizer, checkpoint, encoder, gate] = args.as_slice() else {
        return Err(
            "usage: native_key_read TOKENIZER CHECKPOINT TAPPED_JSON GATE_JSON < user-turns.jsonl"
                .into(),
        );
    };
    let tokenizer = ByteBpeTokenizer::from_tokenizer_json_bytes(&pinned(tokenizer, TOKENIZER_SHA)?)
        .ok_or("invalid pinned tokenizer")?;
    let dialogue = DialogueProtocol::literal_roles_v2(&tokenizer)?.bind(&tokenizer)?;
    let original = ButterflyV4Model::from_bytes(&pinned(checkpoint, MODEL_SHA)?)?;
    let vocab = (1..original.cfg.vocab)
        .map(|id| {
            let id = u16::try_from(id)?;
            Ok((id, token_word(id)))
        })
        .collect::<Result<Vec<_>>>()?;
    let prepared = ButterflyV4Prepared::from_model(&original)?;
    let keys: Encoder = serde_json::from_slice(&pinned(encoder, KEY_SHA)?)?;
    let gate: Gate = serde_json::from_slice(&pinned(gate, GATE_SHA)?)?;
    let mut out = io::stdout().lock();
    for (line, raw) in io::stdin().lock().lines().enumerate() {
        let turns: Vec<String> =
            serde_json::from_str(&raw?).map_err(|e| format!("line {}: {e}", line + 1))?;
        let read = infer(&dialogue, &prepared, &keys, &gate, &vocab, &turns)
            .map_err(|e| format!("line {}: {e}", line + 1))?;
        serde_json::to_writer(&mut out, &read)?;
        writeln!(out)?;
    }
    Ok(())
}
