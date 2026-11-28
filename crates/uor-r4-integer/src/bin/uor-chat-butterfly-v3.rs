//! Cold text serving through the lossless V3 reference transition.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::error::Error;
use std::ffi::OsString;
use std::fs::{File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::Path;
use uor_r4_integer::ordinary_p4::{encode_discrete_messages, MAX_MESSAGE_BYTES};
use uor_r4_native_vector::butterfly_rotor_v3::{ButterflyV3Model, ButterflyV3Session};
use uor_r4_native_vector::release_action::{
    ReleaseAction, ReleaseHead, ReleaseScore, RELEASE_HEAD_BYTES, RELEASE_WIDTH,
};
use uor_r4_tokenizer::{dialogue::DialogueProtocol, ByteBpeTokenizer};

#[path = "uor-chat-butterfly-v3-source.rs"]
mod source;

const BOS: u16 = 0;
const EOS: u16 = 1;
const MAX_ARTIFACT_BYTES: usize = 128 * 1024 * 1024;
const MAX_TOKENIZER_BYTES: usize = 16 * 1024 * 1024;
const MAX_PROMPT_TOKENS: usize = 32_768;
const MAX_OUTPUT_TOKENS: usize = 1_024;
type Result<T> = std::result::Result<T, Box<dyn Error>>;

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
        if manifest.schema != "uor-r4.butterfly-v3-chat/1"
            || manifest.dialogue_protocol != 2
            || !(2..=4096).contains(&manifest.vocab_size)
            || manifest.bos_id != BOS
            || manifest.eos_id != EOS
        {
            return Err("unsupported Butterfly V3 chat manifest".into());
        }
        Ok(manifest)
    }
}

fn verify_hash(bytes: &[u8], pin: &str, label: &str) -> Result<()> {
    let actual = hex::encode(Sha256::digest(bytes));
    if actual != pin {
        return Err(format!("{label} SHA-256 mismatches its trusted pin").into());
    }
    Ok(())
}

fn read_bounded(path: &Path, max_bytes: usize, label: &str) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    File::open(path)?
        .take(max_bytes as u64 + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() > max_bytes {
        return Err(format!("{label} exceeds {max_bytes} bytes").into());
    }
    Ok(bytes)
}

fn bound_tokenizer(bytes: &[u8], manifest: &Manifest) -> Result<ByteBpeTokenizer> {
    verify_hash(bytes, &manifest.tokenizer_sha256, "tokenizer")?;
    let tokenizer =
        ByteBpeTokenizer::from_tokenizer_json_bytes(bytes).ok_or("invalid tokenizer JSON")?;
    if tokenizer.vocab_size() != manifest.vocab_size
        || tokenizer.token_id("<|bos|>") != Some(u32::from(BOS))
        || tokenizer.token_id("<|eos|>") != Some(u32::from(EOS))
    {
        return Err("tokenizer does not match manifest vocabulary or special IDs".into());
    }
    Ok(tokenizer)
}

fn prompt_ids(messages: &[u8], tokenizer: &ByteBpeTokenizer) -> Result<Vec<u16>> {
    let protocol = DialogueProtocol::literal_roles_v2(tokenizer)?;
    let encoder = protocol.bind(tokenizer)?;
    let ids = encode_discrete_messages(messages, &encoder, &protocol)?;
    if ids.len() > MAX_PROMPT_TOKENS {
        return Err("prompt exceeds the Butterfly V3 client token limit".into());
    }
    ids.into_iter()
        .map(|id| {
            if (id as usize) < tokenizer.vocab_size() {
                Ok(id as u16)
            } else {
                Err("prompt token outside the bound vocabulary".into())
            }
        })
        .collect()
}

#[derive(Debug, PartialEq, Eq)]
enum Stop {
    Eos,
    Cap,
    InvalidBos,
}

impl Stop {
    fn name(&self) -> &'static str {
        match self {
            Self::Eos => "eos",
            Self::Cap => "cap",
            Self::InvalidBos => "invalid_bos",
        }
    }
}

struct Successor<'a> {
    index: usize,
    pin: &'a str,
}

impl Successor<'_> {
    fn authenticated_id(&self, authority: Option<usize>, prefix: &[u16]) -> Option<u16> {
        if authority != Some(self.index) {
            return None;
        }
        let pin_input = format!(
            "uor-r4.v3-release-successor/1\n{}\n{}\n",
            source::prefix_hash(prefix),
            self.index
        );
        verify_hash(pin_input.as_bytes(), self.pin, "release successor").ok()?;
        prefix.get(self.index).copied().filter(|&id| id > EOS)
    }
}

#[derive(Clone, Copy, Serialize)]
#[serde(rename_all = "snake_case")]
enum EffectiveRelease {
    Eos,
    Advance,
    Native,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum ReleaseFeatureAt {
    Prefill,
    Release,
}

struct ReleaseFeature {
    position: usize,
    carry_i32le_sha256: String,
    score: ReleaseScore,
}

impl ReleaseFeature {
    fn capture(head: &ReleaseHead, session: &ButterflyV3Session, position: usize) -> Result<Self> {
        let carry = session
            .carry
            .last()
            .and_then(|carry| carry.as_slice().try_into().ok())
            .ok_or("native release carry has invalid width")?;
        Ok(Self {
            position,
            carry_i32le_sha256: carry_hash(carry),
            score: head.score(carry),
        })
    }
}

fn carry_hash(carry: &[i32; RELEASE_WIDTH]) -> String {
    let mut hash = Sha256::new();
    for word in carry {
        hash.update(word.to_le_bytes());
    }
    hex::encode(hash.finalize())
}

#[derive(Serialize)]
struct ReleaseDecision {
    position: usize,
    carry_i32le_sha256: String,
    native_id: u16,
    eos_distance: u64,
    advance_distance: u64,
    elected_action: &'static str,
    effective_action: EffectiveRelease,
    claimed_source_index: Option<usize>,
    authorized_source_index: Option<usize>,
    source_authenticated: bool,
    committed_id: Option<u16>,
    advance_feedback: bool,
}

impl ReleaseDecision {
    fn new(
        position: usize,
        native_id: u16,
        feature: ReleaseFeature,
        claim: Option<&Successor<'_>>,
        authority: Option<usize>,
        prefix: &[u16],
    ) -> Self {
        let score = feature.score;
        let verified = claim.and_then(|claim| claim.authenticated_id(authority, prefix));
        let (elected_action, effective_action, committed_id) = match (score.action, verified) {
            (ReleaseAction::Eos, _) => ("eos", EffectiveRelease::Eos, Some(EOS)),
            (ReleaseAction::Advance, Some(id)) => ("advance", EffectiveRelease::Advance, Some(id)),
            (ReleaseAction::Advance, None) => ("advance", EffectiveRelease::Native, None),
            (ReleaseAction::Abstain, _) => ("abstain", EffectiveRelease::Native, None),
        };
        Self {
            position,
            carry_i32le_sha256: feature.carry_i32le_sha256,
            native_id,
            eos_distance: score.eos_distance,
            advance_distance: score.advance_distance,
            elected_action,
            effective_action,
            claimed_source_index: claim.map(|claim| claim.index),
            authorized_source_index: authority,
            source_authenticated: verified.is_some(),
            committed_id: committed_id.or_else(|| (native_id != BOS).then_some(native_id)),
            advance_feedback: false,
        }
    }

    fn apply(
        &mut self,
        ids: &mut Vec<u32>,
        cap: usize,
        step: impl FnOnce(u16) -> Result<u16>,
    ) -> Result<u16> {
        match self.effective_action {
            EffectiveRelease::Eos => Ok(EOS),
            EffectiveRelease::Advance => {
                let id = self
                    .committed_id
                    .ok_or("authenticated advance lacks an ID")?;
                ids.push(u32::from(id));
                if ids.len() == cap {
                    return Ok(self.native_id);
                }
                let next = step(id)?;
                self.advance_feedback = true;
                Ok(next)
            }
            EffectiveRelease::Native => Ok(self.native_id),
        }
    }
}

fn decode_greedy(
    mut token: u16,
    cap: usize,
    mut step: impl FnMut(u16) -> Result<u16>,
) -> Result<(Vec<u32>, Stop)> {
    let mut ids = Vec::new();
    while ids.len() < cap {
        match token {
            EOS => return Ok((ids, Stop::Eos)),
            BOS => return Ok((ids, Stop::InvalidBos)),
            _ => ids.push(u32::from(token)),
        }
        if ids.len() < cap {
            token = step(token)?;
        }
    }
    Ok((ids, Stop::Cap))
}

fn run(args: &[OsString]) -> Result<Stop> {
    let [manifest_path, manifest_sha256, checkpoint_path, tokenizer_path, messages_path, cap, options @ ..] =
        args
    else {
        return Err(
            "expected MANIFEST TRUSTED_MANIFEST_SHA256 CHECKPOINT TOKENIZER MESSAGES MAX_TOKENS"
                .into(),
        );
    };
    let mut options = options;
    let mut trace_path = None;
    let mut source_request = None;
    let mut release_request = None;
    let mut release_feature_at = None;
    let mut successor = None;
    while !options.is_empty() {
        match options {
            [flag, path, rest @ ..] if flag == "--trace" && trace_path.is_none() => {
                trace_path = Some(path);
                options = rest;
            }
            [flag, path, pin, rest @ ..]
                if flag == "--source-action" && source_request.is_none() =>
            {
                source_request = Some((path, pin));
                options = rest;
            }
            [flag, path, pin, rest @ ..]
                if flag == "--release-head" && release_request.is_none() =>
            {
                release_request = Some((path, pin));
                options = rest;
            }
            [flag, time, rest @ ..]
                if flag == "--release-head-at" && release_feature_at.is_none() =>
            {
                release_feature_at = Some(match time.to_str() {
                    Some("prefill") => ReleaseFeatureAt::Prefill,
                    Some("release") => ReleaseFeatureAt::Release,
                    _ => return Err("--release-head-at expects prefill or release".into()),
                });
                options = rest;
            }
            [flag, index, pin, rest @ ..]
                if flag == "--release-successor" && successor.is_none() =>
            {
                successor = Some(Successor {
                    index: index.to_str().ok_or("invalid successor index")?.parse()?,
                    pin: pin.to_str().ok_or("invalid successor hash")?,
                });
                options = rest;
            }
            _ => return Err("unexpected Butterfly V3 option (see --help)".into()),
        }
    }
    if release_feature_at.is_some() && release_request.is_none() {
        return Err("--release-head-at requires --release-head".into());
    }
    if successor.is_some() && (source_request.is_none() || release_request.is_none()) {
        return Err("--release-successor requires --source-action and --release-head".into());
    }
    let cap: usize = cap.to_str().ok_or("invalid token cap")?.parse()?;
    if !(1..=MAX_OUTPUT_TOKENS).contains(&cap) {
        return Err("MAX_TOKENS must be in 1..=1024".into());
    }
    let manifest_bytes = read_bounded(Path::new(manifest_path), 4096, "manifest")?;
    let manifest = Manifest::parse(
        &manifest_bytes,
        manifest_sha256.to_str().ok_or("invalid manifest hash")?,
    )?;
    let tokenizer_bytes =
        read_bounded(Path::new(tokenizer_path), MAX_TOKENIZER_BYTES, "tokenizer")?;
    let tokenizer = bound_tokenizer(&tokenizer_bytes, &manifest)?;
    let messages = read_bounded(Path::new(messages_path), MAX_MESSAGE_BYTES, "messages")?;
    let ids = prompt_ids(&messages, &tokenizer)?;
    let mut action = source_request
        .map(|(path, pin)| {
            source::plan(
                &read_bounded(Path::new(path), 4096, "source action")?,
                pin.to_str().ok_or("invalid source authority hash")?,
                &messages,
                &ids,
                &tokenizer,
                &tokenizer_bytes,
            )
        })
        .transpose()?;
    let checkpoint = read_bounded(Path::new(checkpoint_path), MAX_ARTIFACT_BYTES, "checkpoint")?;
    verify_hash(&checkpoint, &manifest.checkpoint_sha256, "checkpoint")?;
    let model = ButterflyV3Model::from_bytes(&checkpoint)?;
    if model.cfg.vocab != manifest.vocab_size {
        return Err("checkpoint vocabulary does not match manifest".into());
    }
    let release_head = release_request
        .map(|(path, pin)| -> Result<_> {
            if model.cfg.dim != RELEASE_WIDTH {
                return Err("release head width does not match the native carry".into());
            }
            let bytes = read_bounded(Path::new(path), RELEASE_HEAD_BYTES, "release head")?;
            let pin = pin.to_str().ok_or("invalid release head hash")?;
            verify_hash(&bytes, pin, "release head")?;
            let mut model_pin = [0; 32];
            hex::decode_to_slice(&manifest.checkpoint_sha256, &mut model_pin)?;
            Ok((ReleaseHead::from_bytes(&bytes, model_pin)?, pin))
        })
        .transpose()?;
    let mut session = model.new_session();
    let mut next = None;
    for &id in &ids {
        next = Some(model.step(id, &mut session)?.greedy_token);
    }
    let mut next = next.ok_or("empty encoded prompt")?;
    let mut response_ids = Vec::new();
    let mut release_decision = None;
    let mut release_feature_position = None;
    if let Some(action) = action.as_mut() {
        let mut prefill_feature = None;
        if let Some((head, _)) = &release_head {
            if release_feature_at == Some(ReleaseFeatureAt::Prefill)
                && !action.planned_emitted_ids.is_empty()
                && action.planned_emitted_ids.len() < cap
            {
                prefill_feature = Some(ReleaseFeature::capture(head, &session, ids.len())?);
            }
        }
        action.state_before_sha256 = Some(source::state_hash(&session));
        for &id in action.planned_emitted_ids.iter().take(cap) {
            action.native_proposal_ids.push(next);
            action.committed_ids.push(id);
            response_ids.push(u32::from(id));
            // Preserve the normal cap semantics. The last capped ID has no
            // subsequent decision and therefore has no feedback transition.
            if response_ids.len() < cap {
                if response_ids.len() == action.planned_emitted_ids.len() {
                    action.state_before_release_feedback_sha256 =
                        Some(source::state_hash(&session));
                }
                next = model.step(id, &mut session)?.greedy_token;
                action.feedback_count += 1;
            }
        }
        action.state_after_sha256 = Some(source::state_hash(&session));
        if !response_ids.is_empty() && response_ids.len() < cap {
            let position = ids.len() + response_ids.len();
            action.release_position = Some(position);
            action.native_release_id = Some(next);
            if let Some((head, _)) = &release_head {
                let feature = match release_feature_at {
                    Some(ReleaseFeatureAt::Prefill) => {
                        prefill_feature.ok_or("missing prefill release feature")?
                    }
                    _ => ReleaseFeature::capture(head, &session, position)?,
                };
                release_feature_position = Some(feature.position);
                let mut decision = ReleaseDecision::new(
                    position,
                    next,
                    feature,
                    successor.as_ref(),
                    action.authorized_successor(),
                    &ids,
                );
                next = decision.apply(&mut response_ids, cap, |id| {
                    Ok(model.step(id, &mut session)?.greedy_token)
                })?;
                release_decision = Some(decision);
            }
        }
    }
    let stop = if response_ids.len() == cap {
        Stop::Cap
    } else {
        let (native, stop) = decode_greedy(next, cap - response_ids.len(), |id| {
            Ok(model.step(id, &mut session)?.greedy_token)
        })?;
        response_ids.extend(native);
        stop
    };
    if let Some(path) = trace_path {
        let mut emitted = response_ids.clone();
        match stop {
            Stop::Eos => emitted.push(u32::from(EOS)),
            Stop::InvalidBos => emitted.push(u32::from(BOS)),
            Stop::Cap => {}
        }
        let mut trace = serde_json::json!({
            "prefix": ids,
            "prefix_u16le_sha256": source::prefix_hash(&ids),
            "emitted": emitted,
            "stop": stop.name()
        });
        if let Some(action) = action {
            trace["source_action"] = serde_json::to_value(action)?;
        }
        if let Some((_, pin)) = release_head {
            trace["release_action"] = serde_json::json!({
                "head_sha256": pin,
                "decision": release_decision
            });
            if let Some(time) = release_feature_at {
                trace["release_action"]["feature_at"] = serde_json::to_value(time)?;
                let feature = release_feature_position.zip(release_decision.as_ref()).map(
                    |(position, decision)| {
                        serde_json::json!({
                            "position": position,
                            "carry_i32le_sha256": decision.carry_i32le_sha256,
                        })
                    },
                );
                trace["release_action"]["feature"] = serde_json::to_value(feature)?;
            }
        }
        let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;
        serde_json::to_writer(&mut file, &trace)?;
        writeln!(file)?;
    }
    io::stdout()
        .lock()
        .write_all(&tokenizer.decode_bytes(&response_ids))?;
    Ok(stop)
}

pub(super) fn usage() {
    eprintln!("Usage: uor-chat --butterfly-v3 MANIFEST TRUSTED_MANIFEST_SHA256 CHECKPOINT TOKENIZER MESSAGES MAX_TOKENS [--trace PATH] [--source-action PATH TRUSTED_SHA256] [--release-head PATH SHA256] [--release-head-at prefill|release] [--release-successor ABSOLUTE_INDEX SHA256]");
}

pub(super) fn try_main() -> bool {
    let mut args = std::env::args_os().skip(1);
    if args.next().as_deref() != Some(std::ffi::OsStr::new("--butterfly-v3")) {
        return false;
    }
    let args = args.collect::<Vec<_>>();
    if args.len() == 1 && args[0] == "--help" {
        usage();
        return true;
    }
    match run(&args) {
        Ok(Stop::Eos) => eprintln!("stop=eos"),
        Ok(Stop::Cap) => eprintln!("stop=cap"),
        Ok(Stop::InvalidBos) => {
            eprintln!("stop=invalid_bos");
            std::process::exit(1);
        }
        Err(error) => {
            eprintln!("Butterfly V3: {error}");
            std::process::exit(1);
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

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

    fn fixture_manifest(tokenizer: &[u8]) -> serde_json::Value {
        json!({
            "schema": "uor-r4.butterfly-v3-chat/1",
            "checkpoint_sha256": hex::encode(Sha256::digest(b"fixture")),
            "tokenizer_sha256": hex::encode(Sha256::digest(tokenizer)),
            "dialogue_protocol": 2, "vocab_size": 259, "bos_id": 0, "eos_id": 1
        })
    }

    fn parse_fixture(value: &serde_json::Value) -> Result<Manifest> {
        let bytes = serde_json::to_vec(value)?;
        Manifest::parse(&bytes, &hex::encode(Sha256::digest(&bytes)))
    }

    fn fixture_head(checkpoint: &[u8], prototypes: [[i32; RELEASE_WIDTH]; 2]) -> Vec<u8> {
        use uor_r4_native_vector::release_action::RELEASE_STEP;

        let mut bytes = b"UORREL01".to_vec();
        for word in [1, RELEASE_WIDTH as u32, RELEASE_STEP] {
            bytes.extend(word.to_le_bytes());
        }
        bytes.extend(Sha256::digest(checkpoint));
        bytes.extend(Sha256::digest(b"finite fixture only"));
        bytes.extend(1u32.to_le_bytes());
        bytes.extend(1u32.to_le_bytes());
        for word in prototypes.into_iter().flatten() {
            bytes.extend(word.to_le_bytes());
        }
        bytes
    }

    fn successor_pin(prefix: &str, index: usize) -> String {
        hex::encode(Sha256::digest(
            format!("uor-r4.v3-release-successor/1\n{prefix}\n{index}\n").as_bytes(),
        ))
    }

    #[test]
    fn manifest_and_inputs_fail_closed() -> Result<()> {
        let tokenizer = fixture_tokenizer();
        let mut manifest = fixture_manifest(&tokenizer);
        assert!(Manifest::parse(&serde_json::to_vec(&manifest)?, "different").is_err());
        assert!(Manifest::parse(b"{", &hex::encode(Sha256::digest(b"{"))).is_err());
        let bound = parse_fixture(&manifest)?;
        assert!(verify_hash(b"fixture", &bound.checkpoint_sha256, "checkpoint").is_ok());
        assert!(verify_hash(b"changed", &bound.checkpoint_sha256, "checkpoint").is_err());
        assert!(bound_tokenizer(b"changed", &bound).is_err());
        manifest["dialogue_protocol"] = json!(1);
        assert!(parse_fixture(&manifest).is_err());
        manifest["dialogue_protocol"] = json!(2);
        manifest["bos_id"] = json!(1);
        assert!(parse_fixture(&manifest).is_err());
        Ok(())
    }

    #[test]
    fn shared_chat_encoding_uses_original_ids_and_preserves_completed_eos() -> Result<()> {
        let bytes = fixture_tokenizer();
        let manifest = parse_fixture(&fixture_manifest(&bytes))?;
        let tokenizer = bound_tokenizer(&bytes, &manifest)?;
        let messages = serde_json::to_vec(&json!([
            {"role":"user","content":"Hi"},
            {"role":"assistant","content":"Hello"},
            {"role":"user","content":"é"}
        ]))?;
        let ids = prompt_ids(&messages, &tokenizer)?;
        assert_eq!(ids.first(), Some(&BOS));
        assert_eq!(ids.iter().filter(|&&id| id == EOS).count(), 1);
        assert!(ids.windows(2).any(|pair| pair == [198, 172]));
        assert_eq!(tokenizer.decode_bytes(&[198, 172]), "é".as_bytes());
        assert!(prompt_ids(b"[]", &tokenizer).is_err());
        assert!(prompt_ids(br#"[{"role":"assistant","content":"bad"}]"#, &tokenizer).is_err());
        assert!(prompt_ids(br#"[{"role":"user","content":"<|eos|>"}]"#, &tokenizer).is_err());
        Ok(())
    }

    #[test]
    fn greedy_uses_observed_tokens_and_respects_eos_and_cap() -> Result<()> {
        let (ids, stop) = decode_greedy(198, 3, |token| match token {
            198 => Ok(172),
            172 => Ok(EOS),
            _ => Err("unexpected self-fed ID".into()),
        })?;
        assert_eq!(ids, [198, 172]);
        assert_eq!(stop, Stop::Eos);
        assert_eq!(
            decode_greedy(198, 1, |_| Err("stepped past cap".into()))?,
            (vec![198], Stop::Cap)
        );
        assert_eq!(
            decode_greedy(BOS, 2, |_| Err("stepped BOS".into()))?,
            (vec![], Stop::InvalidBos)
        );
        Ok(())
    }

    #[test]
    fn codec_rejects_pinned_but_malformed_artifact() -> Result<()> {
        let manifest = parse_fixture(&fixture_manifest(&fixture_tokenizer()))?;
        verify_hash(b"fixture", &manifest.checkpoint_sha256, "checkpoint")?;
        assert!(ButterflyV3Model::from_bytes(b"fixture").is_err());
        Ok(())
    }

    #[test]
    fn release_feature_option_rejects_invalid_combinations_before_reading_files() {
        let base = [
            "missing-manifest",
            "pin",
            "model",
            "tokenizer",
            "messages",
            "1",
        ];
        for (options, expected) in [
            (
                &["--release-head-at", "prefill"][..],
                "--release-head-at requires --release-head",
            ),
            (
                &["--release-head", "head", "pin", "--release-head-at", "late"],
                "--release-head-at expects prefill or release",
            ),
            (
                &["--release-head", "head", "pin", "--release-head-at"],
                "unexpected Butterfly V3 option",
            ),
            (
                &[
                    "--release-head-at",
                    "prefill",
                    "--release-head-at",
                    "release",
                ],
                "unexpected Butterfly V3 option",
            ),
            (
                &[
                    "--release-head",
                    "one",
                    "pin",
                    "--release-head",
                    "two",
                    "pin",
                ],
                "unexpected Butterfly V3 option",
            ),
            (
                &["--release-head", "head", "pin", "prefill"],
                "unexpected Butterfly V3 option",
            ),
        ] {
            let args: Vec<OsString> = base.iter().chain(options).map(OsString::from).collect();
            assert!(run(&args).unwrap_err().to_string().contains(expected));
        }
    }

    #[test]
    fn cold_cli_imports_a_synthetic_checkpoint_and_stops_at_observed_eos() -> Result<()> {
        use uor_r4_native_vector::butterfly_rotor::LossKind;
        use uor_r4_native_vector::butterfly_rotor_v3::ButterflyV3Config;

        let mut model = ButterflyV3Model::new(ButterflyV3Config {
            vocab: 259,
            dim: RELEASE_WIDTH,
            layers: 2,
            ffn_branches: 1,
            pkm_sub_keys: 2,
            pkm_key_dim: 4,
            loss_kind: LossKind::Sparsemax64,
            seed: 1,
        })?;
        let timed_checkpoint = model.to_bytes();
        model.embeddings.fill(0);
        model.coarse_centroids.fill(0);
        let checkpoint = model.to_bytes();
        let tokenizer = fixture_tokenizer();
        let mut manifest = fixture_manifest(&tokenizer);
        manifest["checkpoint_sha256"] = json!(hex::encode(Sha256::digest(&checkpoint)));
        let bytes = serde_json::to_vec(&manifest)?;
        let base = std::env::temp_dir().join(format!("uor-bfy03-cli-test-{}", std::process::id()));
        std::fs::create_dir(&base)?;
        let check = || -> Result<Stop> {
            let mut paths = Vec::new();
            for (file, data) in [
                ("manifest.json", bytes.as_slice()),
                ("model.uorbfy03", checkpoint.as_slice()),
                ("tokenizer.json", tokenizer.as_slice()),
                (
                    "messages.json",
                    br#"[{"role":"user","content":"HiH"}]"#.as_slice(),
                ),
            ] {
                let path = base.join(file);
                std::fs::write(&path, data)?;
                paths.push(path.into_os_string());
            }
            paths.insert(1, hex::encode(Sha256::digest(&bytes)).into());
            paths.push("2".into());
            let trace_path = base.join("trace.json");
            paths.push("--trace".into());
            paths.push(trace_path.clone().into_os_string());
            let stop = run(&paths)?;
            let trace: serde_json::Value = serde_json::from_slice(&std::fs::read(&trace_path)?)?;
            assert_eq!(trace["prefix"][0], BOS);
            assert_eq!(trace["emitted"], json!([EOS]));
            assert_eq!(trace["stop"], "eos");
            assert_eq!(
                trace["prefix_u16le_sha256"].as_str().map(str::len),
                Some(64)
            );
            assert!(trace.get("source_action").is_none());
            let prefix = trace["prefix_u16le_sha256"]
                .as_str()
                .ok_or("prefix digest")?;
            let first_user = hex::encode(Sha256::digest(b"HiH"));
            let pin = hex::encode(Sha256::digest(
                format!("uor-r4.v3-source-authority/1\n{prefix}\n{first_user}\n0\n2\n").as_bytes(),
            ));
            let authority = json!({
                "prefix_sha256": prefix, "first_user_sha256": first_user, "raw_bytes": [0, 2]
            });
            let action_path = base.join("source.json");
            let request = json!({"authority": authority, "claim": authority});
            let mut copy_args = paths[..6].to_vec();
            for (name, cap, request, trusted_pin) in [
                ("copy", "4", request.clone(), pin.as_str()),
                ("cap_at_release", "3", request.clone(), pin.as_str()),
                ("cap_before_release", "2", request.clone(), pin.as_str()),
                (
                    "missing",
                    "4",
                    json!({"authority":null,"claim":null}),
                    pin.as_str(),
                ),
                ("wrong_pin", "4", request.clone(), "invalid"),
                (
                    "wrong_claim",
                    "4",
                    json!({"authority": authority, "claim": {
                        "prefix_sha256": prefix, "first_user_sha256": first_user, "raw_bytes":[0,1]
                    }}),
                    pin.as_str(),
                ),
            ] {
                let trace_path = base.join(format!("{name}.json"));
                std::fs::write(&action_path, serde_json::to_vec(&request)?)?;
                copy_args[5] = cap.into();
                let options: Vec<OsString> = vec![
                    "--source-action".into(),
                    action_path.clone().into_os_string(),
                    trusted_pin.into(),
                    "--trace".into(),
                    trace_path.clone().into_os_string(),
                ];
                run(&[copy_args.as_slice(), options.as_slice()].concat())?;
                let trial: serde_json::Value = serde_json::from_slice(&std::fs::read(trace_path)?)?;
                let action = &trial["source_action"];
                assert_eq!(trace["prefix"], trial["prefix"]);
                match name {
                    "copy" => {
                        assert_eq!(action["route"], "direct");
                        assert_eq!(action["feedback_count"], 3);
                        assert_eq!(action["native_release_id"], EOS);
                        assert_eq!(
                            action["release_position"],
                            trace["prefix"].as_array().ok_or("prefix")?.len() + 3
                        );
                        assert_eq!(trial["emitted"], json!([35, 75, 108, EOS]));
                        assert_eq!(trial["stop"], "eos");
                        let mut session = model.new_session();
                        let prefix: Vec<u16> = serde_json::from_value(trace["prefix"].clone())?;
                        let mut proposal = None;
                        for token in prefix {
                            proposal = Some(model.step(token, &mut session)?.greedy_token);
                        }
                        assert_eq!(action["state_before_sha256"], source::state_hash(&session));
                        let first_proposal = proposal.ok_or("prefix produced no proposal")?;
                        let mut proposals = vec![first_proposal];
                        for token in [35, 75] {
                            proposals.push(model.step(token, &mut session)?.greedy_token);
                        }
                        assert_eq!(proposals[0], EOS);
                        assert_eq!(action["native_proposal_ids"], json!(proposals));
                        assert_eq!(
                            action["state_before_release_feedback_sha256"],
                            source::state_hash(&session)
                        );
                        model.step(108, &mut session)?;
                        assert_eq!(action["state_after_sha256"], source::state_hash(&session));
                    }
                    "cap_at_release" | "cap_before_release" => {
                        let cap = cap.parse::<usize>()?;
                        assert_eq!(action["route"], "direct");
                        assert_eq!(action["feedback_count"], cap - 1);
                        assert_eq!(action["committed_ids"], json!(&[35, 75, 108][..cap]));
                        assert_eq!(action["native_proposal_ids"], json!(vec![EOS; cap]));
                        assert!(action["native_release_id"].is_null());
                        assert!(action["release_position"].is_null());
                        assert!(action["state_before_release_feedback_sha256"].is_null());
                        assert_eq!(trial["stop"], "cap");
                    }
                    "missing" | "wrong_pin" | "wrong_claim" => {
                        assert_eq!(action["route"], "abstain");
                        assert_eq!(action["feedback_count"], 0);
                        assert_eq!(action["native_proposal_ids"], json!([]));
                        assert_eq!(action["state_before_sha256"], action["state_after_sha256"]);
                        assert_eq!(trial["emitted"], trace["emitted"]);
                        assert_eq!(trial["stop"], trace["stop"]);
                    }
                    _ => return Err("unnamed source action scenario".into()),
                }
            }
            let prefix_ids: Vec<u16> = serde_json::from_value(trace["prefix"].clone())?;
            let first = prefix_ids
                .windows(4)
                .position(|ids| ids == [35, 75, 108, 75])
                .ok_or("fixture source not found")?;
            let mut session = model.new_session();
            for id in prefix_ids.iter().copied().chain([35, 75, 108]) {
                model.step(id, &mut session)?;
            }
            let carry: [i32; RELEASE_WIDTH] = session.carry[1].as_slice().try_into()?;
            let carry_pin = carry_hash(&carry);
            let mut distant = carry;
            distant[0] += 1;
            let valid = first + 3;
            let same_token_wrong = first + 1;
            let valid_pin = successor_pin(prefix, valid);
            let wrong_pin = successor_pin(prefix, same_token_wrong);
            std::fs::write(&action_path, serde_json::to_vec(&request)?)?;
            let head_path = base.join("head.uorrel01");
            for (name, cap, prototypes, claim, expected_emitted, elected, effective, feedback) in [
                (
                    "advance",
                    "6",
                    [distant, carry],
                    Some((valid, valid_pin.as_str())),
                    vec![35, 75, 108, 75, EOS],
                    "advance",
                    "advance",
                    true,
                ),
                (
                    "forged_occurrence",
                    "6",
                    [distant, carry],
                    Some((same_token_wrong, wrong_pin.as_str())),
                    vec![35, 75, 108, EOS],
                    "advance",
                    "native",
                    false,
                ),
                (
                    "forged_pin",
                    "6",
                    [distant, carry],
                    Some((valid, wrong_pin.as_str())),
                    vec![35, 75, 108, EOS],
                    "advance",
                    "native",
                    false,
                ),
                (
                    "copy_disabled",
                    "6",
                    [distant, carry],
                    None,
                    vec![35, 75, 108, EOS],
                    "advance",
                    "native",
                    false,
                ),
                (
                    "eos",
                    "6",
                    [carry, distant],
                    Some((valid, valid_pin.as_str())),
                    vec![35, 75, 108, EOS],
                    "eos",
                    "eos",
                    false,
                ),
                (
                    "tie",
                    "6",
                    [carry, carry],
                    Some((valid, valid_pin.as_str())),
                    vec![35, 75, 108, EOS],
                    "abstain",
                    "native",
                    false,
                ),
                (
                    "cap_on_successor",
                    "4",
                    [distant, carry],
                    Some((valid, valid_pin.as_str())),
                    vec![35, 75, 108, 75],
                    "advance",
                    "advance",
                    false,
                ),
                (
                    "cap_before_decision",
                    "3",
                    [distant, carry],
                    Some((valid, valid_pin.as_str())),
                    vec![35, 75, 108],
                    "",
                    "",
                    false,
                ),
            ] {
                let bytes = fixture_head(&checkpoint, prototypes);
                let head_pin = hex::encode(Sha256::digest(&bytes));
                std::fs::write(&head_path, bytes)?;
                let trace_path = base.join(format!("release-{name}.json"));
                copy_args[5] = cap.into();
                let mut args = copy_args.clone();
                args.extend([
                    "--source-action".into(),
                    action_path.clone().into_os_string(),
                    pin.clone().into(),
                    "--release-head".into(),
                    head_path.clone().into_os_string(),
                    head_pin.clone().into(),
                    "--trace".into(),
                    trace_path.clone().into_os_string(),
                ]);
                if let Some((address, address_pin)) = claim {
                    args.extend([
                        "--release-successor".into(),
                        address.to_string().into(),
                        address_pin.into(),
                    ]);
                }
                run(&args)?;
                let trial: serde_json::Value = serde_json::from_slice(&std::fs::read(trace_path)?)?;
                assert_eq!(
                    trial["source_action"]["committed_ids"],
                    json!([35, 75, 108]),
                    "{name}"
                );
                assert_eq!(trial["emitted"], json!(expected_emitted), "{name}");
                assert_eq!(trial["release_action"]["head_sha256"], head_pin, "{name}");
                assert!(trial["release_action"].get("feature_at").is_none());
                assert!(trial["release_action"].get("feature").is_none());
                let decision = &trial["release_action"]["decision"];
                if name == "cap_before_decision" {
                    assert!(decision.is_null());
                    assert_eq!(trial["stop"], "cap");
                    continue;
                }
                assert_eq!(decision["position"], prefix_ids.len() + 3, "{name}");
                assert_eq!(decision["carry_i32le_sha256"], carry_pin, "{name}");
                assert_eq!(decision["native_id"], EOS, "{name}");
                assert_eq!(decision["elected_action"], elected, "{name}");
                assert_eq!(decision["effective_action"], effective, "{name}");
                assert_eq!(decision["advance_feedback"], feedback, "{name}");
                assert_eq!(decision["authorized_source_index"], valid, "{name}");
                assert_eq!(
                    decision["claimed_source_index"],
                    json!(claim.map(|(address, _)| address)),
                    "{name}"
                );
                assert_eq!(
                    decision["source_authenticated"],
                    claim == Some((valid, valid_pin.as_str())),
                    "{name}"
                );
                assert_eq!(
                    decision["committed_id"],
                    if effective == "advance" { 75 } else { EOS },
                    "{name}"
                );
                assert_eq!(
                    decision["eos_distance"],
                    u8::from(elected == "advance"),
                    "{name}"
                );
                assert_eq!(
                    decision["advance_distance"],
                    u8::from(elected == "eos"),
                    "{name}"
                );
                assert_eq!(
                    trial["stop"],
                    if name == "cap_on_successor" {
                        "cap"
                    } else {
                        "eos"
                    },
                    "{name}"
                );
            }
            let timed_model = ButterflyV3Model::from_bytes(&timed_checkpoint)?;
            let mut state = timed_model.new_session();
            for &id in &prefix_ids {
                timed_model.step(id, &mut state)?;
            }
            let prefill: [i32; RELEASE_WIDTH] = state.carry[1].as_slice().try_into()?;
            let mut native = EOS;
            for id in [35, 75, 108] {
                native = timed_model.step(id, &mut state)?.greedy_token;
            }
            let release: [i32; RELEASE_WIDTH] = state.carry[1].as_slice().try_into()?;
            assert_ne!(prefill, release);

            let model_path = Path::new(&copy_args[2]);
            let manifest_path = Path::new(&copy_args[0]);
            std::fs::write(model_path, &timed_checkpoint)?;
            let mut timed_manifest = manifest.clone();
            timed_manifest["checkpoint_sha256"] =
                json!(hex::encode(Sha256::digest(&timed_checkpoint)));
            let timed_manifest = serde_json::to_vec(&timed_manifest)?;
            std::fs::write(manifest_path, &timed_manifest)?;
            copy_args[1] = hex::encode(Sha256::digest(&timed_manifest)).into();

            let (mut native_tail, native_stop) = decode_greedy(native, 3, |id| {
                Ok(timed_model.step(id, &mut state)?.greedy_token)
            })?;
            match native_stop {
                Stop::Eos => native_tail.push(u32::from(EOS)),
                Stop::InvalidBos => native_tail.push(u32::from(BOS)),
                Stop::Cap => {}
            }
            let native_emitted = [vec![35, 75, 108], native_tail].concat();
            let timing_trials = [
                (
                    "early",
                    "prefill",
                    6,
                    [release, prefill],
                    valid,
                    true,
                    "advance",
                ),
                ("late", "release", 6, [release, prefill], valid, true, "eos"),
                (
                    "wrong-index",
                    "prefill",
                    6,
                    [release, prefill],
                    same_token_wrong,
                    true,
                    "native",
                ),
                (
                    "tied",
                    "prefill",
                    6,
                    [prefill, prefill],
                    valid,
                    true,
                    "native",
                ),
                (
                    "refused",
                    "prefill",
                    6,
                    [release, prefill],
                    valid,
                    false,
                    "",
                ),
                ("capped", "prefill", 3, [release, prefill], valid, true, ""),
            ];
            let refusal = json!({"authority": null, "claim": null});
            for (name, time, cap, prototypes, address, authenticated_copy, effective) in
                timing_trials
            {
                let head_bytes = fixture_head(&timed_checkpoint, prototypes);
                std::fs::write(&head_path, &head_bytes)?;
                std::fs::write(
                    &action_path,
                    serde_json::to_vec(if authenticated_copy {
                        &request
                    } else {
                        &refusal
                    })?,
                )?;
                let trace_path = base.join(format!("timing-{name}.json"));
                let address_pin = successor_pin(prefix, address);
                let mut args = copy_args.clone();
                args[5] = cap.to_string().into();
                args.extend([
                    "--release-head-at".into(),
                    time.into(),
                    "--source-action".into(),
                    action_path.clone().into_os_string(),
                    pin.clone().into(),
                    "--release-head".into(),
                    head_path.clone().into_os_string(),
                    hex::encode(Sha256::digest(&head_bytes)).into(),
                    "--release-successor".into(),
                    address.to_string().into(),
                    address_pin.into(),
                    "--trace".into(),
                    trace_path.clone().into_os_string(),
                ]);
                let stop = run(&args)?;
                let trial: serde_json::Value = serde_json::from_slice(&std::fs::read(trace_path)?)?;
                let action = &trial["source_action"];
                let release_action = &trial["release_action"];
                let decision = &release_action["decision"];
                let feature = &release_action["feature"];
                assert_eq!(release_action["feature_at"], time, "{name}");
                if effective.is_empty() {
                    assert!(decision.is_null(), "{name}");
                    assert!(feature.is_null(), "{name}");
                    if cap == 3 {
                        assert_eq!(trial["emitted"], json!([35, 75, 108]));
                        assert_eq!(stop, Stop::Cap);
                    } else {
                        assert_eq!(action["state_before_sha256"], action["state_after_sha256"]);
                        assert_eq!(action["feedback_count"], 0);
                    }
                    continue;
                }
                assert_eq!(action["committed_ids"], json!([35, 75, 108]), "{name}");
                assert_eq!(action["feedback_count"], 3, "{name}");
                assert_eq!(decision["position"], prefix_ids.len() + 3, "{name}");
                assert_eq!(decision["position"], action["release_position"], "{name}");
                assert_eq!(decision["native_id"], native, "{name}");
                assert_eq!(decision["native_id"], action["native_release_id"], "{name}");
                assert_eq!(decision["authorized_source_index"], valid, "{name}");
                assert_eq!(decision["effective_action"], effective, "{name}");
                let (pos, carry) = if time == "prefill" {
                    (prefix_ids.len(), &prefill)
                } else {
                    (prefix_ids.len() + 3, &release)
                };
                assert_eq!(feature["position"], pos, "{name}");
                assert_eq!(feature["carry_i32le_sha256"], carry_hash(carry), "{name}");
                assert_eq!(
                    decision["carry_i32le_sha256"], feature["carry_i32le_sha256"],
                    "{name}"
                );
                match name {
                    "early" => {
                        assert_eq!(decision["elected_action"], "advance");
                        assert_eq!(decision["advance_distance"], 0);
                        assert_eq!(decision["source_authenticated"], true);
                        assert_eq!(decision["advance_feedback"], true);
                        assert_eq!(trial["emitted"][3], 75);
                    }
                    "late" => {
                        assert_eq!(decision["elected_action"], "eos");
                        assert_eq!(decision["eos_distance"], 0);
                        assert_eq!(trial["emitted"], json!([35, 75, 108, EOS]));
                        assert_eq!(stop, Stop::Eos);
                    }
                    "wrong-index" | "tied" => {
                        assert_eq!(decision["source_authenticated"], name == "tied");
                        assert_eq!(
                            decision["elected_action"],
                            if name == "tied" { "abstain" } else { "advance" }
                        );
                        assert_eq!(decision["advance_feedback"], false);
                        assert_eq!(trial["emitted"], json!(native_emitted));
                        assert_eq!(stop, native_stop);
                    }
                    _ => return Err("unnamed release timing scenario".into()),
                }
            }
            Ok(stop)
        };
        let result = check();
        std::fs::remove_dir_all(&base)?;
        assert_eq!(result?, Stop::Eos);
        Ok(())
    }
}
