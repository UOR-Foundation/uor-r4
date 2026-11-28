//! Opt-in authenticated source occurrence for the V3 diagnostic.

use super::{verify_hash, Result, BOS, EOS};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uor_r4_integer::geometric_source_emission_view::SourceEmissionCompiler;
use uor_r4_native_vector::butterfly_rotor_v3::ButterflyV3Session;
use uor_r4_tokenizer::{dialogue::DialogueProtocol, ByteBpeTokenizer};

#[derive(Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Occurrence {
    prefix_sha256: String,
    first_user_sha256: String,
    raw_bytes: [usize; 2],
}

impl Occurrence {
    fn pin_input(&self) -> String {
        format!(
            "uor-r4.v3-source-authority/1\n{}\n{}\n{}\n{}\n",
            self.prefix_sha256, self.first_user_sha256, self.raw_bytes[0], self.raw_bytes[1]
        )
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    authority: Option<Occurrence>,
    claim: Option<Occurrence>,
}

#[derive(Deserialize)]
struct Message {
    role: String,
    content: String,
}

#[derive(Serialize)]
pub(super) struct Action {
    pub route: &'static str,
    reason: Option<&'static str>,
    raw_bytes: Option<[usize; 2]>,
    source_tokens_absolute: Option<[usize; 2]>,
    source_ids: Vec<u16>,
    pub planned_emitted_ids: Vec<u16>,
    pub committed_ids: Vec<u16>,
    pub native_proposal_ids: Vec<u16>,
    pub feedback_count: usize,
    pub release_position: Option<usize>,
    pub native_release_id: Option<u16>,
    pub state_before_sha256: Option<String>,
    pub state_before_release_feedback_sha256: Option<String>,
    pub state_after_sha256: Option<String>,
    #[serde(skip)]
    authorized_successor: Option<usize>,
}

impl Action {
    fn abstain(reason: &'static str) -> Self {
        Self {
            route: "abstain",
            reason: Some(reason),
            raw_bytes: None,
            source_tokens_absolute: None,
            source_ids: Vec::new(),
            planned_emitted_ids: Vec::new(),
            committed_ids: Vec::new(),
            native_proposal_ids: Vec::new(),
            feedback_count: 0,
            release_position: None,
            native_release_id: None,
            state_before_sha256: None,
            state_before_release_feedback_sha256: None,
            state_after_sha256: None,
            authorized_successor: None,
        }
    }

    pub(super) fn authorized_successor(&self) -> Option<usize> {
        self.authorized_successor
    }
}

pub(super) fn prefix_hash(ids: &[u16]) -> String {
    let mut hash = Sha256::new();
    for id in ids {
        hash.update(id.to_le_bytes());
    }
    hex::encode(hash.finalize())
}

pub(super) fn state_hash(session: &ButterflyV3Session) -> String {
    let mut hash = Sha256::new();
    for field in [&session.carry, &session.shift_hist] {
        for word in field.iter().flatten() {
            hash.update(word.to_le_bytes());
        }
    }
    hash.update(session.tokens_seen.to_le_bytes());
    hex::encode(hash.finalize())
}

pub(super) fn plan(
    request: &[u8],
    pin: &str,
    messages: &[u8],
    prefix: &[u16],
    tokenizer: &ByteBpeTokenizer,
    tokenizer_bytes: &[u8],
) -> Result<Action> {
    let request: Request = serde_json::from_slice(request)?;
    let Some(authority) = request.authority else {
        return Ok(Action::abstain("missing_authority"));
    };
    if verify_hash(authority.pin_input().as_bytes(), pin, "source authority").is_err() {
        return Ok(Action::abstain("authority_pin_mismatch"));
    }
    if request.claim.as_ref() != Some(&authority) {
        return Ok(Action::abstain("claim_mismatch"));
    }
    if prefix_hash(prefix) != authority.prefix_sha256 {
        return Ok(Action::abstain("prefix_mismatch"));
    }
    let messages: Vec<Message> = serde_json::from_slice(messages)?;
    let first = messages
        .first()
        .filter(|message| message.role == "user")
        .ok_or("validated prompt lacks a first user")?;
    if verify_hash(
        first.content.as_bytes(),
        &authority.first_user_sha256,
        "first user",
    )
    .is_err()
    {
        return Ok(Action::abstain("first_user_mismatch"));
    }
    let [start, end] = authority.raw_bytes;
    let Some(raw) = first
        .content
        .get(start..end)
        .filter(|raw| !raw.trim().is_empty())
    else {
        return Ok(Action::abstain("invalid_source_bytes"));
    };
    let trimmed = first.content.trim();
    let leading = first.content.len() - first.content.trim_start().len();
    if start < leading || end > leading + trimmed.len() {
        return Ok(Action::abstain("source_outside_user_tokens"));
    }

    let protocol = DialogueProtocol::literal_roles_v2(tokenizer)?;
    let opening = protocol
        .bind(tokenizer)?
        .encode_single_user_opening(&first.content)
        .ok_or("validated prompt lacks an encodable first user")?;
    let user = opening.user_range();
    if !opening.tokens()[..user.end].iter().copied().eq(prefix
        .iter()
        .take(user.end)
        .copied()
        .map(u32::from))
    {
        return Err("first-user token range is inconsistent with the causal prefix".into());
    }
    let user_ids = &opening.tokens()[user.clone()];
    let rendered_user = tokenizer.decode_bytes(user_ids);
    if rendered_user != format!(" {trimmed}").as_bytes() {
        return Ok(Action::abstain("unsupported_user_rendering"));
    }
    let mut boundaries = vec![0];
    let mut previous = 0;
    for &id in user_ids {
        previous += tokenizer.decode_bytes(&[id]).len();
        boundaries.push(previous);
    }
    let aligned = |start: usize, end: usize| -> Option<[usize; 2]> {
        Some([
            boundaries.binary_search(&start).ok()? + user.start,
            boundaries.binary_search(&end).ok()? + user.start,
        ])
    };
    let raw_start = start - leading + 1;
    let raw_end = end - leading + 1;
    let canonical_start = raw_start + raw.len() - raw.trim_start().len() - 1;
    let canonical = format!(" {}", raw.trim());
    let canonical_end = canonical_start + canonical.len();
    let (route, source, emitted) = if let Some([left, right]) =
        aligned(canonical_start, canonical_end).filter(|_| {
            rendered_user.get(canonical_start..canonical_end) == Some(canonical.as_bytes())
        }) {
        ("direct", [left, right], prefix[left..right].to_vec())
    } else if let Some([left, right]) = aligned(raw_start, raw_end) {
        let original = &opening.tokens()[left..right];
        let view = SourceEmissionCompiler::new(tokenizer_bytes)?.compile(original)?;
        if view.original_bytes() != raw.as_bytes() {
            return Ok(Action::abstain("source_bytes_mismatch"));
        }
        let emitted = view
            .emitted_token_ids()
            .iter()
            .copied()
            .map(u16::try_from)
            .collect::<std::result::Result<Vec<_>, _>>()?;
        ("whole_token_emission", [left, right], emitted)
    } else {
        let mut abstention = Action::abstain("source_boundary_cut");
        abstention.raw_bytes = Some(authority.raw_bytes);
        return Ok(abstention);
    };
    if emitted.is_empty()
        || emitted
            .iter()
            .any(|&id| id == BOS || id == EOS || usize::from(id) >= tokenizer.vocab_size())
    {
        return Err("source emission contains an inadmissible token".into());
    }

    Ok(Action {
        route,
        reason: None,
        raw_bytes: Some(authority.raw_bytes),
        source_tokens_absolute: Some(source),
        source_ids: prefix[source[0]..source[1]].to_vec(),
        planned_emitted_ids: emitted,
        authorized_successor: (route == "direct"
            && raw_end == canonical_end
            && source[1] < user.end)
            .then_some(source[1]),
        ..Action::abstain("unreachable")
    })
}
