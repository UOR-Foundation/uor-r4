//! Ordinary role history through the prepared lossless UORBFY04 transition.

use super::butterfly_common::{
    bound_tokenizer, prefix_hash, prompt_ids_per_turn, prompt_with_source_per_turn, read_bounded,
    verify_hash, Result, BOS, EOS, MAX_ARTIFACT_BYTES, MAX_OUTPUT_TOKENS, MAX_TOKENIZER_BYTES,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::ffi::{OsStr, OsString};
use std::fs::OpenOptions;
use std::io::{self, Write};
use std::ops::Range;
use std::path::Path;
use uor_r4_integer::ordinary_p4::{split_user_source_question, MAX_MESSAGE_BYTES};
use uor_r4_native_vector::butterfly_rotor_v4::{
    ButterflyV4FastSession, ButterflyV4Model, ButterflyV4Prepared,
};
use uor_r4_native_vector::source_reader::{
    SourceCursor, SourceReader, ARTIFACT_LEN as READER_BYTES,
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
    mut choose: impl FnMut(usize, u16) -> Result<u16>,
    mut step: impl FnMut(u16) -> Result<u16>,
) -> Result<(Vec<u32>, Stop)> {
    let mut content = Vec::with_capacity(cap);
    for index in 0..cap {
        next = choose(index, next)?;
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

#[derive(Serialize)]
struct SourceEvent {
    action: &'static str,
    address: Option<usize>,
    cursor: Option<usize>,
    original_id: Option<u16>,
    writer_id: u16,
    emitted_id: u16,
}

impl SourceEvent {
    fn stock(action: &'static str, writer_id: u16) -> Self {
        Self {
            action,
            address: None,
            cursor: None,
            original_id: None,
            writer_id,
            emitted_id: writer_id,
        }
    }
}

struct LearnedSource {
    layout: &'static str,
    source_range: Option<Range<usize>>,
    question_range: Option<Range<usize>>,
    source: Vec<u32>,
    cursor: Option<SourceCursor>,
    terminal_eos: bool,
}

fn bound_reader(bytes: &[u8], pin: &str, tokenizer_sha256: &str) -> Result<SourceReader> {
    verify_hash(bytes, pin, "learned source reader")?;
    let reader = SourceReader::from_bytes(bytes)?;
    if hex::encode(reader.tokenizer_sha256()) != tokenizer_sha256 {
        return Err("learned source reader tokenizer differs from the V4 manifest".into());
    }
    Ok(reader)
}

impl LearnedSource {
    fn new(
        reader: &SourceReader,
        prefix: &[u16],
        user: Range<usize>,
        tokenizer: &ByteBpeTokenizer,
        terminal_eos: bool,
    ) -> Self {
        let ids: Vec<u32> = prefix[user.clone()]
            .iter()
            .copied()
            .map(u32::from)
            .collect();
        let mut state = Self {
            layout: "split",
            source_range: None,
            question_range: None,
            source: Vec::new(),
            cursor: None,
            terminal_eos,
        };
        let layout = match split_user_source_question(&ids, tokenizer) {
            Ok(layout) => layout,
            Err(reason) => {
                state.layout = reason.name();
                return state;
            }
        };
        state.source_range = Some(user.start + layout.source.start..user.start + layout.source.end);
        state.question_range =
            Some(user.start + layout.question.start..user.start + layout.question.end);
        state.source = ids[layout.source].to_vec();
        state.cursor = reader.select(&state.source, &ids[layout.question]);
        state
    }

    fn choose(&mut self, index: usize, writer_id: u16, prefix: &[u16]) -> Result<SourceEvent> {
        let Some(cursor) = self.cursor.as_mut() else {
            return Ok(SourceEvent::stock(
                if index == 0 { "abstain" } else { "stock" },
                writer_id,
            ));
        };
        if let Some((relative, original)) = cursor.next(&self.source) {
            let range = self
                .source_range
                .clone()
                .ok_or("selected source lacks original range")?;
            let address = range
                .start
                .checked_add(relative)
                .filter(|index| range.contains(index))
                .ok_or("learned source escaped original range")?;
            let original_id = u16::try_from(original)?;
            if original_id <= EOS || prefix.get(address) != Some(&original_id) {
                return Err(
                    "learned source disagrees with original token at selected address".into(),
                );
            }
            return Ok(SourceEvent {
                action: if index == 0 { "enter" } else { "continue" },
                address: Some(address),
                cursor: Some(cursor.position()),
                original_id: Some(original_id),
                writer_id,
                emitted_id: original_id,
            });
        }
        let mut event = SourceEvent::stock("release", writer_id);
        event.cursor = Some(cursor.position());
        self.cursor = None;
        if self.terminal_eos {
            event.action = "release_eos";
            event.emitted_id = EOS;
        }
        Ok(event)
    }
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
    choose: impl FnMut(usize, u16) -> Result<u16>,
    mut observe: impl FnMut(&ButterflyV4FastSession),
) -> Result<(Vec<u32>, Stop, u16)> {
    let (&last, head) = prefix.split_last().ok_or("empty encoded prompt")?;
    let mut session = model.new_session();
    for &id in head {
        model.step_greedy(id, &mut session)?;
    }
    let next = model.step_greedy(last, &mut session)?;
    observe(&session);
    let (content, stop) = decode_greedy(next, cap, choose, |id| {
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
    let mut learned_pin = None;
    let mut learned_eos = false;
    let mut options = options.iter();
    while let Some(flag) = options.next() {
        match flag.to_str() {
            Some("--trace") if trace_path.is_none() => {
                trace_path = Some(options.next().ok_or("--trace requires a path")?);
            }
            Some("--copy-source") if copy_path.is_none() => {
                copy_path = Some(options.next().ok_or("--copy-source requires a path")?);
            }
            Some("--learned-source") if learned_pin.is_none() => {
                let path = options.next().ok_or("--learned-source requires a path")?;
                let pin = options
                    .next()
                    .and_then(|value| value.to_str())
                    .ok_or("--learned-source requires a SHA-256 pin")?;
                learned_pin = Some((path, pin));
            }
            Some("--learned-source-eos") if !learned_eos => learned_eos = true,
            _ => return Err("unexpected Butterfly V4 option (see --help)".into()),
        }
    }
    if (copy_path.is_some() && learned_pin.is_some()) || (learned_eos && learned_pin.is_none()) {
        return Err(
            "learned source EOS requires a reader, and learned source excludes copy source".into(),
        );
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
    let (prefix, source_range) = if copy_path.is_some() || learned_pin.is_some() {
        prompt_with_source_per_turn(&messages, &tokenizer, "Butterfly V4")?
    } else {
        (
            prompt_ids_per_turn(&messages, &tokenizer, "Butterfly V4")?,
            None,
        )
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
                source_range
                    .clone()
                    .ok_or("missing current user token range")?,
                &tokenizer,
            )
        })
        .transpose()?;
    let learned = learned_pin
        .map(|(path, pin)| -> Result<_> {
            let bytes = read_bounded(Path::new(path), READER_BYTES, "learned source reader")?;
            let reader = bound_reader(&bytes, pin, &manifest.tokenizer_sha256)?;
            let user = source_range.ok_or("missing current user token range")?;
            Ok((
                LearnedSource::new(&reader, &prefix, user, &tokenizer, learned_eos),
                hex::encode(reader.training_sha256()),
                pin,
            ))
        })
        .transpose()?;
    let model = manifest.prepare(&read_bounded(
        Path::new(checkpoint_path),
        MAX_ARTIFACT_BYTES,
        "checkpoint",
    )?)?;
    let mut states = trace_path.map(|_| Vec::with_capacity(cap + 1));
    let mut learned = learned;
    let mut events = trace_path
        .filter(|_| learned.is_some())
        .map(|_| Vec::with_capacity(cap));
    let (content, stop, vocabulary_proposal) = reply(
        &model,
        &prefix,
        cap,
        |index, writer_id| {
            if let Some((state, _, _)) = learned.as_mut() {
                let event = state.choose(index, writer_id, &prefix)?;
                let emitted_id = event.emitted_id;
                if let Some(events) = events.as_mut() {
                    events.push(event);
                }
                return Ok(emitted_id);
            }
            Ok(if index == 0 {
                copy.unwrap_or(writer_id)
            } else {
                writer_id
            })
        },
        |state| {
            if let Some(states) = states.as_mut() {
                states.push(StateBoundary::capture(state));
            }
        },
    )?;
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
        if let Some((source, training_sha256, artifact_sha256)) = learned {
            trace["learned_source"] = serde_json::json!({
                "artifact_sha256": artifact_sha256,
                "training_sha256": training_sha256,
                "layout": source.layout,
                "source_range": source.source_range.map(|range| [range.start, range.end]),
                "question_range": source.question_range.map(|range| [range.start, range.end]),
                "events": events,
            });
        }
        let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;
        serde_json::to_writer(&mut file, &trace)?;
        writeln!(file)?;
    }
    output.write_all(&tokenizer.decode_bytes(&content))?;
    Ok(stop)
}

pub(super) fn usage() {
    eprintln!("Usage: uor-chat --butterfly-v4 MANIFEST TRUSTED_MANIFEST_SHA256 CHECKPOINT TOKENIZER MESSAGES MAX_TOKENS [--trace PATH] [--copy-source ADDRESS_JSON | --learned-source ARTIFACT SHA256 [--learned-source-eos]]");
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
    fn learned_reader_joins_original_ids_to_successive_decode_steps() -> Result<()> {
        use uor_r4_native_vector::source_reader::{ARTIFACT_MAGIC, PROTOTYPE_WORDS};

        let tokenizer_bytes = fixture_tokenizer();
        let tokenizer = ByteBpeTokenizer::from_tokenizer_json_bytes(&tokenizer_bytes).unwrap();
        let tokenizer_sha = Sha256::digest(tokenizer_bytes);
        let mut bytes = [0; READER_BYTES];
        bytes[..8].copy_from_slice(ARTIFACT_MAGIC);
        bytes[8..40].copy_from_slice(&tokenizer_sha);
        // Uniform positive entry with positive length preference admits the
        // entire short source, including its original framed leading space.
        bytes[72..76].copy_from_slice(&1i32.to_le_bytes());
        bytes[72 + PROTOTYPE_WORDS * 4..76 + PROTOTYPE_WORDS * 4]
            .copy_from_slice(&16i32.to_le_bytes());
        let pin = hex::encode(Sha256::digest(bytes));
        assert!(bound_reader(&bytes, &pin, "wrong tokenizer").is_err());
        assert!(bound_reader(&bytes, "wrong hash", &hex::encode(tokenizer_sha)).is_err());
        let error = run(
            &[
                "manifest",
                "manifest-pin",
                "checkpoint",
                "tokenizer",
                "messages",
                "8",
                "--learned-source",
                "reader",
            ]
            .map(OsString::from),
            io::sink(),
        )
        .unwrap_err();
        assert_eq!(error.to_string(), "--learned-source requires a SHA-256 pin");
        let reader = bound_reader(&bytes, &pin, &hex::encode(tokenizer_sha))?;
        let mut stale = bytes;
        stale[72] ^= 2;
        assert!(bound_reader(&stale, &pin, &hex::encode(tokenizer_sha)).is_err());
        let mut malformed = bytes;
        malformed[0] ^= 1;
        let malformed_pin = hex::encode(Sha256::digest(malformed));
        assert!(bound_reader(&malformed, &malformed_pin, &hex::encode(tokenizer_sha)).is_err());
        let input = br#"[{"role":"user","content":"B. What?"}]"#;
        let (prefix, user) = prompt_with_source_per_turn(input, &tokenizer, "Butterfly V4")?;
        let user = user.unwrap();
        let mut state = LearnedSource::new(&reader, &prefix, user.clone(), &tokenizer, true);
        assert_eq!(state.source_range, Some(user.start..user.start + 3));
        assert_eq!(state.question_range, Some(user.start + 3..user.end));
        let mut accepted = Vec::new();
        let mut actions = Vec::new();
        let (content, stop) = decode_greedy(
            9,
            8,
            |index, writer| {
                let event = state.choose(index, writer, &prefix)?;
                assert_eq!(event.writer_id, 9 + index as u16);
                assert_eq!(event.address, (index < 3).then_some(user.start + index));
                assert_eq!(event.cursor, Some((index + 1).min(3)));
                actions.push(event.action);
                Ok(event.emitted_id)
            },
            |original| {
                accepted.push(original);
                Ok(9 + accepted.len() as u16)
            },
        )?;
        assert_eq!(actions, ["enter", "continue", "continue", "release_eos"]);
        assert_eq!(
            content,
            accepted.into_iter().map(u32::from).collect::<Vec<_>>()
        );
        assert_eq!(tokenizer.decode_bytes(&content), b" B.");
        assert_eq!(stop, Stop::Eos);

        let reference = ButterflyV4Model::new(ButterflyV4Config {
            vocab: 259,
            dim: 16,
            layers: 2,
            reglu_branches: 2,
            pkm_heads: 2,
            pkm_sub_keys: 4,
            loss_kind: LossKind::HuiBelkinRescaledSquare { pos_weight_k: 4 },
            seed: 17,
        })?;
        let prepared = ButterflyV4Prepared::from_model(&reference)?;
        let mut state = LearnedSource::new(&reader, &prefix, user.clone(), &tokenizer, true);
        let mut replay = prepared.new_session();
        let mut expected = BOS;
        for &id in &prefix {
            expected = prepared.step_greedy(id, &mut replay)?;
        }
        let (emitted, stop, _) = reply(
            &prepared,
            &prefix,
            8,
            |index, writer| {
                assert_eq!(writer, expected);
                let id = state.choose(index, writer, &prefix)?.emitted_id;
                if id != EOS {
                    expected = prepared.step_greedy(id, &mut replay)?;
                }
                Ok(id)
            },
            |_| {},
        )?;
        assert_eq!(emitted, content);
        assert_eq!(stop, Stop::Eos);
        assert_eq!(replay.tokens_seen, (prefix.len() + emitted.len()) as u64);

        let mut state = LearnedSource::new(&reader, &prefix, user.clone(), &tokenizer, false);
        for index in 0..3 {
            state.choose(index, 9, &prefix)?;
        }
        let release = state.choose(3, 8, &prefix)?;
        assert_eq!(release.action, "release");
        assert_eq!(release.emitted_id, 8);
        assert_eq!(state.choose(4, 7, &prefix)?.emitted_id, 7);

        let mut state =
            LearnedSource::new(&reader, &prefix, user.start + 3..user.end, &tokenizer, true);
        assert_eq!(state.layout, "no_sentence_boundary");
        let absent = state.choose(0, 9, &prefix)?;
        assert_eq!(absent.action, "abstain");
        assert_eq!(absent.emitted_id, 9);
        Ok(())
    }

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
        let prefix = prompt_ids_per_turn(messages, &tokenizer, "Butterfly V4")?;
        let exact = b"<|bos|>User: Where?\nAssistant: At home.<|eos|>\nUser: And now?\nAssistant:";
        assert_eq!(
            tokenizer.decode_bytes(&prefix.iter().copied().map(u32::from).collect::<Vec<_>>()),
            exact
        );
        assert!(prompt_ids_per_turn(b"[]", &tokenizer, "Butterfly V4").is_err());

        // per-turn/v1: facts told as consecutive user turns, then the question.
        let per_turn = br#"[
            {"role":"user","content":"I work at the mill."},
            {"role":"user","content":"I live by the lake."},
            {"role":"user","content":"Where?"}
        ]"#;
        let prefix_pt = prompt_ids_per_turn(per_turn, &tokenizer, "Butterfly V4")?;
        assert_eq!(
            tokenizer.decode_bytes(&prefix_pt.iter().copied().map(u32::from).collect::<Vec<_>>()),
            b"<|bos|>User: I work at the mill.\nUser: I live by the lake.\nUser: Where?\nAssistant:"
                .as_slice()
        );
        let (_, range) = prompt_with_source_per_turn(per_turn, &tokenizer, "Butterfly V4")?;
        let range = range.ok_or("per-turn history has no current user span")?;
        assert_eq!(
            tokenizer.decode_bytes(
                &prefix_pt[range]
                    .iter()
                    .copied()
                    .map(u32::from)
                    .collect::<Vec<_>>()
            ),
            b" Where?".as_slice()
        );
        // The V3 and P4 alternation stays strict.
        assert!(crate::butterfly_common::prompt_ids(per_turn, &tokenizer, "Butterfly V3").is_err());
        for bad in [
            br#"[{"role":"assistant","content":"Hi."},{"role":"user","content":"Where?"}]"#.as_slice(),
            br#"[{"role":"user","content":"Where?"},{"role":"assistant","content":"Here."}]"#,
            br#"[{"role":"user","content":"A."},{"role":"assistant","content":"B."},{"role":"assistant","content":"C."},{"role":"user","content":"D?"}]"#,
            br#"[{"role":"user","content":"A."},{"role":"user","content":"  "},{"role":"user","content":"D?"}]"#,
            br#"[{"role":"system","content":"A."},{"role":"user","content":"D?"}]"#,
            br#"[{"role":"user","content":"A."},{"role":"system","content":"B."},{"role":"user","content":"D?"}]"#,
        ] {
            assert!(prompt_ids_per_turn(bad, &tokenizer, "Butterfly V4").is_err());
        }
        assert!(reply(&prepared, &[], 1, |_, id| Ok(id), |_| {}).is_err());

        let mut boundaries = Vec::new();
        let (content, stop, _) = reply(
            &prepared,
            &prefix,
            3,
            |_, id| Ok(id),
            |state| {
                boundaries.push((
                    state.tokens_seen,
                    state.carry.clone(),
                    state.shift_hist.clone(),
                ));
            },
        )?;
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
        let (prefix, range) = prompt_with_source_per_turn(input, &tokenizer, "Butterfly V4")?;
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
        let (content, stop, proposal) = reply(
            &prepared,
            &prefix,
            2,
            |index, writer| Ok(if index == 0 { copy } else { writer }),
            |state| {
                copied_states.push((state.carry.clone(), state.shift_hist.clone()));
            },
        )?;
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

    /// claude-466: `m2-fresh256` tells each fact in its own user turn (per-turn/v1). The V4
    /// client takes that history and encodes it as the replay does; V3's strict path refuses it;
    /// malformed per-turn histories are still refused.
    #[test]
    fn per_turn_histories_encode_exactly_and_malformed_ones_are_refused() -> Result<()> {
        let tokenizer = ByteBpeTokenizer::from_tokenizer_json_bytes(&fixture_tokenizer())
            .ok_or("invalid fixture tokenizer")?;
        let history = serde_json::to_vec(&json!([
            {"role": "user", "content": "I work at the mill."},
            {"role": "user", "content": "I live by the lake."},
            {"role": "user", "content": "Where?"}
        ]))?;
        let (prefix, range) = prompt_with_source_per_turn(&history, &tokenizer, "Butterfly V4")?;
        assert_eq!(prefix[0], BOS);
        let text: Vec<u8> = prefix[1..].iter().map(|&id| (id - 3) as u8).collect();
        assert_eq!(
            String::from_utf8(text)?,
            "User: I work at the mill.\nUser: I live by the lake.\nUser: Where?\nAssistant:"
        );
        let range = range.ok_or("missing source range")?;
        let source: Vec<u8> = prefix[range].iter().map(|&id| (id - 3) as u8).collect();
        assert_eq!(source, b" Where?");
        assert_eq!(
            prompt_ids_per_turn(&history, &tokenizer, "Butterfly V4")?,
            prefix
        );
        assert!(crate::butterfly_common::prompt_ids(&history, &tokenizer, "Butterfly V3").is_err());
        let with_reply = serde_json::to_vec(&json!([
            {"role": "user", "content": "I work at the mill."},
            {"role": "assistant", "content": "Noted."},
            {"role": "user", "content": "I live by the lake."},
            {"role": "user", "content": "Where?"}
        ]))?;
        assert!(prompt_ids_per_turn(&with_reply, &tokenizer, "Butterfly V4").is_ok());
        for bad in [
            json!([{"role": "assistant", "content": "Hi."}, {"role": "user", "content": "Where?"}]),
            json!([{"role": "user", "content": "I work at the mill."}, {"role": "assistant", "content": "Noted."}]),
            json!([{"role": "user", "content": "A."}, {"role": "assistant", "content": "B."},
                   {"role": "assistant", "content": "C."}, {"role": "user", "content": "Where?"}]),
            json!([{"role": "user", "content": ""}, {"role": "user", "content": "Where?"}]),
            json!([{"role": "system", "content": "Be brief."}, {"role": "user", "content": "Where?"}]),
            json!([]),
        ] {
            let bytes = serde_json::to_vec(&bad)?;
            assert!(
                prompt_ids_per_turn(&bytes, &tokenizer, "Butterfly V4").is_err(),
                "accepted {bad}"
            );
        }
        Ok(())
    }

    #[test]
    fn source_coordinates_use_raw_bytes_across_v2_trim_and_newline_normalization() -> Result<()> {
        let tokenizer = ByteBpeTokenizer::from_tokenizer_json_bytes(&fixture_tokenizer())
            .ok_or("invalid fixture tokenizer")?;
        let input = serde_json::to_vec(&json!([{
            "role": "user", "content": " \u{2003}é\r\nX\rY\u{2003} "
        }]))?;
        let (prefix, range) = prompt_with_source_per_turn(&input, &tokenizer, "Butterfly V4")?;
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
            decode_greedy(EOS, 8, |_, id| Ok(id), |_| unreachable!())?,
            (vec![], Stop::Eos)
        );
        assert_eq!(
            decode_greedy(BOS, 8, |_, id| Ok(id), |_| unreachable!())?,
            (vec![], Stop::InvalidBos)
        );
        let mut inputs = Vec::new();
        let (content, stop) = decode_greedy(
            7,
            2,
            |_, id| Ok(id),
            |id| {
                inputs.push(id);
                Ok(if id == 7 { 8 } else { EOS })
            },
        )?;
        assert_eq!(inputs, [7, 8]);
        assert_eq!(content, [7, 8]);
        assert_eq!(stop, Stop::Cap);
        let (content, stop) = decode_greedy(
            7,
            2,
            |_, id| Ok(id),
            |id| {
                assert_eq!(id, 7);
                Ok(EOS)
            },
        )?;
        assert_eq!(content, [7]);
        assert_eq!(stop.id(), Some(EOS));
        Ok(())
    }
}
