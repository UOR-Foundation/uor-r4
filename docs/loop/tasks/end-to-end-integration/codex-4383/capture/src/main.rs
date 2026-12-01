//! Label-free native state capture for the frozen original-objective V3 client.

#![cfg_attr(not(feature = "cuda"), forbid(unsafe_code))]

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::HashSet,
    error::Error,
    fs::File,
    io::{self, BufWriter, Read, Write},
    ops::Range,
    path::Path,
};
use uor_r4_integer::ordinary_p4::encode_discrete_messages;
use uor_r4_native_vector::{
    butterfly_rotor::ACT_CLAMP, butterfly_rotor_v3::ButterflyV3Model, release_action::RELEASE_WIDTH,
};
use uor_r4_tokenizer::{dialogue::DialogueProtocol, ByteBpeTokenizer};

#[cfg(feature = "cuda")]
mod cuda;

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const CHECKPOINT_SHA256: &str = "16efde01f2ba71e762d9d61da6548265a4e50638bb382b071305c76f4ad72add";
const TOKENIZER_SHA256: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const MANIFEST_SHA256: &str = "275321d073696f4714af442a00175790e10047b9273fa66e2bc674f8a584f84f";
#[cfg(feature = "cuda")]
const CUBIN_SHA256: &str = "8f5ab22af0074c38c582b17b1f92b5e5dff906b2bb366dccdadb99df7e23c713";
const CONVENTION: &str = "final_layer_post_commit_carry_q15";
const MAX_PROMPT_TOKENS: usize = 32_768;
const MAX_TAPE_BYTES: usize = 64 * 1024 * 1024;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CaseInput {
    case_id: String,
    messages: Vec<Message>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Message {
    role: String,
    content: String,
}

#[derive(Serialize)]
struct PromptMap {
    case_id: String,
    prefix: Vec<u16>,
    prefix_u16le_sha256: String,
    candidate_prefix_range: [usize; 2],
}

impl PromptMap {
    fn candidate_positions(&self) -> Range<usize> {
        self.candidate_prefix_range[0]..self.candidate_prefix_range[1]
    }

    fn query_position(&self) -> usize {
        self.prefix.len() - 1
    }
}

#[derive(Serialize)]
struct Capture<'a> {
    schema: &'static str,
    checkpoint_sha256: &'static str,
    tokenizer_sha256: &'static str,
    convention: &'static str,
    #[serde(flatten)]
    prompt: &'a PromptMap,
    query: Snapshot,
    candidates: Vec<Snapshot>,
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
enum Role {
    UserSourceContent,
    AssistantMarker,
}

#[derive(Serialize)]
struct Snapshot {
    position: usize,
    tokens_seen: u64,
    role: Role,
    token_id: u16,
    carry_q15: Vec<i32>,
    carry_i32le_sha256: String,
    state_sha256: String,
}

#[derive(Serialize)]
struct Receipt {
    schema: &'static str,
    backend: &'static str,
    input_sha256: String,
    output_sha256: String,
    tokenizer_sha256: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    checkpoint_sha256: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cuda: Option<CudaIdentity>,
    cases: usize,
    candidate_positions: usize,
    query_positions: usize,
}

#[derive(Serialize)]
struct CudaIdentity {
    cubin_sha256: &'static str,
    gpu: String,
    compute_capability: (i32, i32),
}

fn digest(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

fn read_pinned(path: &str, max_bytes: usize, expected: &str) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    File::open(Path::new(path))?
        .take(max_bytes as u64 + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() > max_bytes || digest(&bytes) != expected {
        return Err(format!("size limit or SHA-256 pin failed for {path}").into());
    }
    Ok(bytes)
}

fn map_prompt(input: CaseInput, tokenizer: &ByteBpeTokenizer) -> Result<PromptMap> {
    let [message] = input.messages.as_slice() else {
        return Err("capture requires one ordinary user turn".into());
    };
    let protocol = DialogueProtocol::literal_roles_v2(tokenizer)?;
    let encoder = protocol.bind(tokenizer)?;
    let ids = encode_discrete_messages(&serde_json::to_vec(&input.messages)?, &encoder, &protocol)?;
    let opening = encoder
        .encode_single_user_opening(&message.content)
        .ok_or("ordinary user content has no encoded occurrence range")?;
    let user = opening.user_range();
    let marker = tokenizer.encode(protocol.assistant_marker());
    if ids.len() > MAX_PROMPT_TOKENS
        || ids != opening.tokens()
        || user.is_empty()
        || marker.is_empty()
        || !ids.ends_with(&marker)
        || user.end > ids.len() - marker.len()
    {
        return Err("ordinary prefix, user content range, or assistant marker is invalid".into());
    }
    let prefix: Vec<u16> = ids
        .into_iter()
        .map(u16::try_from)
        .collect::<std::result::Result<_, _>>()?;
    if prefix
        .iter()
        .any(|&id| usize::from(id) >= tokenizer.vocab_size())
    {
        return Err("ordinary prompt contains a token outside the bound tokenizer".into());
    }
    let mut prefix_hash = Sha256::new();
    for id in &prefix {
        prefix_hash.update(id.to_le_bytes());
    }
    Ok(PromptMap {
        case_id: input.case_id,
        prefix,
        prefix_u16le_sha256: hex::encode(prefix_hash.finalize()),
        candidate_prefix_range: [user.start, user.end],
    })
}

fn load_maps(tape: &[u8], tokenizer: &ByteBpeTokenizer) -> Result<Vec<PromptMap>> {
    let mut seen = HashSet::new();
    let mut maps = Vec::new();
    for (line_no, line) in std::str::from_utf8(tape)?.lines().enumerate() {
        let result = (|| {
            let input: CaseInput = serde_json::from_str(line)?;
            if input.case_id.is_empty() || !seen.insert(input.case_id.clone()) {
                return Err("empty or duplicate case_id".into());
            }
            map_prompt(input, tokenizer)
        })();
        maps.push(result.map_err(|e| format!("case tape line {}: {e}", line_no + 1))?);
    }
    if maps.is_empty() {
        return Err("empty case tape".into());
    }
    Ok(maps)
}

struct CommittedState {
    carry_q15: Vec<i32>,
    tokens_seen: u64,
    state_sha256: String,
}

impl CommittedState {
    fn project(carry: &[Vec<i32>], shift_hist: &[Vec<i32>], tokens_seen: u64) -> Result<Self> {
        if carry.len() != shift_hist.len()
            || carry.iter().any(|layer| layer.len() != RELEASE_WIDTH)
            || shift_hist
                .iter()
                .any(|layer| layer.len() != 3 * RELEASE_WIDTH)
        {
            return Err("unexpected V3 persisted state layout".into());
        }
        let final_layer = carry.last().ok_or("missing V3 final recurrent layer")?;
        if final_layer
            .iter()
            .any(|&word| !(-ACT_CLAMP..=ACT_CLAMP).contains(&word))
        {
            return Err("V3 final-layer carry exceeds its signed Q15 bound".into());
        }
        let mut state_hash = Sha256::new();
        for field in [carry, shift_hist] {
            for word in field.iter().flatten() {
                state_hash.update(word.to_le_bytes());
            }
        }
        state_hash.update(tokens_seen.to_le_bytes());
        Ok(Self {
            carry_q15: final_layer.clone(),
            tokens_seen,
            state_sha256: hex::encode(state_hash.finalize()),
        })
    }

    fn at(self, prompt: &PromptMap, position: usize, role: Role) -> Result<Snapshot> {
        if self.tokens_seen != u64::try_from(position + 1)? {
            return Err(format!(
                "V3 state was captured at the wrong commit for {}:{position}",
                prompt.case_id
            )
            .into());
        }
        let mut carry_hash = Sha256::new();
        for word in &self.carry_q15 {
            carry_hash.update(word.to_le_bytes());
        }
        Ok(Snapshot {
            position,
            role,
            token_id: prompt.prefix[position],
            tokens_seen: self.tokens_seen,
            carry_q15: self.carry_q15,
            carry_i32le_sha256: hex::encode(carry_hash.finalize()),
            state_sha256: self.state_sha256,
        })
    }
}

fn capture(
    prompt: &PromptMap,
    mut commit: impl FnMut(&[u16]) -> Result<CommittedState>,
) -> Result<Capture<'_>> {
    let mut start = 0;
    let mut candidates = Vec::with_capacity(prompt.candidate_positions().len());
    for position in prompt.candidate_positions() {
        let state = commit(&prompt.prefix[start..=position])?;
        candidates.push(state.at(prompt, position, Role::UserSourceContent)?);
        start = position + 1;
    }
    let end = prompt.query_position();
    let query = commit(&prompt.prefix[start..=end])?.at(prompt, end, Role::AssistantMarker)?;
    Ok(Capture {
        schema: "uor-r4.v3-occurrence-state/1",
        checkpoint_sha256: CHECKPOINT_SHA256,
        tokenizer_sha256: TOKENIZER_SHA256,
        convention: CONVENTION,
        prompt,
        query,
        candidates,
    })
}

fn capture_portable<'a>(prompt: &'a PromptMap, model: &ButterflyV3Model) -> Result<Capture<'a>> {
    let mut session = model.new_session();
    capture(prompt, |segment| {
        for &id in segment {
            model.step(id, &mut session)?;
        }
        CommittedState::project(&session.carry, &session.shift_hist, session.tokens_seen)
    })
}

fn write_row(out: &mut impl Write, hash: &mut Sha256, record: &impl Serialize) -> Result<()> {
    let mut row = serde_json::to_vec(record)?;
    row.push(b'\n');
    out.write_all(&row)?;
    hash.update(row);
    Ok(())
}

fn run(args: &[String]) -> Result<()> {
    let [mode, tokenizer, input, input_sha, options @ ..] = args else {
        return Err(USAGE.into());
    };
    match (mode.as_str(), options) {
        ("map", []) | ("portable", [_, _]) => {}
        #[cfg(feature = "cuda")]
        ("cuda", [_, _, _]) => {}
        _ => return Err(USAGE.into()),
    }
    let tokenizer_bytes = read_pinned(tokenizer, 16 * 1024 * 1024, TOKENIZER_SHA256)?;
    let tokenizer = ByteBpeTokenizer::from_tokenizer_json_bytes(&tokenizer_bytes)
        .ok_or("invalid pinned tokenizer")?;
    if tokenizer.token_id("<|bos|>") != Some(0) || tokenizer.token_id("<|eos|>") != Some(1) {
        return Err("pinned tokenizer lacks ordinary BOS and EOS".into());
    }
    let tape = read_pinned(input, MAX_TAPE_BYTES, input_sha)?;
    let prompts = load_maps(&tape, &tokenizer)?;
    let mut out = BufWriter::new(io::stdout().lock());
    let mut hash = Sha256::new();
    let mut receipt = Receipt {
        schema: "uor-r4.v3-occurrence-capture-receipt/1",
        backend: "ordinary_map",
        input_sha256: input_sha.clone(),
        output_sha256: String::new(),
        tokenizer_sha256: TOKENIZER_SHA256,
        checkpoint_sha256: None,
        cuda: None,
        cases: prompts.len(),
        candidate_positions: prompts.iter().map(|p| p.candidate_positions().len()).sum(),
        query_positions: prompts.len(),
    };
    if let [manifest, checkpoint, extra @ ..] = options {
        read_pinned(manifest, 4096, MANIFEST_SHA256)?;
        let bytes = read_pinned(checkpoint, 128 * 1024 * 1024, CHECKPOINT_SHA256)?;
        let model = ButterflyV3Model::from_bytes(&bytes)?;
        if model.cfg.dim != RELEASE_WIDTH || model.cfg.vocab != tokenizer.vocab_size() {
            return Err("V3 state width or vocabulary mismatches its bound tokenizer".into());
        }
        receipt.checkpoint_sha256 = Some(CHECKPOINT_SHA256);
        match extra {
            [] => {
                receipt.backend = "portable";
                for prompt in &prompts {
                    write_row(&mut out, &mut hash, &capture_portable(prompt, &model)?)?;
                }
            }
            #[cfg(feature = "cuda")]
            [cubin] => {
                let cubin = read_pinned(cubin, 16 * 1024 * 1024, CUBIN_SHA256)?;
                let engine = cuda::CaptureEngine::new(&model, &bytes, cubin)?;
                receipt.backend = "cuda_sm89";
                receipt.cuda = Some(engine.identity());
                for prompt in &prompts {
                    write_row(&mut out, &mut hash, &engine.capture(prompt, &model)?)?;
                }
            }
            _ => return Err(USAGE.into()),
        }
    } else {
        for prompt in &prompts {
            write_row(
                &mut out,
                &mut hash,
                &serde_json::json!({
                    "schema": "uor-r4.v3-occurrence-prompt-map/1",
                    "tokenizer_sha256": TOKENIZER_SHA256,
                    "case_id": prompt.case_id,
                    "prefix": prompt.prefix,
                    "prefix_u16le_sha256": prompt.prefix_u16le_sha256,
                    "candidate_prefix_range": prompt.candidate_prefix_range,
                    "query_position": prompt.query_position(),
                }),
            )?;
        }
    }
    out.flush()?;
    receipt.output_sha256 = hex::encode(hash.finalize());
    eprintln!("{}", serde_json::to_string(&receipt)?);
    Ok(())
}

const USAGE: &str = "usage: v3-occurrence-state-capture map TOKENIZER INPUT_JSONL INPUT_SHA256\n\
    v3-occurrence-state-capture portable TOKENIZER INPUT_JSONL INPUT_SHA256 MANIFEST CHECKPOINT\n\
    v3-occurrence-state-capture cuda TOKENIZER INPUT_JSONL INPUT_SHA256 MANIFEST CHECKPOINT CUBIN";

fn main() -> Result<()> {
    run(&std::env::args().skip(1).collect::<Vec<_>>())
}

#[cfg(test)]
mod tests;
