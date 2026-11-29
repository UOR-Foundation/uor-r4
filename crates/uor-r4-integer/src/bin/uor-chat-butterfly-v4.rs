//! Ordinary role history through the prepared lossless UORBFY04 transition.

use super::butterfly_common::{
    bound_tokenizer, prefix_hash, prompt_ids, read_bounded, verify_hash, Result, BOS, EOS,
    MAX_ARTIFACT_BYTES, MAX_OUTPUT_TOKENS, MAX_TOKENIZER_BYTES,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::ffi::{OsStr, OsString};
use std::fs::OpenOptions;
use std::io::{self, Write};
use std::path::Path;
use uor_r4_integer::ordinary_p4::MAX_MESSAGE_BYTES;
use uor_r4_native_vector::butterfly_rotor_v4::{
    ButterflyV4FastSession, ButterflyV4Model, ButterflyV4Prepared,
};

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
    mut observe: impl FnMut(&ButterflyV4FastSession),
) -> Result<(Vec<u32>, Stop)> {
    let (&last, head) = prefix.split_last().ok_or("empty encoded prompt")?;
    let mut session = model.new_session();
    for &id in head {
        model.step_greedy(id, &mut session)?;
    }
    let next = model.step_greedy(last, &mut session)?;
    observe(&session);
    decode_greedy(next, cap, |id| {
        let next = model.step_greedy(id, &mut session)?;
        observe(&session);
        Ok(next)
    })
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
    let trace_path = match options {
        [] => None,
        [flag, path] if flag == "--trace" => Some(path),
        _ => return Err("unexpected Butterfly V4 option (see --help)".into()),
    };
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
    let prefix = prompt_ids(&messages, &tokenizer, "Butterfly V4")?;
    let model = manifest.prepare(&read_bounded(
        Path::new(checkpoint_path),
        MAX_ARTIFACT_BYTES,
        "checkpoint",
    )?)?;
    let mut states = trace_path.map(|_| Vec::with_capacity(cap + 1));
    let (content, stop) = reply(&model, &prefix, cap, |state| {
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
        let trace = serde_json::json!({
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
        let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;
        serde_json::to_writer(&mut file, &trace)?;
        writeln!(file)?;
    }
    output.write_all(&tokenizer.decode_bytes(&content))?;
    Ok(stop)
}

pub(super) fn usage() {
    eprintln!("Usage: uor-chat --butterfly-v4 MANIFEST TRUSTED_MANIFEST_SHA256 CHECKPOINT TOKENIZER MESSAGES MAX_TOKENS [--trace PATH]");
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
        assert!(reply(&prepared, &[], 1, |_| {}).is_err());

        let mut boundaries = Vec::new();
        let (content, stop) = reply(&prepared, &prefix, 3, |state| {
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
