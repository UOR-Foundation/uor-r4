mod grade;
#[cfg(feature = "physical")]
mod physical;

use serde::{de::DeserializeOwned, Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File, OpenOptions},
    io::{BufWriter, Write},
    path::{Path, PathBuf},
    process::Command,
};
use uor_r4_native_vector::butterfly_rotor_v4::ButterflyV4Model;
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const TAPE: &str = "04bd9afa81b3add647bfcd7d3db38ddfea4c5f5b404f74dd31aa7a1e09158072";
const ROLES: &str = "23ee79414e0b8dca87cd3c81df8e71e2d5077973908f2ee77afac4b8cfffc92c";
const CANDIDATES: &str = "12cd1bef84af672078cd530caa5f18da96f44cd6ef5c775d78109a2e6a53b103";
const TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const FROZEN: &str = "7d364328d18fe79adb4ca0644ad848116eb8156a0851d6818aa3899cf6ee8cb8";
const CANONICAL_CUBIN: &str = "1fe03bac04c8b3b07e506c4e212a6cc70534a7ec1f5f619eeabcec14fac49df5";
const ARMS: [&str; 3] = ["frozen", "true", "exchanged"];
const ROWS: usize = 178;
const CAP: usize = 32;
const VOCAB: usize = 4096;
const ORDINARY: &str = "ordinary-uor-chat";
const PHYSICAL: &str = "physical-sm89";

#[derive(Deserialize)]
struct TapePrefix {
    id: usize,
    pair: usize,
    side: String,
    prefix: Vec<u16>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Turn {
    role: String,
    content: String,
}

#[derive(Deserialize)]
struct History {
    id: usize,
    pair: usize,
    side: String,
    role_messages: Vec<Turn>,
}

#[derive(Deserialize)]
struct Candidate {
    id: usize,
    messages_sha256: String,
    prefix_ids: usize,
    prefix_u16le_sha256: String,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Prefix {
    id: usize,
    prefix: Vec<u16>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Projection {
    schema: String,
    tape_sha256: String,
    roles_sha256: String,
    candidates_sha256: String,
    tokenizer_sha256: String,
    rows: Vec<Prefix>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Release {
    schema: String,
    projection_sha256: String,
    chat_sha256: String,
    physical_sha256: String,
    cubin_sha256: String,
    gpu_uuid: String,
    checkpoints: BTreeMap<String, String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Stop {
    Eos,
    Cap,
    InvalidBos,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Boundary {
    tokens_seen: usize,
    carry_i32le_sha256: String,
    shift_hist_i32le_sha256: String,
}

#[derive(PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Output {
    id: usize,
    prefix_u16le_sha256: String,
    emitted: Vec<u16>,
    stop: Stop,
    state_boundaries: Vec<Boundary>,
    response_bytes: Vec<u8>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Captures {
    schema: String,
    release_sha256: String,
    checkpoint_sha256: String,
    projection_sha256: String,
    backend: String,
    backend_sha256: String,
    rows: Vec<Output>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ChatTrace {
    prefix: Vec<u16>,
    prefix_u16le_sha256: String,
    emitted: Vec<u16>,
    stop: Stop,
    max_tokens: usize,
    vocab_size: usize,
    bos_id: u16,
    eos_id: u16,
    checkpoint_sha256: String,
    manifest_sha256: String,
    tokenizer_sha256: String,
    state_boundaries: Vec<Boundary>,
}

fn require(condition: bool, error: &str) -> Result<()> {
    if !condition {
        return Err(error.into());
    }
    Ok(())
}

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn digest_words<const N: usize>(words: impl IntoIterator<Item = [u8; N]>) -> String {
    let mut hasher = Sha256::new();
    for word in words {
        hasher.update(word);
    }
    format!("{:x}", hasher.finalize())
}

fn prefix_hash(prefix: &[u16]) -> String {
    digest_words(prefix.iter().map(|id| id.to_le_bytes()))
}

fn pinned(path: &str, expected: &str) -> Result<Vec<u8>> {
    let bytes = fs::read(path)?;
    require(digest(&bytes) == expected, "file digest mismatch")?;
    Ok(bytes)
}

fn rows<T: DeserializeOwned>(path: &str, sha: &str) -> Result<Vec<T>> {
    let bytes = pinned(path, sha)?;
    let rows: Vec<_> = std::str::from_utf8(&bytes)?
        .lines()
        .map(serde_json::from_str)
        .collect::<std::result::Result<_, _>>()?;
    require(rows.len() == ROWS, "wrong input row count")?;
    Ok(rows)
}

fn valid_sha(sha: &str) -> bool {
    sha.len() == 64
        && sha
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn tokenizer(path: &str) -> Result<ByteBpeTokenizer> {
    let result = ByteBpeTokenizer::from_tokenizer_json_bytes(&pinned(path, TOKENIZER)?)
        .ok_or("invalid tokenizer")?;
    let protocol = DialogueProtocol::literal_roles_v2(&result)?;
    require(
        result.vocab_size() == VOCAB && (protocol.bos_id, protocol.eos_id) == (0, 1),
        "unexpected token or vocabulary identity",
    )?;
    Ok(result)
}

fn model(path: &str, sha: &str) -> Result<ButterflyV4Model> {
    let bytes = pinned(path, sha)?;
    let model = ButterflyV4Model::from_bytes(&bytes)?;
    require(
        (model.cfg.dim, model.cfg.layers, model.cfg.vocab) == (512, 10, VOCAB),
        "wrong V4 model shape",
    )?;
    Ok(model)
}

fn release(path: &str, sha: &str) -> Result<Release> {
    let release: Release = serde_json::from_slice(&pinned(path, sha)?)?;
    require(
        release.schema == "uor-r4.4390-eval-release/1"
            && release.checkpoints.len() == ARMS.len()
            && ARMS.iter().all(|arm| {
                release
                    .checkpoints
                    .get(*arm)
                    .is_some_and(|sha| valid_sha(sha))
            })
            && release.checkpoints["frozen"] == FROZEN
            && release.cubin_sha256 == CANONICAL_CUBIN
            && valid_sha(&release.projection_sha256)
            && valid_sha(&release.chat_sha256)
            && valid_sha(&release.physical_sha256)
            && release.gpu_uuid.starts_with("GPU-"),
        "invalid 4390 evaluation release",
    )?;
    Ok(release)
}

fn valid_prefix(prefix: &[u16]) -> bool {
    prefix.len() > 1
        && prefix.len() <= 4096 - CAP - 1
        && prefix[0] == 0
        && prefix[1..]
            .iter()
            .all(|&id| id > 0 && usize::from(id) < VOCAB)
}

fn projection(path: &str, pin: &str) -> Result<Projection> {
    let projection: Projection = serde_json::from_slice(&pinned(path, pin)?)?;
    require(
        projection.schema == "uor-r4.4390-paired-prefixes/1"
            && projection.tape_sha256 == TAPE
            && projection.roles_sha256 == ROLES
            && projection.candidates_sha256 == CANDIDATES
            && projection.tokenizer_sha256 == TOKENIZER
            && projection.rows.iter().map(|row| row.id).eq(1..=ROWS)
            && projection.rows.iter().all(|row| valid_prefix(&row.prefix)),
        "unexpected causal projection provenance",
    )?;
    Ok(projection)
}

fn create(path: &Path) -> Result<BufWriter<File>> {
    Ok(BufWriter::new(
        OpenOptions::new().write(true).create_new(true).open(path)?,
    ))
}

fn write_json(path: &Path, value: &impl Serialize) -> Result<()> {
    let mut out = create(path)?;
    serde_json::to_writer(&mut out, value)?;
    out.write_all(b"\n")?;
    out.flush()?;
    Ok(())
}

fn project(
    tokenizer_path: &str,
    tape_path: &str,
    roles_path: &str,
    candidate_path: &str,
    out: &str,
) -> Result<()> {
    let tokenizer = tokenizer(tokenizer_path)?;
    let protocol = DialogueProtocol::literal_roles_v2(&tokenizer)?;
    let encoder = protocol.bind(&tokenizer)?;
    let tape: Vec<TapePrefix> = rows(tape_path, TAPE)?;
    let histories: Vec<History> = rows(roles_path, ROLES)?;
    let candidates: Vec<Candidate> = rows(candidate_path, CANDIDATES)?;
    let mut pairs: BTreeMap<usize, Vec<&History>> = BTreeMap::new();
    let mut projected = Vec::with_capacity(ROWS);
    for (offset, ((row, history), candidate)) in
        tape.into_iter().zip(&histories).zip(candidates).enumerate()
    {
        require(
            row.id == offset + 1
                && history.id == row.id
                && candidate.id == row.id
                && history.pair == row.pair
                && history.side == row.side
                && matches!(row.side.as_str(), "A" | "B")
                && valid_prefix(&row.prefix)
                && candidate.prefix_ids == row.prefix.len()
                && candidate.prefix_u16le_sha256 == prefix_hash(&row.prefix),
            "original row or prefix ledger mismatch",
        )?;
        let turns = &history.role_messages;
        require(
            turns.len() >= 5
                && turns.len() % 2 == 1
                && turns
                    .iter()
                    .enumerate()
                    .all(|(i, turn)| turn.role == if i % 2 == 0 { "user" } else { "assistant" })
                && turns.iter().all(|turn| !turn.content.trim().is_empty())
                && digest(&serde_json::to_vec(turns)?) == candidate.messages_sha256,
            "wrong original role history",
        )?;
        let messages: Vec<_> = turns
            .iter()
            .map(|turn| Message {
                role: &turn.role,
                content: &turn.content,
            })
            .collect();
        let encoded = encoder.encode_assistant_prefix(&messages);
        require(
            encoded.emitted_turns == turns.len()
                && encoded.special_token_occurrences == 0
                && encoded
                    .tokens
                    .into_iter()
                    .eq(row.prefix.iter().copied().map(u32::from)),
            "literal role re-encoding differs from original prefix",
        )?;
        pairs.entry(row.pair).or_default().push(history);
        projected.push(Prefix {
            id: row.id,
            prefix: row.prefix,
        });
    }
    require(
        pairs.len() == ROWS / 2
            && pairs.values().all(|group| {
                group.len() == 2
                    && group[0].side != group[1].side
                    && group[0].role_messages.last().map(|turn| &turn.content)
                        == group[1].role_messages.last().map(|turn| &turn.content)
            }),
        "improper authentic pair membership",
    )?;
    let dir = Path::new(out);
    fs::create_dir(dir)?;
    for history in histories {
        write_json(
            &dir.join(format!("{}.messages.json", history.id)),
            &history.role_messages,
        )?;
    }
    write_json(
        &dir.join("projection.json"),
        &Projection {
            schema: "uor-r4.4390-paired-prefixes/1".into(),
            tape_sha256: TAPE.into(),
            roles_sha256: ROLES.into(),
            candidates_sha256: CANDIDATES.into(),
            tokenizer_sha256: TOKENIZER.into(),
            rows: projected,
        },
    )
}

fn capture(
    release_path: &str,
    release_sha: &str,
    chat: &str,
    arm: &str,
    checkpoint: &str,
    tokenizer_path: &str,
    roles_path: &str,
    projected: &str,
    output: &str,
) -> Result<()> {
    let release = release(release_path, release_sha)?;
    let checkpoint_sha = release
        .checkpoints
        .get(arm)
        .ok_or("unknown checkpoint arm")?;
    let projection = projection(
        &Path::new(projected)
            .join("projection.json")
            .display()
            .to_string(),
        &release.projection_sha256,
    )?;
    let tokenizer = tokenizer(tokenizer_path)?;
    let histories: Vec<History> = rows(roles_path, ROLES)?;
    pinned(chat, &release.chat_sha256)?;
    model(checkpoint, checkpoint_sha)?;
    let dir = Path::new(output);
    fs::create_dir(dir)?;
    let manifest = dir.join("manifest.json");
    write_json(
        &manifest,
        &serde_json::json!({
            "schema": "uor-r4.butterfly-v4-chat/1", "checkpoint_sha256": checkpoint_sha,
            "tokenizer_sha256": TOKENIZER, "dialogue_protocol": 2, "vocab_size": VOCAB, "bos_id": 0, "eos_id": 1,
        }),
    )?;
    let manifest_sha = digest(&fs::read(&manifest)?);
    let mut captures = Vec::with_capacity(ROWS);
    for (row, history) in projection.rows.iter().zip(histories) {
        let roles = Path::new(projected).join(format!("{}.messages.json", row.id));
        let expected = [serde_json::to_vec(&history.role_messages)?, b"\n".to_vec()].concat();
        require(
            history.id == row.id && fs::read(&roles)? == expected,
            "ordinary messages changed after projection",
        )?;
        let trace_path = dir.join(format!("{}.trace.json", row.id));
        let result = Command::new(chat)
            .arg("--butterfly-v4")
            .arg(&manifest)
            .arg(&manifest_sha)
            .arg(checkpoint)
            .arg(tokenizer_path)
            .arg(roles)
            .arg(CAP.to_string())
            .arg("--trace")
            .arg(&trace_path)
            .output()?;
        require(result.status.success(), "ordinary client failed")?;
        let trace: ChatTrace = serde_json::from_slice(&fs::read(&trace_path)?)?;
        require(
            trace.prefix == row.prefix
                && trace.prefix_u16le_sha256 == prefix_hash(&row.prefix)
                && trace.checkpoint_sha256 == *checkpoint_sha
                && trace.manifest_sha256 == manifest_sha
                && trace.tokenizer_sha256 == TOKENIZER
                && trace.max_tokens == CAP
                && (trace.bos_id, trace.eos_id, trace.vocab_size) == (0, 1, VOCAB),
            "ordinary client trace does not bind to canonical inputs",
        )?;
        let stop_text = match trace.stop {
            Stop::Eos => b"stop=eos\n".as_slice(),
            Stop::Cap => b"stop=cap\n",
            Stop::InvalidBos => b"stop=invalid_bos\n",
        };
        require(
            result.stderr == stop_text,
            "ordinary client stop message mismatch",
        )?;
        let output = Output {
            id: row.id,
            prefix_u16le_sha256: trace.prefix_u16le_sha256,
            emitted: trace.emitted,
            stop: trace.stop,
            state_boundaries: trace.state_boundaries,
            response_bytes: result.stdout,
        };
        validate_output(row, &output, &tokenizer)?;
        captures.push(output);
    }
    write_capture(
        &dir.join("capture.json"),
        release_sha,
        checkpoint_sha,
        &release.projection_sha256,
        (ORDINARY, &release.chat_sha256),
        captures,
    )
}

fn content_ids(emitted: &[u16], stop: Stop) -> &[u16] {
    match stop {
        Stop::Eos | Stop::InvalidBos => &emitted[..emitted.len() - 1],
        Stop::Cap => emitted,
    }
}

fn validate_output(row: &Prefix, output: &Output, tokenizer: &ByteBpeTokenizer) -> Result<()> {
    require(
        output.id == row.id
            && output.prefix_u16le_sha256 == prefix_hash(&row.prefix)
            && !output.emitted.is_empty()
            && output.emitted.len() <= CAP
            && match output.stop {
                Stop::Eos => output.emitted.last() == Some(&1),
                Stop::Cap => output.emitted.len() == CAP,
                Stop::InvalidBos => false,
            },
        "invalid actual output or BOS termination",
    )?;
    let content = content_ids(&output.emitted, output.stop);
    require(
        content
            .iter()
            .all(|&token| token > 1 && usize::from(token) < VOCAB)
            && output.state_boundaries.len() == content.len() + 1
            && output
                .state_boundaries
                .iter()
                .enumerate()
                .all(|(i, boundary)| {
                    boundary.tokens_seen == row.prefix.len() + i
                        && valid_sha(&boundary.carry_i32le_sha256)
                        && valid_sha(&boundary.shift_hist_i32le_sha256)
                })
            && output.response_bytes
                == tokenizer
                    .decode_bytes(&content.iter().copied().map(u32::from).collect::<Vec<_>>()),
        "invalid ordinary commit boundaries or output bytes",
    )
}

fn write_capture(
    path: &Path,
    release_sha: &str,
    checkpoint_sha: &str,
    projection_sha: &str,
    backend: (&str, &str),
    rows: Vec<Output>,
) -> Result<()> {
    write_json(
        path,
        &Captures {
            schema: "uor-r4.4390-reply-captures/1".into(),
            release_sha256: release_sha.into(),
            checkpoint_sha256: checkpoint_sha.into(),
            projection_sha256: projection_sha.into(),
            backend: backend.0.into(),
            backend_sha256: backend.1.into(),
            rows,
        },
    )
}

fn read_capture(
    path: &Path,
    release_sha: &str,
    sha: &str,
    projection: &Projection,
    projection_sha: &str,
    backend: (&str, &str),
    tokenizer: &ByteBpeTokenizer,
) -> Result<Captures> {
    let capture: Captures = serde_json::from_slice(&fs::read(path)?)?;
    require(
        capture.schema == "uor-r4.4390-reply-captures/1"
            && capture.release_sha256 == release_sha
            && capture.checkpoint_sha256 == sha
            && capture.projection_sha256 == projection_sha
            && capture.backend == backend.0
            && capture.backend_sha256 == backend.1
            && capture.rows.len() == ROWS,
        "wrong capture provenance",
    )?;
    for (row, output) in projection.rows.iter().zip(&capture.rows) {
        validate_output(row, output, tokenizer)?;
    }
    Ok(capture)
}

fn arm_file(root: &str, arm: &str, name: &str) -> PathBuf {
    Path::new(root).join(arm).join(name)
}

fn run(args: &[String]) -> Result<()> {
    match args {
        [command, tokenizer, tape, roles, candidates, output] if command == "project" => {
            project(tokenizer, tape, roles, candidates, output)
        }
        [command, go, pin, chat, arm, checkpoint, tokenizer, roles, project, output]
            if command == "capture" =>
        {
            capture(
                go, pin, chat, arm, checkpoint, tokenizer, roles, project, output,
            )
        }
        #[cfg(feature = "physical")]
        [command, go, pin, arm, checkpoint, tokenizer, projection, cubin, output]
            if command == "physical" =>
        {
            physical::replay(
                go, pin, arm, checkpoint, tokenizer, projection, cubin, output,
            )
        }
        [command, go, pin, tokenizer, tape, roles, projection, checkpoint_root, output_root, physical_root, result]
            if command == "grade" =>
        {
            grade::grade(
                go,
                pin,
                tokenizer,
                tape,
                roles,
                projection,
                checkpoint_root,
                output_root,
                physical_root,
                result,
            )
        }
        _ => Err("use project, capture, physical or grade; see eval/README.md".into()),
    }
}

fn main() -> Result<()> {
    run(&std::env::args().skip(1).collect::<Vec<_>>())
}
