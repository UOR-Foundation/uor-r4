use super::*;

#[cfg(feature = "physical")]
#[path = "physical_replay.rs"]
mod physical_replay;

const CASES: usize = 64;
const CAP: usize = 8;
const CHAT: &str = "67b0d5b04f3e789f30eb9fb6313a23f0631733d7f0c5d3c170d569d66f418005";
const TRUE: &str = "8c3b7f8fd6488b79e96c3076b1b71d5a9c31f2c463e6e4cd2703127558be414f";
const EXCHANGED: &str = "e1d55b0f9c559d40f5242023a14ada3aff05fda7ad31cadc2d60c1f65735e8a6";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    id: usize,
    prefix: Vec<u16>,
    messages: String,
    messages_sha256: String,
}

#[derive(Deserialize)]
struct Release {
    schema: String,
    projection_sha256: String,
    chat_sha256: String,
    client_sha256: String,
    cubin_sha256: String,
    gpu_uuid: String,
    checkpoints: BTreeMap<String, String>,
}

struct Inputs {
    release: Release,
    cases: Vec<Case>,
    tokenizer: ByteBpeTokenizer,
}

impl Inputs {
    fn open(go: &str, pin: &str, projection: &str, tokenizer_path: &str) -> Result<Self> {
        let release: Release = serde_json::from_slice(&pinned(go, pin)?)?;
        require(
            release.schema == "uor-r4.4396-eval/1"
                && release.chat_sha256 == CHAT
                && release.checkpoints.len() == ARMS.len()
                && release.checkpoints.get("frozen").map(String::as_str) == Some(FROZEN)
                && release.checkpoints.get("true").map(String::as_str) == Some(TRUE)
                && release.checkpoints.get("exchanged").map(String::as_str) == Some(EXCHANGED)
                && release.cubin_sha256 == CANONICAL_CUBIN
                && valid_sha(&release.projection_sha256)
                && valid_sha(&release.client_sha256)
                && release.gpu_uuid.starts_with("GPU-"),
            "wrong 4395 client or fitted checkpoints",
        )?;
        let projection = pinned(projection, &release.projection_sha256)?;
        let cases: Vec<Case> = std::str::from_utf8(&projection)?
            .lines()
            .map(serde_json::from_str)
            .collect::<std::result::Result<_, _>>()?;
        let ids: BTreeSet<_> = cases.iter().map(|case| case.id).collect();
        let files: BTreeSet<_> = cases.iter().map(|case| &case.messages).collect();
        require(
            cases.len() == CASES
                && ids.iter().copied().eq(0..CASES)
                && files.len() == CASES
                && cases.iter().all(|case| {
                    case.prefix.len() > 1
                        && case.prefix.len() <= 4096 - CAP - 1
                        && case.prefix[0] == 0
                        && case.prefix[1..]
                            .iter()
                            .all(|&id| id > 0 && usize::from(id) < VOCAB)
                        && valid_sha(&case.messages_sha256)
                        && Path::new(&case.messages)
                            .file_name()
                            .and_then(|name| name.to_str())
                            == Some(&case.messages)
                }),
            "invalid label-free projection",
        )?;
        Ok(Self {
            cases,
            release,
            tokenizer: tokenizer(tokenizer_path)?,
        })
    }

    fn messages(&self, projection: &str) -> Result<Vec<Vec<u8>>> {
        let root = Path::new(projection)
            .parent()
            .ok_or("projection has no parent")?;
        let protocol = DialogueProtocol::literal_roles_v2(&self.tokenizer)?;
        let encoder = protocol.bind(&self.tokenizer)?;
        self.cases
            .iter()
            .map(|case| {
                let path = root.join(&case.messages);
                let bytes = pinned(
                    path.to_str().ok_or("non-UTF8 message path")?,
                    &case.messages_sha256,
                )?;
                let turns: Vec<Turn> = serde_json::from_slice(&bytes)?;
                require(
                    turns.len() >= 3
                        && turns.len() % 2 == 1
                        && turns.iter().enumerate().all(|(i, turn)| {
                            turn.role == if i % 2 == 0 { "user" } else { "assistant" }
                        }),
                    "invalid ordinary role sequence",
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
                        && encoded.tokens.into_iter().eq(case
                            .prefix
                            .iter()
                            .copied()
                            .map(u32::from)),
                    "role history does not encode to the bound prefix",
                )?;
                Ok(bytes)
            })
            .collect()
    }

    fn checkpoint(&self, arm: &str) -> Result<&str> {
        self.release
            .checkpoints
            .get(arm)
            .map(String::as_str)
            .ok_or_else(|| "unknown arm".into())
    }

    fn validate(&self, case: &Case, output: &Output) -> Result<()> {
        require(
            output.id == case.id
                && output.prefix_u16le_sha256 == prefix_hash(&case.prefix)
                && !output.emitted.is_empty()
                && output.emitted.len() <= CAP
                && match output.stop {
                    Stop::Eos => output.emitted.last() == Some(&1),
                    Stop::Cap => output.emitted.len() == CAP,
                    Stop::InvalidBos => output.emitted.last() == Some(&0),
                },
            "invalid free-generation stop, ID count or prefix identity",
        )?;
        let content = content_ids(&output.emitted, output.stop);
        require(
            content.iter().all(|&id| id > 1 && usize::from(id) < VOCAB)
                && output.state_boundaries.len() == content.len() + 1
                && output
                    .state_boundaries
                    .iter()
                    .enumerate()
                    .all(|(i, boundary)| {
                        boundary.tokens_seen == case.prefix.len() + i
                            && valid_sha(&boundary.carry_i32le_sha256)
                            && valid_sha(&boundary.shift_hist_i32le_sha256)
                    })
                && output.response_bytes == self.decode(content),
            "invalid committed state boundaries or response bytes",
        )
    }

    fn decode(&self, content: &[u16]) -> Vec<u8> {
        self.tokenizer
            .decode_bytes(&content.iter().copied().map(u32::from).collect::<Vec<_>>())
    }
}

const MANIFEST_SHA: &str = "6318212581f3fe18f187662088454b75d7b366f4fb43685b893a24408640baaa";

fn manifest(template: &str, checkpoint: &str, sha: &str, tokenizer: &str) -> Result<Vec<u8>> {
    let template = pinned(template, MANIFEST_SHA)?;
    let manifest = std::str::from_utf8(&template)?
        .replace(FROZEN, sha)
        .into_bytes();
    let checkpoint_bytes = pinned(checkpoint, sha)?.len();
    let tokenizer_bytes = pinned(tokenizer, TOKENIZER)?.len();
    require(
        (checkpoint_bytes, tokenizer_bytes, manifest.len()) == (20_395_588, 265_393, 304)
            && checkpoint_bytes + tokenizer_bytes + manifest.len() == 20_661_285,
        "native deployment byte budget does not match the count package",
    )?;
    Ok(manifest)
}

#[allow(clippy::too_many_arguments)]
fn ordinary(
    inputs: Inputs,
    pin: &str,
    projection: &str,
    tokenizer: &str,
    chat: &str,
    arm: &str,
    checkpoint: &str,
    template: &str,
    output: &str,
) -> Result<()> {
    let checkpoint_sha = inputs.checkpoint(arm)?;
    let messages = inputs.messages(projection)?;
    pinned(chat, &inputs.release.chat_sha256)?;
    let manifest_bytes = manifest(template, checkpoint, checkpoint_sha, tokenizer)?;
    let manifest_sha = digest(&manifest_bytes);
    let dir = Path::new(output);
    fs::create_dir(dir)?;
    let manifest_path = dir.join("manifest.json");
    create(&manifest_path)?.write_all(&manifest_bytes)?;
    let mut outputs = Vec::with_capacity(CASES);
    for (case, roles) in inputs.cases.iter().zip(messages) {
        let message_path = dir.join(format!("{}.messages.json", case.id));
        create(&message_path)?.write_all(&roles)?;
        let trace_path = dir.join(format!("{}.trace.json", case.id));
        let result = Command::new(chat)
            .arg("--butterfly-v4")
            .arg(&manifest_path)
            .arg(&manifest_sha)
            .arg(checkpoint)
            .arg(tokenizer)
            .arg(message_path)
            .arg(CAP.to_string())
            .arg("--trace")
            .arg(&trace_path)
            .output()?;
        let trace: ChatTrace = serde_json::from_slice(&fs::read(&trace_path)?)?;
        require(
            trace.prefix == case.prefix
                && trace.checkpoint_sha256 == checkpoint_sha
                && trace.manifest_sha256 == manifest_sha
                && trace.tokenizer_sha256 == TOKENIZER
                && trace.max_tokens == CAP
                && (trace.bos_id, trace.eos_id, trace.vocab_size) == (0, 1, VOCAB),
            "ordinary client trace has wrong provenance",
        )?;
        let (exit, stderr) = match trace.stop {
            Stop::Eos => (0, b"stop=eos\n".as_slice()),
            Stop::Cap => (0, b"stop=cap\n".as_slice()),
            Stop::InvalidBos => (1, b"stop=invalid_bos\n".as_slice()),
        };
        require(
            result.status.code() == Some(exit) && result.stderr == stderr,
            "ordinary client stop disagrees with process status",
        )?;
        let output = Output {
            id: case.id,
            prefix_u16le_sha256: trace.prefix_u16le_sha256,
            emitted: trace.emitted,
            stop: trace.stop,
            state_boundaries: trace.state_boundaries,
            response_bytes: result.stdout,
        };
        inputs.validate(case, &output)?;
        outputs.push(output);
    }
    write_capture(
        &dir.join("capture.json"),
        pin,
        checkpoint_sha,
        &inputs.release.projection_sha256,
        (ORDINARY, &inputs.release.chat_sha256),
        outputs,
    )
}

#[cfg(feature = "physical")]
fn physical(
    inputs: Inputs,
    pin: &str,
    arm: &str,
    checkpoint: &str,
    cubin: &str,
    output: &str,
) -> Result<()> {
    require(
        std::env::var("CUDA_VISIBLE_DEVICES").as_deref() == Ok(&inputs.release.gpu_uuid),
        "physical replay GPU does not match release",
    )?;
    let binary = std::env::current_exe()?;
    pinned(
        binary.to_str().ok_or("non-UTF8 replay path")?,
        &inputs.release.client_sha256,
    )?;
    let checkpoint_sha = inputs.checkpoint(arm)?;
    let checkpoint = pinned(checkpoint, checkpoint_sha)?;
    let cubin = pinned(cubin, &inputs.release.cubin_sha256)?;
    require(
        !Path::new(output).exists(),
        "physical output already exists",
    )?;
    let records: Vec<_> = inputs
        .cases
        .iter()
        .map(|case| (case.prefix.as_slice(), CAP))
        .collect();
    let raw = physical_replay::replay(
        &checkpoint,
        &cubin,
        &records,
        &inputs.cases,
        &inputs.tokenizer,
    )?;
    require(raw.len() == CASES, "unexpected physical row count")?;
    let outputs = inputs
        .cases
        .iter()
        .zip(raw)
        .map(|(case, output)| {
            inputs.validate(case, &output)?;
            Ok(output)
        })
        .collect::<Result<Vec<_>>>()?;
    let dir = Path::new(output);
    fs::create_dir(dir)?;
    write_capture(
        &dir.join("capture.json"),
        pin,
        checkpoint_sha,
        &inputs.release.projection_sha256,
        (PHYSICAL, &inputs.release.client_sha256),
        outputs,
    )
}

fn parity(
    inputs: Inputs,
    pin: &str,
    ordinary_root: &str,
    physical_root: &str,
    output: &str,
) -> Result<()> {
    let mut summary = BTreeMap::new();
    for arm in ARMS {
        let read = |root, backend, backend_sha: &str| -> Result<Captures> {
            let capture: Captures =
                serde_json::from_slice(&fs::read(arm_file(root, arm, "capture.json"))?)?;
            require(
                capture.schema == "uor-r4.4390-reply-captures/1"
                    && capture.release_sha256 == pin
                    && capture.checkpoint_sha256 == inputs.checkpoint(arm)?
                    && capture.projection_sha256 == inputs.release.projection_sha256
                    && capture.backend == backend
                    && capture.backend_sha256 == backend_sha
                    && capture.rows.len() == CASES,
                "capture provenance mismatch",
            )?;
            for (case, result) in inputs.cases.iter().zip(&capture.rows) {
                inputs.validate(case, result)?;
            }
            Ok(capture)
        };
        let ordinary = read(ordinary_root, ORDINARY, &inputs.release.chat_sha256)?;
        let physical = read(physical_root, PHYSICAL, &inputs.release.client_sha256)?;
        for (left, right) in ordinary.rows.iter().zip(&physical.rows) {
            require(
                left == right,
                &format!("{arm} case {} ordinary/physical mismatch", left.id),
            )?;
        }
        summary.insert(arm, serde_json::json!({
            "rows": CASES,
            "proposals": ordinary.rows.iter().map(|row| row.emitted.len()).sum::<usize>(),
            "boundaries": ordinary.rows.iter().map(|row| row.state_boundaries.len()).sum::<usize>(),
            "invalid_bos": ordinary.rows.iter().filter(|row| row.stop == Stop::InvalidBos).count(),
        }));
    }
    write_json(
        Path::new(output),
        &serde_json::json!({
            "schema": "uor-r4.4396-free-parity/1",
            "release_sha256": pin,
            "projection_sha256": inputs.release.projection_sha256,
            "cap": CAP,
            "arms": summary,
        }),
    )
}

pub(super) fn dispatch(args: &[String]) -> Result<()> {
    match args {
        [mode, release, pin, projection, tokenizer, tail @ ..] => {
            let inputs = Inputs::open(release, pin, projection, tokenizer)?;
            match (mode.as_str(), tail) {
                ("preflight", []) => {
                    inputs.messages(projection)?;
                    Ok(())
                }
                ("ordinary", [chat, arm, checkpoint, template, output]) => ordinary(
                    inputs, pin, projection, tokenizer, chat, arm, checkpoint, template, output,
                ),
                #[cfg(feature = "physical")]
                ("physical", [arm, checkpoint, cubin, output]) => {
                    physical(inputs, pin, arm, checkpoint, cubin, output)
                }
                ("parity", [ordinary_root, physical_root, output]) => {
                    parity(inputs, pin, ordinary_root, physical_root, output)
                }
                _ => Err(
                    "expected preflight, ordinary, physical, or parity arguments (see README)"
                        .into(),
                ),
            }
        }
        _ => Err("expected MODE RELEASE RELEASE_SHA PROJECTION TOKENIZER [MODE_ARGS]".into()),
    }
}
