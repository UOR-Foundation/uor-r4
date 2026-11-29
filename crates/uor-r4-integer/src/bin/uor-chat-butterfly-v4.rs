//! Ordinary role history through the prepared lossless UORBFY04 transition.

use super::butterfly_common::{
    bound_tokenizer, prefix_hash, prompt_ids, prompt_with_source, read_bounded, verify_hash,
    Result, BOS, EOS, MAX_ARTIFACT_BYTES, MAX_OUTPUT_TOKENS, MAX_TOKENIZER_BYTES,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::ffi::{OsStr, OsString};
use std::fs::OpenOptions;
use std::io::{self, Write};
use std::ops::Range;
use std::path::Path;
use uor_r4_integer::ordinary_p4::MAX_MESSAGE_BYTES;
use uor_r4_native_vector::butterfly_rotor_v4::{
    ButterflyV4FastSession, ButterflyV4Model, ButterflyV4Prepared,
};
use uor_r4_tokenizer::ByteBpeTokenizer;

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct SourceAddress {
    messages_sha256: String,
    prefix_u16le_sha256: String,
    token_index: usize,
    token_id: u16,
    byte_start: usize,
    byte_end: usize,
}

/// Replay V2 newline normalization and retain a raw byte boundary for each
/// normalized byte boundary, including boundaries inside a UTF-8 scalar.
fn normalized_user_bytes(raw: &str) -> Result<(String, Vec<usize>)> {
    let raw = raw.as_bytes();
    let mut normalized = Vec::with_capacity(raw.len());
    let mut original_boundaries = Vec::with_capacity(raw.len() + 1);
    original_boundaries.push(0);
    let mut next = 0;
    while let Some(&byte) = raw.get(next) {
        next += 1;
        if byte == b'\r' {
            if raw.get(next) == Some(&b'\n') {
                next += 1;
            }
            normalized.push(b'\n');
        } else {
            normalized.push(byte);
        }
        original_boundaries.push(next);
    }
    Ok((String::from_utf8(normalized)?, original_boundaries))
}

impl SourceAddress {
    fn authenticate(
        &self,
        messages: &[u8],
        prefix: &[u16],
        user_range: Range<usize>,
        tokenizer: &ByteBpeTokenizer,
    ) -> Result<u16> {
        verify_hash(messages, &self.messages_sha256, "copy source messages")?;
        if prefix_hash(prefix) != self.prefix_u16le_sha256
            || !user_range.contains(&self.token_index)
            || prefix[self.token_index] != self.token_id
            || self.token_id <= EOS
        {
            return Err("copy source is outside the bound current user token stream".into());
        }
        #[derive(Deserialize)]
        struct Turn {
            content: String,
        }
        let turns: Vec<Turn> = serde_json::from_slice(messages)?;
        let current = turns.last().ok_or("missing current user content")?;
        let user_tokens = prefix[user_range.clone()]
            .iter()
            .copied()
            .map(u32::from)
            .collect::<Vec<_>>();
        let decoded = tokenizer.decode_bytes(&user_tokens);
        let (normalized, original_boundaries) = normalized_user_bytes(&current.content)?;
        let trimmed = normalized.trim();
        let trim_start = normalized.len() - normalized.trim_start().len();
        if decoded.strip_prefix(b" ") != Some(trimmed.as_bytes()) {
            return Err("current user message bytes differ from the encoded source".into());
        }
        let local_index = self.token_index - user_range.start;
        let framed_start = tokenizer.decode_bytes(&user_tokens[..local_index]).len();
        let token_bytes = tokenizer.decode_bytes(&[u32::from(self.token_id)]);
        let start = framed_start.saturating_sub(1);
        let end = (framed_start + token_bytes.len()).saturating_sub(1);
        if start >= end
            || end > trimmed.len()
            || original_boundaries[trim_start + start] != self.byte_start
            || original_boundaries[trim_start + end] != self.byte_end
        {
            return Err("copy source byte range disagrees with the original encoded token".into());
        }
        Ok(self.token_id)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    schema: String,
    checkpoint_sha256: String,
    tokenizer_sha256: String,
    dialogue_protocol: u32,
    vocab_size: usize,
    bos_id: u16,
    eos_id: u16,
}

impl Manifest {
    fn parse(bytes: &[u8], trusted_sha256: &str) -> Result<Self> {
        verify_hash(bytes, trusted_sha256, "manifest")?;
        let manifest: Self = serde_json::from_slice(bytes)?;
        if manifest.schema != "uor-r4.butterfly-v4-chat/1"
            || manifest.dialogue_protocol != 2
            || !(2..=4096).contains(&manifest.vocab_size)
            || manifest.bos_id != BOS
            || manifest.eos_id != EOS
        {
            return Err("unsupported Butterfly V4 chat manifest".into());
        }
        Ok(manifest)
    }

    fn prepare(&self, checkpoint: &[u8]) -> Result<ButterflyV4Prepared> {
        verify_hash(checkpoint, &self.checkpoint_sha256, "checkpoint")?;
        let model = ButterflyV4Model::from_bytes(checkpoint)?;
        if model.cfg.vocab != self.vocab_size {
            return Err("checkpoint vocabulary does not match manifest".into());
        }
        Ok(ButterflyV4Prepared::from_model(&model)?)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Stop {
    Eos,
    Cap,
    InvalidBos,
}

impl Stop {
    fn name(self) -> &'static str {
        match self {
            Self::Eos => "eos",
            Self::Cap => "cap",
            Self::InvalidBos => "invalid_bos",
        }
    }

    fn id(self) -> Option<u16> {
        match self {
            Self::Eos => Some(EOS),
            Self::InvalidBos => Some(BOS),
            Self::Cap => None,
        }
    }
}

fn decode_greedy(
    mut next: u16,
    cap: usize,
    mut step: impl FnMut(u16) -> Result<u16>,
) -> Result<(Vec<u32>, Stop)> {
    let mut content = Vec::with_capacity(cap);
    for _ in 0..cap {
        match next {
            EOS => return Ok((content, Stop::Eos)),
            BOS => return Ok((content, Stop::InvalidBos)),
            id => content.push(u32::from(id)),
        }
        // The published V4 replay commits the cap-th content token too. Its
        // resulting proposal lies outside the cap and never enters the trace.
        next = step(next)?;
    }
    Ok((content, Stop::Cap))
}

#[derive(Debug, PartialEq, Eq, Serialize)]
struct StateBoundary {
    tokens_seen: u64,
    carry_i32le_sha256: String,
    shift_hist_i32le_sha256: String,
}

fn word_hash(layers: &[Vec<i32>]) -> String {
    let mut hash = Sha256::new();
    for word in layers.iter().flatten() {
        hash.update(word.to_le_bytes());
    }
    hex::encode(hash.finalize())
}

impl StateBoundary {
    fn capture(session: &ButterflyV4FastSession) -> Self {
        Self {
            tokens_seen: session.tokens_seen,
            carry_i32le_sha256: word_hash(&session.carry),
            shift_hist_i32le_sha256: word_hash(&session.shift_hist),
        }
    }
}

fn reply(
    model: &ButterflyV4Prepared,
    prefix: &[u16],
    cap: usize,
    copy: Option<u16>,
    mut observe: impl FnMut(&ButterflyV4FastSession),
) -> Result<(Vec<u32>, Stop, u16)> {
    let (&last, head) = prefix.split_last().ok_or("empty encoded prompt")?;
    let mut session = model.new_session();
    for &id in head {
        model.step_greedy(id, &mut session)?;
    }
    let next = model.step_greedy(last, &mut session)?;
    observe(&session);
    let (content, stop) = decode_greedy(copy.unwrap_or(next), cap, |id| {
        let next = model.step_greedy(id, &mut session)?;
        observe(&session);
        Ok(next)
    })?;
    Ok((content, stop, next))
}

fn run(args: &[OsString], mut output: impl Write) -> Result<Stop> {
    let [manifest_path, manifest_pin, checkpoint_path, tokenizer_path, messages_path, cap, options @ ..] =
        args
    else {
        return Err(
            "expected MANIFEST TRUSTED_MANIFEST_SHA256 CHECKPOINT TOKENIZER MESSAGES MAX_TOKENS"
                .into(),
        );
    };
    let mut trace_path = None;
    let mut copy_path = None;
    for option in options.chunks(2) {
        match option {
            [flag, path] if flag == "--trace" && trace_path.is_none() => trace_path = Some(path),
            [flag, path] if flag == "--copy-source" && copy_path.is_none() => {
                copy_path = Some(path)
            }
            _ => return Err("unexpected Butterfly V4 option (see --help)".into()),
        }
    }
    let cap: usize = cap.to_str().ok_or("invalid token cap")?.parse()?;
    if !(1..=MAX_OUTPUT_TOKENS).contains(&cap) {
        return Err("MAX_TOKENS must be in 1..=1024".into());
    }
    let manifest_pin = manifest_pin.to_str().ok_or("invalid manifest hash")?;
    let manifest = Manifest::parse(
        &read_bounded(Path::new(manifest_path), 4096, "manifest")?,
        manifest_pin,
    )?;
    let tokenizer = bound_tokenizer(
        &read_bounded(Path::new(tokenizer_path), MAX_TOKENIZER_BYTES, "tokenizer")?,
        &manifest.tokenizer_sha256,
        manifest.vocab_size,
    )?;
    let messages = read_bounded(Path::new(messages_path), MAX_MESSAGE_BYTES, "messages")?;
    let (prefix, source_range) = if copy_path.is_some() {
        prompt_with_source(&messages, &tokenizer, "Butterfly V4")?
    } else {
        (prompt_ids(&messages, &tokenizer, "Butterfly V4")?, None)
    };
    let source = copy_path
        .map(|path| -> Result<Option<SourceAddress>> {
            Ok(serde_json::from_slice(&read_bounded(
                Path::new(path),
                4096,
                "copy source",
            )?)?)
        })
        .transpose()?
        .flatten();
    let copy = source
        .as_ref()
        .map(|address| {
            address.authenticate(
                &messages,
                &prefix,
                source_range.ok_or("missing current user token range")?,
                &tokenizer,
            )
        })
        .transpose()?;
    let model = manifest.prepare(&read_bounded(
        Path::new(checkpoint_path),
        MAX_ARTIFACT_BYTES,
        "checkpoint",
    )?)?;
    let mut states = trace_path.map(|_| Vec::with_capacity(cap + 1));
    let (content, stop, vocabulary_proposal) = reply(&model, &prefix, cap, copy, |state| {
        if let Some(states) = states.as_mut() {
            states.push(StateBoundary::capture(state));
        }
    })?;
    if let Some((path, states)) = trace_path.zip(states) {
        let emitted = content
            .iter()
            .copied()
            .chain(stop.id().map(u32::from))
            .collect::<Vec<_>>();
        let mut trace = serde_json::json!({
            "prefix": prefix,
            "prefix_u16le_sha256": prefix_hash(&prefix),
            "emitted": emitted,
            "stop": stop,
            "max_tokens": cap,
            "vocab_size": manifest.vocab_size,
            "bos_id": BOS,
            "eos_id": EOS,
            "checkpoint_sha256": manifest.checkpoint_sha256,
            "manifest_sha256": manifest_pin,
            "tokenizer_sha256": manifest.tokenizer_sha256,
            "state_boundaries": states,
        });
        if copy_path.is_some() {
            trace["vocabulary_proposal"] = vocabulary_proposal.into();
            trace["copy_source"] = serde_json::to_value(source)?;
        }
        let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;
        serde_json::to_writer(&mut file, &trace)?;
        writeln!(file)?;
    }
    output.write_all(&tokenizer.decode_bytes(&content))?;
    Ok(stop)
}

pub(super) fn usage() {
    eprintln!("Usage: uor-chat --butterfly-v4 MANIFEST TRUSTED_MANIFEST_SHA256 CHECKPOINT TOKENIZER MESSAGES MAX_TOKENS [--trace PATH] [--copy-source ADDRESS_JSON]");
}

pub(super) fn try_main() -> bool {
    let mut args = std::env::args_os().skip(1);
    if args.next().as_deref() != Some(OsStr::new("--butterfly-v4")) {
        return false;
    }
    let args = args.collect::<Vec<_>>();
    if args.len() == 1 && args[0] == "--help" {
        usage();
        return true;
    }
    match run(&args, io::stdout().lock()) {
        Ok(stop) => {
            eprintln!("stop={}", stop.name());
            if stop == Stop::InvalidBos {
                std::process::exit(1);
            }
        }
        Err(error) => {
            eprintln!("Butterfly V4: {error}");
            std::process::exit(1);
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::butterfly_common::fixture_tokenizer;
    use serde_json::json;
    use uor_r4_native_vector::{butterfly_rotor::LossKind, butterfly_rotor_v4::ButterflyV4Config};

    #[test]
    fn prepared_reply_matches_raw_reference_state_including_cap_feedback() -> Result<()> {
        let mut reference = ButterflyV4Model::new(ButterflyV4Config {
            vocab: 259,
            dim: 16,
            layers: 2,
            reglu_branches: 2,
            pkm_heads: 2,
            pkm_sub_keys: 4,
            loss_kind: LossKind::HuiBelkinRescaledSquare { pos_weight_k: 4 },
            seed: 17,
        })?;
        // Pin an exact score tie with a non-EOS winner. The first admissible
        // physical slot wins even though the logical token at slot 1 is id 68.
        const ANSWER: u16 = b'A' as u16 + 3;
        reference.coarse_centroids.fill(0);
        reference.readout_emb.fill(0);
        let mut perm: Vec<u16> = (0..4096).collect();
        perm.swap(usize::from(EOS), usize::from(ANSWER));
        reference.set_vocab_perm(perm)?;
        let artifact = reference.to_bytes();
        let tok_bytes = fixture_tokenizer();
        let bytes = serde_json::to_vec(&json!({
            "schema": "uor-r4.butterfly-v4-chat/1",
            "checkpoint_sha256": hex::encode(Sha256::digest(&artifact)),
            "tokenizer_sha256": hex::encode(Sha256::digest(&tok_bytes)),
            "dialogue_protocol": 2, "vocab_size": 259, "bos_id": 0, "eos_id": 1
        }))?;
        let pin = hex::encode(Sha256::digest(&bytes));
        let manifest = Manifest::parse(&bytes, &pin)?;
        let prepared = manifest.prepare(&artifact)?;
        assert!(Manifest::parse(&bytes, "wrong").is_err());
        assert!(manifest.prepare(b"wrong").is_err());
        assert!(
            bound_tokenizer(b"wrong", &manifest.tokenizer_sha256, manifest.vocab_size).is_err()
        );
        let tokenizer =
            bound_tokenizer(&tok_bytes, &manifest.tokenizer_sha256, manifest.vocab_size)?;
        let messages = br#"[
            {"role":"user","content":"Where?"},
            {"role":"assistant","content":"At home."},
            {"role":"user","content":"And now?"}
        ]"#;
        let prefix = prompt_ids(messages, &tokenizer, "Butterfly V4")?;
        let exact = b"<|bos|>User: Where?\nAssistant: At home.<|eos|>\nUser: And now?\nAssistant:";
        assert_eq!(
            tokenizer.decode_bytes(&prefix.iter().copied().map(u32::from).collect::<Vec<_>>()),
            exact
        );
        assert!(prompt_ids(b"[]", &tokenizer, "Butterfly V4").is_err());
        assert!(reply(&prepared, &[], 1, None, |_| {}).is_err());

        let mut boundaries = Vec::new();
        let (content, stop, _) = reply(&prepared, &prefix, 3, None, |state| {
            boundaries.push((
                state.tokens_seen,
                state.carry.clone(),
                state.shift_hist.clone(),
            ));
        })?;
        assert_eq!(content, vec![u32::from(ANSWER); 3]);
        assert_eq!(tokenizer.decode_bytes(&content), b"AAA");
        assert_eq!(stop, Stop::Cap);

        let mut state = reference.new_session();
        for &id in &prefix {
            reference.step(id, &mut state)?;
        }
        assert_eq!(boundaries.len(), 4);
        for (index, (tokens_seen, carry, history)) in boundaries.into_iter().enumerate() {
            assert_eq!(tokens_seen, (prefix.len() + index) as u64);
            assert_eq!(tokens_seen, state.tokens_seen);
            assert_eq!(carry, state.carry);
            assert_eq!(history, state.shift_hist);
            if index < content.len() {
                assert_eq!(reference.step(ANSWER, &mut state)?.greedy_token, ANSWER);
            }
        }
        // Source B comes from the latest user turn, and differs from the
        // frozen vocabulary winner A. No second proposal is supplied.
        let input = br#"[
            {"role":"user","content":"Old B"},
            {"role":"assistant","content":"At home."},
            {"role":"user","content":"New B  "}
        ]"#;
        let (prefix, range) = prompt_with_source(input, &tokenizer, "Butterfly V4")?;
        let range = range.ok_or("missing test source range")?;
        let copy_id = u16::from(b'B') + 3;
        let mut address = SourceAddress {
            messages_sha256: hex::encode(Sha256::digest(input)),
            prefix_u16le_sha256: prefix_hash(&prefix),
            token_index: range.end - 1,
            token_id: copy_id,
            byte_start: 4,
            byte_end: 5,
        };
        let copy = address.authenticate(input, &prefix, range.clone(), &tokenizer)?;
        let mut replay = reference.new_session();
        for &id in &prefix {
            reference.step(id, &mut replay)?;
        }
        let mut copied_states = Vec::new();
        let (content, stop, proposal) = reply(&prepared, &prefix, 2, Some(copy), |state| {
            copied_states.push((state.carry.clone(), state.shift_hist.clone()));
        })?;
        assert_eq!(content, [u32::from(copy_id), u32::from(ANSWER)]);
        assert_eq!(proposal, ANSWER);
        assert_eq!(stop, Stop::Cap);
        assert_eq!(copied_states.len(), 3);
        for (index, (carry, shift)) in copied_states.iter().enumerate() {
            assert_eq!(carry, &replay.carry);
            assert_eq!(shift, &replay.shift_hist);
            if let Some(id) = content.get(index) {
                assert_eq!(
                    reference.step(*id as u16, &mut replay)?.greedy_token,
                    ANSWER
                );
            }
        }
        address.byte_end = 6;
        assert!(address
            .authenticate(input, &prefix, range.clone(), &tokenizer)
            .is_err());
        address.byte_end = 5;
        address.token_index = prefix
            .iter()
            .position(|&id| id == copy_id)
            .ok_or("missing old B")?;
        assert!(address
            .authenticate(input, &prefix, range, &tokenizer)
            .is_err());
        Ok(())
    }

    #[test]
    fn source_coordinates_use_raw_bytes_across_v2_trim_and_newline_normalization() -> Result<()> {
        let tokenizer = ByteBpeTokenizer::from_tokenizer_json_bytes(&fixture_tokenizer())
            .ok_or("invalid fixture tokenizer")?;
        let input = serde_json::to_vec(&json!([{
            "role": "user", "content": " \u{2003}é\r\nX\rY\u{2003} "
        }]))?;
        let (prefix, range) = prompt_with_source(&input, &tokenizer, "Butterfly V4")?;
        let range = range.ok_or("missing test source range")?;
        let address = |piece: usize, byte_start, byte_end| SourceAddress {
            messages_sha256: hex::encode(Sha256::digest(&input)),
            prefix_u16le_sha256: prefix_hash(&prefix),
            token_index: range.start + piece,
            token_id: prefix[range.start + piece],
            byte_start,
            byte_end,
        };
        for (piece, start, end, byte) in [
            (1, 4, 5, 0xc3),
            (2, 5, 6, 0xa9),
            (3, 6, 8, b'\n'),
            (4, 8, 9, b'X'),
            (5, 9, 10, b'\n'),
            (6, 10, 11, b'Y'),
        ] {
            assert_eq!(
                address(piece, start, end).authenticate(
                    &input,
                    &prefix,
                    range.clone(),
                    &tokenizer
                )?,
                u16::from(byte) + 3
            );
        }
        for (piece, start, end) in [(0, 4, 4), (1, 0, 1), (2, 4, 6), (3, 6, 7), (3, 7, 8)] {
            assert!(address(piece, start, end)
                .authenticate(&input, &prefix, range.clone(), &tokenizer)
                .is_err());
        }
        Ok(())
    }

    #[test]
    fn terminal_proposals_are_never_fed_or_decoded() -> Result<()> {
        assert_eq!(
            decode_greedy(EOS, 8, |_| unreachable!())?,
            (vec![], Stop::Eos)
        );
        assert_eq!(
            decode_greedy(BOS, 8, |_| unreachable!())?,
            (vec![], Stop::InvalidBos)
        );
        let mut inputs = Vec::new();
        let (content, stop) = decode_greedy(7, 2, |id| {
            inputs.push(id);
            Ok(if id == 7 { 8 } else { EOS })
        })?;
        assert_eq!(inputs, [7, 8]);
        assert_eq!(content, [7, 8]);
        assert_eq!(stop, Stop::Cap);
        let (content, stop) = decode_greedy(7, 2, |id| {
            assert_eq!(id, 7);
            Ok(EOS)
        })?;
        assert_eq!(content, [7]);
        assert_eq!(stop.id(), Some(EOS));
        Ok(())
    }
}
