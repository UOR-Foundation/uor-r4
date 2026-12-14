//! The plain `UORBFY04` chat reply for the Studio engine (claude-460).
//!
//! This is the reply `uor-chat --butterfly-v4` gives with no copy or learned source: the
//! checkpoint and the tokenizer are bound by SHA-256, the messages are encoded with dialogue
//! protocol 2 (`DialogueProtocol::literal_roles_v2`), and the prepared transition decodes
//! greedily until `<|eos|>`, `<|bos|>` or the cap. It calls the same operators as the command
//! line (`ButterflyV4Prepared::step_greedy`, `encode_discrete_messages_with_source`) and keeps
//! the command line's own loop shape, so the two give the same reply bytes. The command line
//! keeps its own copy of the loop on purpose: it is the independent oracle the Studio is
//! checked against.

use crate::ordinary_p4::encode_discrete_messages_with_source;
use std::cell::RefCell;
use uor_r4_native_vector::butterfly_rotor_v4::{
    ButterflyV4FastSession, ButterflyV4Model, ButterflyV4Prepared,
};
use uor_r4_tokenizer::{dialogue::DialogueProtocol, ByteBpeTokenizer};

pub const BOS: u16 = 0;
pub const EOS: u16 = 1;
pub const MAX_ARTIFACT_BYTES: usize = 128 * 1024 * 1024;
pub const MAX_TOKENIZER_BYTES: usize = 16 * 1024 * 1024;
pub const MAX_OUTPUT_TOKENS: usize = 1_024;
pub const MAX_PROMPT_TOKENS: usize = 32_768;
const MAX_VOCAB: usize = 4096;

pub type Result<T> = std::result::Result<T, String>;

/// Why a reply ended. The names are the command line's trace names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    Eos,
    Cap,
    InvalidBos,
}

impl Stop {
    pub fn name(self) -> &'static str {
        match self {
            Self::Eos => "eos",
            Self::Cap => "cap",
            Self::InvalidBos => "invalid_bos",
        }
    }
}

/// One reply: the content ids (the stop id is not included) and the stop.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reply {
    pub ids: Vec<u16>,
    pub stop: Stop,
}

/// One streamed batch returned by [`ChatModel::step_reply_batch`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StreamBatch {
    pub ids: Vec<u16>,
    pub bytes: Vec<u8>,
    pub done: bool,
    pub stop: Option<Stop>,
}

#[derive(Clone)]
struct PrefixSnapshot {
    tokens: Vec<u16>,
    session: ButterflyV4FastSession,
    next: u16,
}

#[derive(Default)]
struct PrefixCache {
    prompt: Option<PrefixSnapshot>,
    reply_end: Option<PrefixSnapshot>,
}

impl PrefixCache {
    fn best_match(&self, prefix: &[u16]) -> Option<&PrefixSnapshot> {
        let candidates = [self.reply_end.as_ref(), self.prompt.as_ref()];
        candidates
            .into_iter()
            .flatten()
            .filter(|snap| !snap.tokens.is_empty() && prefix.starts_with(&snap.tokens))
            .max_by_key(|snap| snap.tokens.len())
    }
}

/// A prompt on its way through the model: `session` has taken the first `fed` tokens of it.
struct Prefill {
    session: ButterflyV4FastSession,
    fed: usize,
    /// The proposal after the last prompt token; known once the whole prompt is fed.
    next: Option<u16>,
}

struct ActiveStream {
    prefix: Vec<u16>,
    prefill: Prefill,
    cap: usize,
    emitted: Vec<u16>,
}

/// A bound checkpoint and tokenizer.
pub struct ChatModel {
    model: ButterflyV4Prepared,
    tokenizer: ByteBpeTokenizer,
    vocab: usize,
    // The SHA-256 of the bytes actually loaded, computed here, not copied from the caller.
    checkpoint_sha256: String,
    tokenizer_sha256: String,
    protocol: Option<DialogueProtocol>,
    prefix_cache: RefCell<PrefixCache>,
    stream: RefCell<Option<ActiveStream>>,
}

fn sha256_hex(bytes: &[u8]) -> String {
    hex::encode(crate::discrete_d11::sha256_in_pieces(bytes))
}

impl ChatModel {
    /// Bind both files to their pins, then check the tokenizer against the checkpoint's
    /// vocabulary and the two special ids, as the command line's manifest checks do.
    pub fn load(
        checkpoint: &[u8],
        checkpoint_sha256: &str,
        tokenizer: &[u8],
        tokenizer_sha256: &str,
    ) -> Result<Self> {
        if checkpoint.len() > MAX_ARTIFACT_BYTES {
            return Err(format!("checkpoint exceeds {MAX_ARTIFACT_BYTES} bytes"));
        }
        if tokenizer.len() > MAX_TOKENIZER_BYTES {
            return Err(format!("tokenizer exceeds {MAX_TOKENIZER_BYTES} bytes"));
        }
        let tokenizer_hex = sha256_hex(tokenizer);
        if tokenizer_hex != tokenizer_sha256 {
            return Err("tokenizer SHA-256 mismatches its trusted pin".into());
        }
        let checkpoint_hex = sha256_hex(checkpoint);
        if checkpoint_hex != checkpoint_sha256 {
            return Err("checkpoint SHA-256 mismatches its trusted pin".into());
        }
        let raw = ButterflyV4Model::from_bytes(checkpoint).map_err(|e| e.to_string())?;
        let vocab = raw.cfg.vocab;
        if !(2..=MAX_VOCAB).contains(&vocab) {
            return Err("unsupported Butterfly V4 vocabulary".into());
        }
        let tokenizer = ByteBpeTokenizer::from_tokenizer_json_bytes(tokenizer)
            .ok_or("invalid tokenizer JSON")?;
        if tokenizer.vocab_size() != vocab
            || tokenizer.token_id("<|bos|>") != Some(u32::from(BOS))
            || tokenizer.token_id("<|eos|>") != Some(u32::from(EOS))
        {
            return Err("tokenizer does not match the checkpoint vocabulary or special IDs".into());
        }
        let model = ButterflyV4Prepared::from_model(&raw).map_err(|e| e.to_string())?;
        let protocol = DialogueProtocol::literal_roles_v2(&tokenizer).ok();
        Ok(Self {
            model,
            tokenizer,
            vocab,
            checkpoint_sha256: checkpoint_hex,
            tokenizer_sha256: tokenizer_hex,
            protocol,
            prefix_cache: RefCell::new(PrefixCache::default()),
            stream: RefCell::new(None),
        })
    }

    /// SHA-256 of the checkpoint bytes this model was built from.
    pub fn checkpoint_sha256(&self) -> &str {
        &self.checkpoint_sha256
    }

    /// SHA-256 of the tokenizer bytes this model was built from.
    pub fn tokenizer_sha256(&self) -> &str {
        &self.tokenizer_sha256
    }

    pub fn vocab(&self) -> usize {
        self.vocab
    }

    /// Encode a JSON array of alternating user/assistant turns ending in a user turn into the
    /// prompt ids, `<|bos|>` first and the open `Assistant:` turn last.
    pub fn encode(&self, messages: &[u8]) -> Result<Vec<u16>> {
        let (encoder, protocol) = match &self.protocol {
            Some(protocol) => {
                let encoder = protocol
                    .bind_with_address(&self.tokenizer, &protocol.tokenizer_cid)
                    .map_err(|e| e.to_string())?;
                (encoder, protocol.clone())
            }
            None => {
                let protocol =
                    DialogueProtocol::literal_roles_v2(&self.tokenizer).map_err(|e| e.to_string())?;
                let encoder = protocol.bind(&self.tokenizer).map_err(|e| e.to_string())?;
                (encoder, protocol)
            }
        };
        let (ids, _) = encode_discrete_messages_with_source(messages, &encoder, &protocol)
            .map_err(|e| e.to_string())?;
        if ids.len() > MAX_PROMPT_TOKENS {
            return Err("prompt exceeds the Butterfly V4 client token limit".into());
        }
        ids.into_iter()
            .map(|id| {
                if (id as usize) < self.vocab {
                    Ok(id as u16)
                } else {
                    Err("prompt token outside the bound vocabulary".to_string())
                }
            })
            .collect()
    }

    /// Start a prompt from the longest cached prefix of it, or from nothing.
    fn begin_prefill(&self, prefix: &[u16]) -> Result<Prefill> {
        if prefix.is_empty() {
            return Err("empty encoded prompt".to_string());
        }
        if prefix.iter().any(|&id| usize::from(id) >= self.vocab) {
            return Err("prompt token outside the bound vocabulary".into());
        }
        let cache = self.prefix_cache.borrow();
        Ok(match cache.best_match(prefix) {
            Some(snap) => Prefill {
                session: snap.session.clone(),
                fed: snap.tokens.len(),
                next: (snap.tokens.len() == prefix.len()).then_some(snap.next),
            },
            None => Prefill {
                session: self.model.new_session(),
                fed: 0,
                next: None,
            },
        })
    }

    /// Feed up to `max_steps` more prompt tokens and return how many were fed. Only the last
    /// token's proposal is read, so only that token runs the output head.
    fn feed_prefill(&self, prefix: &[u16], at: &mut Prefill, max_steps: usize) -> Result<usize> {
        let todo = &prefix[at.fed..];
        let todo = &todo[..todo.len().min(max_steps)];
        for &id in todo {
            if at.fed + 1 < prefix.len() {
                self.model
                    .step_prompt(id, &mut at.session)
                    .map_err(|e| e.to_string())?;
            } else {
                let next = self
                    .model
                    .step_greedy(id, &mut at.session)
                    .map_err(|e| e.to_string())?;
                at.next = Some(next);
                self.prefix_cache.borrow_mut().prompt = Some(PrefixSnapshot {
                    tokens: prefix.to_vec(),
                    session: at.session.clone(),
                    next,
                });
            }
            at.fed += 1;
        }
        Ok(todo.len())
    }

    fn record_reply_end(
        &self,
        prefix: &[u16],
        emitted: &[u16],
        session: ButterflyV4FastSession,
        next: u16,
    ) {
        let mut tokens = Vec::with_capacity(prefix.len() + emitted.len());
        tokens.extend_from_slice(prefix);
        tokens.extend_from_slice(emitted);
        self.prefix_cache.borrow_mut().reply_end = Some(PrefixSnapshot {
            tokens,
            session,
            next,
        });
    }

    /// Greedy reply to a prompt, at most `cap` content tokens.
    pub fn reply(&self, prefix: &[u16], cap: usize) -> Result<Reply> {
        if !(1..=MAX_OUTPUT_TOKENS).contains(&cap) {
            return Err(format!("MAX_TOKENS must be in 1..={MAX_OUTPUT_TOKENS}"));
        }
        let step = |id, session: &mut _| {
            self.model
                .step_greedy(id, session)
                .map_err(|e| e.to_string())
        };
        let mut prefill = self.begin_prefill(prefix)?;
        self.feed_prefill(prefix, &mut prefill, usize::MAX)?;
        let mut next = prefill.next.ok_or("the prompt has no proposal")?;
        let mut session = prefill.session;
        let mut ids = Vec::with_capacity(cap);
        for _ in 0..cap {
            match next {
                EOS => {
                    self.record_reply_end(prefix, &ids, session, EOS);
                    return Ok(Reply {
                        ids,
                        stop: Stop::Eos,
                    });
                }
                BOS => {
                    self.record_reply_end(prefix, &ids, session, BOS);
                    return Ok(Reply {
                        ids,
                        stop: Stop::InvalidBos,
                    });
                }
                id => ids.push(id),
            }
            // As in the command line: the cap-th content token is committed too; its
            // proposal lies outside the cap and is not read.
            next = step(next, &mut session)?;
        }
        self.record_reply_end(prefix, &ids, session, next);
        Ok(Reply {
            ids,
            stop: Stop::Cap,
        })
    }

    /// Encode `messages` and start an incremental reply to them, returning the encoded prompt ids.
    /// The prompt is fed by [`Self::step_reply_batch`], so a caller can stop during a long one.
    pub fn start_reply(&self, messages: &[u8], cap: usize) -> Result<Vec<u16>> {
        if !(1..=MAX_OUTPUT_TOKENS).contains(&cap) {
            return Err(format!("MAX_TOKENS must be in 1..={MAX_OUTPUT_TOKENS}"));
        }
        let prefix = self.encode(messages)?;
        let prefill = self.begin_prefill(&prefix)?;
        *self.stream.borrow_mut() = Some(ActiveStream {
            prefix: prefix.clone(),
            prefill,
            cap,
            emitted: Vec::with_capacity(cap),
        });
        Ok(prefix)
    }

    /// Advance the active streaming reply by up to `max_steps` tokens, prompt tokens included: a
    /// batch spent on the prompt returns no ids and is not done.
    pub fn step_reply_batch(&self, max_steps: usize) -> Result<StreamBatch> {
        let mut guard = self.stream.borrow_mut();
        let active = guard
            .as_mut()
            .ok_or_else(|| "no active Butterfly V4 streaming reply".to_string())?;
        let batch_cap = max_steps.max(1);
        let mut batch_ids = Vec::new();
        let mut stop = None;

        let fed = self.feed_prefill(&active.prefix, &mut active.prefill, batch_cap)?;
        let Some(mut next) = active.prefill.next else {
            return Ok(StreamBatch {
                ids: batch_ids,
                bytes: Vec::new(),
                done: false,
                stop: None,
            });
        };
        for _ in fed..batch_cap {
            if active.emitted.len() >= active.cap {
                stop = Some(Stop::Cap);
                break;
            }
            match next {
                EOS => {
                    stop = Some(Stop::Eos);
                    break;
                }
                BOS => {
                    stop = Some(Stop::InvalidBos);
                    break;
                }
                id => {
                    active.emitted.push(id);
                    batch_ids.push(id);
                }
            }
            next = self
                .model
                .step_greedy(next, &mut active.prefill.session)
                .map_err(|e| e.to_string())?;
            active.prefill.next = Some(next);
        }
        if stop.is_none() && active.emitted.len() >= active.cap {
            stop = Some(Stop::Cap);
        }

        let bytes = self.decode(&batch_ids);
        let done = stop.is_some();
        if done {
            if let Some(finished) = guard.take() {
                drop(guard);
                self.record_reply_end(
                    &finished.prefix,
                    &finished.emitted,
                    finished.prefill.session,
                    next,
                );
            }
        }
        Ok(StreamBatch {
            ids: batch_ids,
            bytes,
            done,
            stop,
        })
    }

    /// Clear any active streaming reply.
    pub fn cancel_reply(&self) {
        *self.stream.borrow_mut() = None;
    }

    /// The reply bytes, exactly as the command line writes them to standard output.
    pub fn decode(&self, ids: &[u16]) -> Vec<u8> {
        let ids: Vec<u32> = ids.iter().copied().map(u32::from).collect();
        self.tokenizer.decode_bytes(&ids)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use uor_r4_native_vector::{butterfly_rotor::LossKind, butterfly_rotor_v4::ButterflyV4Config};

    fn fixture_tokenizer() -> Vec<u8> {
        let mut vocab = serde_json::Map::new();
        let specials = ["<|bos|>", "<|eos|>", "<|unk|>"];
        for (id, token) in specials.iter().enumerate() {
            vocab.insert((*token).into(), json!(id));
        }
        let mut spilled = 0u32;
        for byte in 0..=255u32 {
            let scalar = if (33..=126).contains(&byte)
                || (161..=172).contains(&byte)
                || (174..=255).contains(&byte)
            {
                byte
            } else {
                let scalar = 256 + spilled;
                spilled += 1;
                scalar
            };
            vocab.insert(char::from_u32(scalar).unwrap().to_string(), json!(byte + 3));
        }
        json!({
            "pre_tokenizer": {"type": "ByteLevel", "add_prefix_space": false},
            "added_tokens": specials.iter().enumerate().map(|(id, token)| json!({
                "id": id, "content": token
            })).collect::<Vec<_>>(),
            "model": {"type": "BPE", "vocab": vocab, "merges": []}
        })
        .to_string()
        .into_bytes()
    }

    const ANSWER: u16 = b'A' as u16 + 3;

    /// A toy model whose greedy winner is always `winner`: the readout and the coarse
    /// centroids are zero, so every score ties and the first admissible physical slot wins;
    /// `winner` is swapped into that slot.
    fn toy(winner: u16) -> Vec<u8> {
        let mut reference = ButterflyV4Model::new(ButterflyV4Config {
            vocab: 259,
            dim: 16,
            layers: 2,
            reglu_branches: 2,
            pkm_heads: 2,
            pkm_sub_keys: 4,
            loss_kind: LossKind::HuiBelkinRescaledSquare { pos_weight_k: 4 },
            seed: 17,
        })
        .unwrap();
        reference.coarse_centroids.fill(0);
        reference.readout_emb.fill(0);
        let mut perm: Vec<u16> = (0..4096).collect();
        perm.swap(usize::from(EOS), usize::from(winner));
        reference.set_vocab_perm(perm).unwrap();
        reference.to_bytes()
    }

    fn bound(artifact: &[u8], tokenizer: &[u8]) -> Result<ChatModel> {
        ChatModel::load(
            artifact,
            &sha256_hex(artifact),
            tokenizer,
            &sha256_hex(tokenizer),
        )
    }

    const MESSAGES: &[u8] = br#"[
        {"role":"user","content":"Where?"},
        {"role":"assistant","content":"At home."},
        {"role":"user","content":"And now?"}
    ]"#;

    #[test]
    fn encodes_protocol_two_and_replies_to_the_cap() -> Result<()> {
        let tokenizer = fixture_tokenizer();
        let chat = bound(&toy(ANSWER), &tokenizer)?;
        let prefix = chat.encode(MESSAGES)?;
        assert_eq!(
            chat.decode(&prefix),
            b"<|bos|>User: Where?\nAssistant: At home.<|eos|>\nUser: And now?\nAssistant:"
        );
        let reply = chat.reply(&prefix, 3)?;
        assert_eq!(
            reply,
            Reply {
                ids: vec![ANSWER; 3],
                stop: Stop::Cap
            }
        );
        assert_eq!(chat.decode(&reply.ids), b"AAA");
        Ok(())
    }

    #[test]
    fn reply_matches_the_reference_step_token_for_token() -> Result<()> {
        // The raw reference model, stepped by hand, proposes the same ids as the prepared reply.
        let tokenizer = fixture_tokenizer();
        let artifact = toy(ANSWER);
        let chat = bound(&artifact, &tokenizer)?;
        let prefix = chat.encode(MESSAGES)?;
        let reply = chat.reply(&prefix, 5)?;
        let reference = ButterflyV4Model::from_bytes(&artifact).map_err(|e| e.to_string())?;
        let mut state = reference.new_session();
        let mut proposal = 0;
        for &id in &prefix {
            proposal = reference
                .step(id, &mut state)
                .map_err(|e| e.to_string())?
                .greedy_token;
        }
        for &id in &reply.ids {
            assert_eq!(proposal, id);
            proposal = reference
                .step(id, &mut state)
                .map_err(|e| e.to_string())?
                .greedy_token;
        }
        Ok(())
    }

    #[test]
    fn reply_follows_a_proposal_that_changes_with_each_token() -> Result<()> {
        // Untouched random toys propose a different id after each token, so an extra, missing or
        // reordered step changes the ids. Each reply must equal the hand-stepped reference: the
        // proposal after the last prompt token first, then the proposal after each emitted id.
        let tokenizer = fixture_tokenizer();
        let mut varied = 0;
        for seed in 1..=8 {
            let artifact = ButterflyV4Model::new(ButterflyV4Config {
                vocab: 259,
                dim: 16,
                layers: 2,
                reglu_branches: 2,
                pkm_heads: 2,
                pkm_sub_keys: 4,
                loss_kind: LossKind::HuiBelkinRescaledSquare { pos_weight_k: 4 },
                seed,
            })
            .unwrap()
            .to_bytes();
            let chat = bound(&artifact, &tokenizer)?;
            let prefix = chat.encode(MESSAGES)?;
            let reply = chat.reply(&prefix, 12)?;
            let reference = ButterflyV4Model::from_bytes(&artifact).map_err(|e| e.to_string())?;
            let mut state = reference.new_session();
            // proposals[i] is the reference's greedy proposal after stepping token i of
            // prompt + reply.
            let mut proposals = Vec::new();
            for &id in prefix.iter().chain(&reply.ids) {
                proposals.push(
                    reference
                        .step(id, &mut state)
                        .map_err(|e| e.to_string())?
                        .greedy_token,
                );
            }
            let first = prefix.len() - 1;
            for (k, &id) in reply.ids.iter().enumerate() {
                assert_eq!(proposals[first + k], id, "seed {seed}, reply id {k}");
            }
            let after_last = *proposals.last().unwrap();
            match reply.stop {
                Stop::Eos => assert_eq!(after_last, EOS, "seed {seed}"),
                Stop::InvalidBos => assert_eq!(after_last, BOS, "seed {seed}"),
                Stop::Cap => assert_eq!(reply.ids.len(), 12, "seed {seed}"),
            }
            let mut distinct = reply.ids.clone();
            distinct.sort_unstable();
            distinct.dedup();
            if distinct.len() >= 3 {
                varied += 1;
            }
        }
        assert!(
            varied > 0,
            "no seed gave a reply of three or more distinct ids"
        );
        Ok(())
    }

    #[test]
    fn stops_on_eos_without_emitting_it() -> Result<()> {
        let tokenizer = fixture_tokenizer();
        // Winner EOS: the identity permutation leaves EOS in the first slot.
        let eos = bound(&toy(EOS), &tokenizer)?;
        let prefix = eos.encode(MESSAGES)?;
        assert_eq!(
            eos.reply(&prefix, 4)?,
            Reply {
                ids: vec![],
                stop: Stop::Eos
            }
        );
        Ok(())
    }

    #[test]
    fn refuses_wrong_pins_bad_messages_and_bad_caps() -> Result<()> {
        let tokenizer = fixture_tokenizer();
        let artifact = toy(ANSWER);
        let pin = sha256_hex(&artifact);
        let tpin = sha256_hex(&tokenizer);
        let mut changed = artifact.clone();
        let last = changed.len() - 1;
        changed[last] ^= 1;
        assert_eq!(
            ChatModel::load(&changed, &pin, &tokenizer, &tpin)
                .err()
                .as_deref(),
            Some("checkpoint SHA-256 mismatches its trusted pin")
        );
        let mut changed_tok = tokenizer.clone();
        changed_tok.push(b' ');
        assert_eq!(
            ChatModel::load(&artifact, &pin, &changed_tok, &tpin)
                .err()
                .as_deref(),
            Some("tokenizer SHA-256 mismatches its trusted pin")
        );
        let chat = ChatModel::load(&artifact, &pin, &tokenizer, &tpin)?;
        assert_eq!(
            (chat.checkpoint_sha256(), chat.tokenizer_sha256()),
            (pin.as_str(), tpin.as_str())
        );
        assert!(chat.encode(b"[]").is_err());
        assert!(chat
            .encode(br#"[{"role":"assistant","content":"x"}]"#)
            .is_err());
        let prefix = chat.encode(MESSAGES)?;
        assert!(chat.reply(&prefix, 0).is_err());
        assert!(chat.reply(&prefix, MAX_OUTPUT_TOKENS + 1).is_err());
        assert!(chat.reply(&[], 1).is_err());
        assert!(chat.reply(&[BOS, 259], 1).is_err());
        Ok(())
    }

    #[test]
    fn prefix_cache_and_streaming_match_fresh_session() -> Result<()> {
        let tokenizer = fixture_tokenizer();
        let mut model = ButterflyV4Model::new(ButterflyV4Config {
            vocab: 259,
            dim: 16,
            layers: 2,
            reglu_branches: 2,
            pkm_heads: 2,
            pkm_sub_keys: 4,
            loss_kind: LossKind::HuiBelkinRescaledSquare { pos_weight_k: 4 },
            seed: 42,
        })
        .map_err(|e| e.to_string())?;
        for (i, v) in model.readout_emb.iter_mut().enumerate() {
            *v = ((i % 17) as i16 - 8) * 16;
        }
        let artifact = model.to_bytes();
        let chat = bound(&artifact, &tokenizer)?;

        let turn1 = br#"[{"role":"user","content":"Hello"}]"#;
        let p1 = chat.encode(turn1)?;
        let r1 = chat.reply(&p1, 8)?;
        let r1_text = String::from_utf8_lossy(&chat.decode(&r1.ids)).into_owned();

        let turn2 = serde_json::to_vec(&serde_json::json!([
            {"role": "user", "content": "Hello"},
            {"role": "assistant", "content": r1_text},
            {"role": "user", "content": "Next?"}
        ]))
        .map_err(|e| e.to_string())?;
        let p2 = chat.encode(&turn2)?;
        let r2_cached = chat.reply(&p2, 8)?;
        let r2_exact = chat.reply(&p2, 8)?;
        assert_eq!(r2_cached, r2_exact);

        let fresh = bound(&artifact, &tokenizer)?;
        let r2_fresh = fresh.reply(&p2, 8)?;
        assert_eq!(r2_cached, r2_fresh);

        // A prompt with nothing cached is fed batch by batch before the first id.
        let cold = bound(&artifact, &tokenizer)?;
        assert_eq!(cold.start_reply(&turn2, 8)?, p2);
        let mut fed = 0;
        let mut cold_ids = Vec::new();
        loop {
            let batch = cold.step_reply_batch(5)?;
            if fed + 5 <= p2.len() {
                assert_eq!((batch.ids.len(), batch.done), (0, false), "{fed} prompt tokens fed");
            }
            fed += 5;
            cold_ids.extend(batch.ids);
            if batch.done {
                assert_eq!(batch.stop, Some(r2_fresh.stop));
                break;
            }
        }
        assert_eq!(cold_ids, r2_fresh.ids);

        let stream_prompt = chat.start_reply(&turn2, 8)?;
        assert_eq!(stream_prompt, p2);
        let mut streamed_ids = Vec::new();
        let mut streamed_bytes = Vec::new();
        let mut stop = None;
        loop {
            let batch = chat.step_reply_batch(3)?;
            streamed_ids.extend_from_slice(&batch.ids);
            streamed_bytes.extend_from_slice(&batch.bytes);
            if batch.done {
                stop = batch.stop;
                break;
            }
        }
        assert_eq!(streamed_ids, r2_fresh.ids);
        assert_eq!(stop, Some(r2_fresh.stop));
        assert_eq!(streamed_bytes, fresh.decode(&r2_fresh.ids));

        let other = br#"[{"role":"user","content":"Completely different opener"}]"#;
        let p_other = chat.encode(other)?;
        assert_eq!(chat.reply(&p_other, 6)?, fresh.reply(&p_other, 6)?);
        Ok(())
    }

    #[test]
    fn a_cancelled_or_replaced_stream_leaves_the_next_reply_unchanged() -> Result<()> {
        let tokenizer = fixture_tokenizer();
        let mut model = ButterflyV4Model::new(ButterflyV4Config {
            vocab: 259,
            dim: 16,
            layers: 2,
            reglu_branches: 2,
            pkm_heads: 2,
            pkm_sub_keys: 4,
            loss_kind: LossKind::HuiBelkinRescaledSquare { pos_weight_k: 4 },
            seed: 43,
        })
        .map_err(|e| e.to_string())?;
        for (i, v) in model.readout_emb.iter_mut().enumerate() {
            *v = ((i % 19) as i16 - 9) * 16;
        }
        let artifact = model.to_bytes();
        let chat = bound(&artifact, &tokenizer)?;
        let (first, second) = (
            br#"[{"role":"user","content":"One"}]"#,
            br#"[{"role":"user","content":"Two, longer"}]"#,
        );
        let want = {
            let fresh = bound(&artifact, &tokenizer)?;
            fresh.reply(&fresh.encode(second)?, 6)?
        };
        let drain = |chat: &ChatModel| -> Result<Reply> {
            let mut ids = Vec::new();
            loop {
                let batch = chat.step_reply_batch(2)?;
                ids.extend(batch.ids);
                if let Some(stop) = batch.stop {
                    return Ok(Reply { ids, stop });
                }
            }
        };

        assert!(chat.step_reply_batch(1).is_err(), "no stream was started");
        chat.start_reply(first, 6)?;
        chat.step_reply_batch(1)?;
        chat.cancel_reply();
        assert!(chat.step_reply_batch(1).is_err(), "the stream was cancelled");
        chat.start_reply(second, 6)?;
        assert_eq!(drain(&chat)?, want);
        assert!(chat.step_reply_batch(1).is_err(), "the stream was finished");

        chat.start_reply(first, 6)?;
        chat.step_reply_batch(1)?;
        chat.start_reply(second, 6)?;
        assert_eq!(drain(&chat)?, want);

        // Cancelled partway through its prompt: nothing of it is kept for the next reply.
        let cut = bound(&artifact, &tokenizer)?;
        let long = cut.start_reply(second, 6)?;
        assert!(cut.step_reply_batch(long.len() - 1)?.ids.is_empty());
        cut.cancel_reply();
        assert!(cut.step_reply_batch(1).is_err(), "the prompt was cancelled");
        cut.start_reply(second, 6)?;
        assert_eq!(drain(&cut)?, want);

        // A refused start, and a prompt shorter than a cached one, change nothing either.
        assert!(chat.start_reply(second, 0).is_err());
        let prompt = chat.encode(second)?;
        let short = &prompt[..prompt.len() - 2];
        assert_eq!(chat.reply(short, 4)?, bound(&artifact, &tokenizer)?.reply(short, 4)?);
        assert_eq!(chat.reply(&prompt, 6)?, want);
        Ok(())
    }
}
