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
use sha2::{Digest, Sha256};
use uor_r4_native_vector::butterfly_rotor_v4::{ButterflyV4Model, ButterflyV4Prepared};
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

/// A bound checkpoint and tokenizer.
pub struct ChatModel {
    model: ButterflyV4Prepared,
    tokenizer: ByteBpeTokenizer,
    vocab: usize,
    // The SHA-256 of the bytes actually loaded, computed here, not copied from the caller.
    checkpoint_sha256: String,
    tokenizer_sha256: String,
}

fn sha256_hex(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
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
        Ok(Self {
            model,
            tokenizer,
            vocab,
            checkpoint_sha256: checkpoint_hex,
            tokenizer_sha256: tokenizer_hex,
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
        let protocol =
            DialogueProtocol::literal_roles_v2(&self.tokenizer).map_err(|e| e.to_string())?;
        let encoder = protocol.bind(&self.tokenizer).map_err(|e| e.to_string())?;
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

    /// Greedy reply to a prompt, at most `cap` content tokens.
    pub fn reply(&self, prefix: &[u16], cap: usize) -> Result<Reply> {
        if !(1..=MAX_OUTPUT_TOKENS).contains(&cap) {
            return Err(format!("MAX_TOKENS must be in 1..={MAX_OUTPUT_TOKENS}"));
        }
        let (&last, head) = prefix.split_last().ok_or("empty encoded prompt")?;
        if prefix.iter().any(|&id| usize::from(id) >= self.vocab) {
            return Err("prompt token outside the bound vocabulary".into());
        }
        let step = |id, session: &mut _| {
            self.model
                .step_greedy(id, session)
                .map_err(|e| e.to_string())
        };
        let mut session = self.model.new_session();
        for &id in head {
            step(id, &mut session)?;
        }
        let mut next = step(last, &mut session)?;
        let mut ids = Vec::with_capacity(cap);
        for _ in 0..cap {
            match next {
                EOS => {
                    return Ok(Reply {
                        ids,
                        stop: Stop::Eos,
                    })
                }
                BOS => {
                    return Ok(Reply {
                        ids,
                        stop: Stop::InvalidBos,
                    })
                }
                id => ids.push(id),
            }
            // As in the command line: the cap-th content token is committed too; its
            // proposal lies outside the cap and is not read.
            next = step(next, &mut session)?;
        }
        Ok(Reply {
            ids,
            stop: Stop::Cap,
        })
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
}
