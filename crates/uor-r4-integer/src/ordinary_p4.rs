//! Shared ordinary P4 text encoding, artifact binding and committed-token replay.

use crate::{discrete_d11::IntegerDiscreteModel, IntegerError, Result};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::ops::Range;
use uor_r4_tokenizer::{
    dialogue::{DialogueEncoder, DialogueProtocol, Message},
    ByteBpeTokenizer,
};

pub const MAX_MESSAGE_BYTES: usize = 1 << 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceLayoutAbstention {
    NoFinalQuestion,
    NoSentenceBoundary,
    BoundaryInsideToken,
    UndecodableToken,
}

impl SourceLayoutAbstention {
    pub fn name(self) -> &'static str {
        match self {
            Self::NoFinalQuestion => "no_final_question",
            Self::NoSentenceBoundary => "no_sentence_boundary",
            Self::BoundaryInsideToken => "boundary_inside_token",
            Self::UndecodableToken => "undecodable_token",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UserSourceQuestion {
    pub source: Range<usize>,
    pub question: Range<usize>,
}

/// Partition the original current-user token stream on a visible punctuation
/// boundary before the final interrogative clause. The separator stays with
/// the question, as it can share a BPE token with the first question word.
pub fn split_user_source_question(
    user_ids: &[u32],
    tokenizer: &ByteBpeTokenizer,
) -> std::result::Result<UserSourceQuestion, SourceLayoutAbstention> {
    let mut bytes = Vec::new();
    let mut token_ends = Vec::with_capacity(user_ids.len());
    for &id in user_ids {
        let piece = tokenizer.decode_bytes(&[id]);
        if piece.is_empty() {
            return Err(SourceLayoutAbstention::UndecodableToken);
        }
        bytes.extend(piece);
        token_ends.push(bytes.len());
    }
    let content_end = bytes
        .iter()
        .rposition(|byte| !byte.is_ascii_whitespace())
        .ok_or(SourceLayoutAbstention::NoFinalQuestion)?;
    if bytes[content_end] != b'?' {
        return Err(SourceLayoutAbstention::NoFinalQuestion);
    }
    let boundary = bytes[..content_end]
        .windows(2)
        .rposition(|pair| matches!(pair[0], b'.' | b'!' | b'?') && pair[1].is_ascii_whitespace())
        .map(|index| index + 1)
        .filter(|&boundary| {
            bytes[boundary..content_end]
                .iter()
                .any(|byte| !byte.is_ascii_whitespace())
                && bytes[..boundary - 1]
                    .iter()
                    .any(|byte| !byte.is_ascii_whitespace())
        })
        .ok_or(SourceLayoutAbstention::NoSentenceBoundary)?;
    let question_start = token_ends
        .binary_search(&boundary)
        .map_err(|_| SourceLayoutAbstention::BoundaryInsideToken)?
        + 1;
    Ok(UserSourceQuestion {
        source: 0..question_start,
        question: question_start..user_ids.len(),
    })
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DiscreteTextMessage {
    role: String,
    content: String,
}

pub fn encode_discrete_messages(
    bytes: &[u8],
    encoder: &DialogueEncoder<'_>,
    protocol: &DialogueProtocol,
) -> Result<Vec<u32>> {
    encode_discrete_messages_with_source(bytes, encoder, protocol).map(|(tokens, _)| tokens)
}

/// Return the original token stream and the last user message's content span.
pub fn encode_discrete_messages_with_source(
    bytes: &[u8],
    encoder: &DialogueEncoder<'_>,
    protocol: &DialogueProtocol,
) -> Result<(Vec<u32>, Option<std::ops::Range<usize>>)> {
    encode_checked_messages(bytes, encoder, protocol, false)
}

/// The `per-turn/v1` form: user turns may follow one another (facts told as separate user
/// messages, then the question). The history still starts and ends with a user turn, has no two
/// assistant turns in a row, and every turn is nonempty.
pub fn encode_discrete_per_turn_messages_with_source(
    bytes: &[u8],
    encoder: &DialogueEncoder<'_>,
    protocol: &DialogueProtocol,
) -> Result<(Vec<u32>, Option<std::ops::Range<usize>>)> {
    encode_checked_messages(bytes, encoder, protocol, true)
}

fn encode_checked_messages(
    bytes: &[u8],
    encoder: &DialogueEncoder<'_>,
    protocol: &DialogueProtocol,
    per_turn: bool,
) -> Result<(Vec<u32>, Option<std::ops::Range<usize>>)> {
    if bytes.len() > MAX_MESSAGE_BYTES {
        return Err(IntegerError::Invalid("--messages exceeds 1 MiB".into()));
    }
    let messages: Vec<DiscreteTextMessage> = serde_json::from_slice(bytes).map_err(|_| {
        IntegerError::Invalid("--messages requires a JSON array of role/content objects".into())
    })?;
    let empty = messages.iter().any(|m| m.content.trim().is_empty());
    let shape_ok = if per_turn {
        messages.first().is_some_and(|m| m.role == "user")
            && messages.last().is_some_and(|m| m.role == "user")
            && messages
                .iter()
                .all(|m| m.role == "user" || m.role == "assistant")
            && !messages
                .windows(2)
                .any(|w| w[0].role == "assistant" && w[1].role == "assistant")
    } else {
        !messages.len().is_multiple_of(2)
            && messages
                .iter()
                .enumerate()
                .all(|(i, message)| message.role == if i % 2 == 0 { "user" } else { "assistant" })
    };
    if empty || !shape_ok {
        return Err(IntegerError::Invalid(if per_turn {
            "--messages requires nonempty user/assistant turns that start and end with a user turn and never have two assistant turns in a row".into()
        } else {
            "--messages requires nonempty alternating user/assistant turns ending in a user turn"
                .into()
        }));
    }
    let assistant_turns = messages.iter().filter(|m| m.role == "assistant").count();
    let roles: Vec<_> = messages
        .iter()
        .map(|message| Message {
            role: &message.role,
            content: &message.content,
        })
        .collect();
    let (encoded, user_range) = encoder.encode_assistant_prefix_with_user_range(&roles);
    if encoded.emitted_turns != roles.len()
        || encoded.special_token_occurrences != 0
        || encoded
            .tokens
            .iter()
            .filter(|&&id| id == protocol.eos_id)
            .count()
            != assistant_turns
    {
        return Err(IntegerError::Invalid(
            "--messages contains an unencodable role or an embedded special token".into(),
        ));
    }
    Ok((encoded.tokens, user_range))
}

pub fn load_discrete_tokenizer(
    model: &IntegerDiscreteModel,
    path: &std::path::Path,
) -> Result<(ByteBpeTokenizer, String)> {
    let bytes = std::fs::read(path)?;
    let digest = hex::encode(Sha256::digest(&bytes));
    if model.tokenizer_sha256() != Some(digest.as_str()) {
        return Err(IntegerError::Invalid(
            "discrete artifact does not bind this tokenizer SHA-256".into(),
        ));
    }
    let tokenizer = ByteBpeTokenizer::from_tokenizer_json_bytes(&bytes)
        .ok_or_else(|| IntegerError::Invalid("invalid discrete tokenizer JSON".into()))?;
    if tokenizer.vocab_size() != model.shape().vocabulary as usize {
        return Err(IntegerError::Invalid(
            "discrete tokenizer vocabulary mismatch".into(),
        ));
    }
    Ok((tokenizer, digest))
}

#[cfg(any(feature = "p1-count-serving", feature = "p4-only-client"))]
mod count {
    use super::*;
    use crate::discrete_d11::native_occurrence::lexical_commit::{LexicalHead, BOUND_BYTES};
    use std::{io::Read, path::Path};
    use uor_r4_count_runtime::p4_serving::{P4Session, P4State, S4SourceGate, S4SourceMode};

    pub fn load_lexical(path: &Path, engine: &P4State<'_>) -> Result<(LexicalHead, String)> {
        let state = engine
            .state_sha256()
            .ok_or_else(|| IntegerError::Invalid("P4 state has no identity".into()))?;
        let mut bytes = Vec::with_capacity(BOUND_BYTES + 1);
        std::fs::File::open(path)?
            .take((BOUND_BYTES + 1) as u64)
            .read_to_end(&mut bytes)?;
        Ok((
            LexicalHead::bind(&bytes, &state)?,
            hex::encode(Sha256::digest(&bytes)),
        ))
    }

    pub fn step(
        session: &mut P4Session,
        model: &IntegerDiscreteModel,
        engine: &P4State<'_>,
        read_enabled: bool,
        trace: bool,
        source: Option<(&S4SourceGate, S4SourceMode)>,
        lexical: Option<&LexicalHead>,
    ) -> Result<(u16, Option<serde_json::Value>)> {
        let (id, observation) = session
            .step_with_source(engine, read_enabled, trace, source)
            .map_err(|e| IntegerError::Invalid(e.to_string()))?;
        let lexical_choice = lexical
            .map(|head| head.commit(model, session.history(), session.last_scores_q48()))
            .transpose()?;
        let committed = lexical_choice.as_ref().map_or(id, |choice| choice.token);
        if let Some(st) = observation {
            let mut step_record = serde_json::json!({
                "token": st.token_id,
                "bucket": st.bucket,
                "highest_order": st.highest_order,
                "mass_q48": st.mass_q48,
                "top_ties": st.top_ties,
                "mass_sha256": st.mass_sha256,
                "prefix_sha256": st.prefix_sha256,
                "context_tokens": st.context_tokens,
                "pick_pos": st.pick_pos,
                "pick_distance": st.pick_distance,
                "pick_ties": st.pick_ties,
                "pick_successor": st.pick_successor,
                "pick_class": st.pick_class,
                "s3_pkey": st.s3_pkey,
                "s3_backoff_key": st.s3_backoff_key,
                "s3_mode": st.s3_mode,
                "s2_skip_keys": st.s2_skip_keys,
                "s2_skip_hit_mask": st.s2_skip_hit_mask,
                "cache_hit_state": st.cache_hit_state,
                "s4_role_scores": st.s4_role_scores,
                "s4_role_choice": st.s4_role_choice,
            });
            if let Some(source) = st.s4_source {
                step_record["s4_source"] = serde_json::json!({
                    "resolved_role": source.resolved_role,
                    "effective_role": source.effective_role,
                    "gate_index": source.gate_index,
                    "source_pos": source.source_pos,
                    "source_token": source.source_token,
                    "rival_token": source.rival_token,
                    "weight_i8": source.weight_i8,
                    "transfer_q48": source.transfer_q48,
                    "source_mass_before_q48": source.source_mass_before_q48,
                    "rival_mass_before_q48": source.rival_mass_before_q48,
                });
            }
            if let Some(choice) = &lexical_choice {
                step_record["prior_winner"] = serde_json::json!({
                    "token": st.token_id, "mass_q48": st.mass_q48, "top_ties": st.top_ties,
                });
                step_record["token"] = committed.into();
                step_record["mass_q48"] = choice.prior_q48.into();
                step_record["top_ties"] = choice.top_ties.into();
                step_record["lexical"] = serde_json::to_value(choice)?;
            }
            return Ok((committed, Some(step_record)));
        }
        Ok((committed, None))
    }
}

#[cfg(any(feature = "p1-count-serving", feature = "p4-only-client"))]
pub use count::{load_lexical, step};
