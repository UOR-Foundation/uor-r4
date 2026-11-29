fn need(ok: bool, message: &str) -> Result<()> {
    if !ok {
        return Err(io::Error::new(io::ErrorKind::InvalidData, message).into());
    }
    Ok(())
}

fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn ids_sha(ids: &[u16]) -> String {
    let mut hash = Sha256::new();
    for id in ids {
        hash.update(id.to_le_bytes());
    }
    format!("{:x}", hash.finalize())
}

fn is_sha(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn pinned(path: &Path, pin: &str) -> Result<Vec<u8>> {
    let bytes = fs::read(path)?;
    need(
        sha(&bytes) == pin,
        &format!("digest mismatch for {}", path.display()),
    )?;
    Ok(bytes)
}

fn read<T: DeserializeOwned>(bytes: &[u8]) -> Result<T> {
    Ok(serde_json::from_slice(bytes)?)
}

fn lines<T: DeserializeOwned>(bytes: &[u8]) -> Result<Vec<T>> {
    Ok(std::str::from_utf8(bytes)?
        .lines()
        .map(serde_json::from_str)
        .collect::<std::result::Result<_, _>>()?)
}

fn json<T: Serialize>(value: &T) -> Result<Vec<u8>> {
    let mut bytes = serde_json::to_vec_pretty(value)?;
    bytes.push(b'\n');
    Ok(bytes)
}
fn create(path: &Path, bytes: &[u8]) -> Result<()> {
    use std::io::Write;
    fs::File::create_new(path)?.write_all(bytes)?;
    Ok(())
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Turn {
    pub role: String,
    pub content: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Prompt {
    pub id: usize,
    pub prefix: Vec<u16>,
    pub messages: [Turn; 1],
}
fn original_ids(ids: Vec<u32>) -> Result<Vec<u16>> {
    need(
        ids.iter().all(|&i| i < 4096),
        "token outside original vocabulary",
    )?;
    Ok(ids.into_iter().map(|i| i as u16).collect())
}

pub fn boundary(encoder: &DialogueEncoder<'_>, text: &str) -> Result<Vec<u16>> {
    let encoded = encoder.encode_assistant_prefix(&[Message {
        role: "user",
        content: text,
    }]);
    need(
        encoded.emitted_turns == 1
            && encoded.special_token_occurrences == 0
            && encoded.response_mask.iter().all(|&m| m == 0)
            && encoded.tokens.len() + CAP <= 2048
            && encoded.tokens.first() == Some(&0)
            && encoded.tokens[1..].iter().all(|&i| (2..4096).contains(&i)),
        "ordinary prefix has invalid BOS, role text or response mask",
    )?;
    original_ids(encoded.tokens)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Stop {
    Eos,
    InvalidBos,
    Cap,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Boundary {
    tokens_seen: usize,
    carry_i32le_sha256: String,
    shift_hist_i32le_sha256: String,
}

#[derive(Serialize, Deserialize)]
struct Capture {
    id: usize,
    prefix_u16le_sha256: String,
    response_bytes: Vec<u8>,
    emitted: Vec<u16>,
    stop: Stop,
    state_boundaries: Vec<Boundary>,
}
fn content_ids(ids: &[u16]) -> Vec<u32> {
    ids.iter()
        .take_while(|&&i| i > 1)
        .copied()
        .map(u32::from)
        .collect()
}

fn validate_capture(
    tok: &ByteBpeTokenizer,
    capture: &Capture,
    prompt: &Prompt,
    cap: usize,
) -> Result<()> {
    let ids = &capture.emitted;
    let content = content_ids(ids);
    let stop = match ids.get(content.len()) {
        None if ids.len() == cap => Some(Stop::Cap),
        Some(1) if ids.len() == content.len() + 1 => Some(Stop::Eos),
        Some(0) if ids.len() == content.len() + 1 => Some(Stop::InvalidBos),
        _ => None,
    };
    need(
        capture.id == prompt.id
            && capture.prefix_u16le_sha256 == ids_sha(&prompt.prefix)
            && (1..=cap).contains(&ids.len())
            && ids.iter().all(|&i| i < 4096)
            && stop == Some(capture.stop)
            && capture.response_bytes == tok.decode_bytes(&content)
            && capture.state_boundaries.len() == content.len() + 1
            && capture.state_boundaries.iter().enumerate().all(|(i, b)| {
                b.tokens_seen == prompt.prefix.len() + i
                    && is_sha(&b.carry_i32le_sha256)
                    && is_sha(&b.shift_hist_i32le_sha256)
            }),
        "ordinary capture ID, bytes, boundary, termination or prefix mismatch",
    )
}

fn first_wrong(observed: &[u16], expected: &[u16]) -> Option<usize> {
    let shared = observed
        .iter()
        .zip(expected)
        .take_while(|(a, b)| a == b)
        .count();
    (shared != observed.len() || shared != expected.len()).then_some(shared)
}

