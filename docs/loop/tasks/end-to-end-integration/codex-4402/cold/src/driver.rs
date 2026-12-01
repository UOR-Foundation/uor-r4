// Retain the archived ordinary trace and capture serialization contract.
#![allow(dead_code)]
include!("../../../codex-4390/eval/src/main.rs");

#[cfg(feature = "physical")]
#[path = "device.rs"]
mod device;

#[path = "fit_seal.rs"]
mod fit_seal;

const MODELS: [&str; 3] = ["frozen", "aligned4x", "aligned1x"];
const CHAT: &str = "5c6ea7a4f7213a278ff2160bd748365a2154a9794f98b6718830a89aa172ee8f";
const GPU: &str = "GPU-7c813ad0-2151-bb1d-5efb-a3340b9a6a41";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Pin {
    path: String,
    sha256: String,
}
impl Pin {
    fn bytes(&self) -> Result<Vec<u8>> {
        pinned(&self.path, &self.sha256)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Go {
    schema: String,
    driver: Pin,
    chat: Pin,
    cubin: Pin,
    tokenizer: Pin,
    projection: Pin,
    checkpoints: BTreeMap<String, Pin>,
    fit: Pin,
    fit_complete: Pin,
    run_go: Pin,
    gpu_uuid: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Blind {
    schema: String,
    tokenizer_sha256: String,
    rows: Vec<BlindRow>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BlindRow {
    id: usize,
    prefix: Vec<u16>,
    messages: Vec<Turn>,
}

struct Plan {
    go: Go,
    rows: Vec<(Prefix, Vec<u8>)>,
    tokenizer: ByteBpeTokenizer,
}

impl Plan {
    fn load(path: &str, pin: &str) -> Result<Self> {
        let go: Go = serde_json::from_slice(&pinned(path, pin)?)?;
        require(
            go.schema == "uor-r4.4402-cold-release/1"
                && go.gpu_uuid == GPU
                && go.chat.sha256 == CHAT
                && go.cubin.sha256 == CANONICAL_CUBIN
                && go.tokenizer.sha256 == TOKENIZER
                && go.checkpoints.len() == MODELS.len()
                && MODELS.iter().all(|arm| go.checkpoints.contains_key(*arm))
                && go.checkpoints["frozen"].sha256 == FROZEN
                && digest(&fs::read(std::env::current_exe()?)?) == go.driver.sha256,
            "cold release identity mismatch",
        )?;
        fit_seal::verify(&go)?;
        go.chat.bytes()?;
        go.cubin.bytes()?;
        for checkpoint in go.checkpoints.values() {
            model(&checkpoint.path, &checkpoint.sha256)?;
        }
        let tokenizer = tokenizer(&go.tokenizer.path)?;
        let blind: Blind = serde_json::from_slice(&go.projection.bytes()?)?;
        require(
            blind.schema == "uor-r4.4402-natural-prefixes/1"
                && blind.tokenizer_sha256 == TOKENIZER
                && blind.rows.len() == 128
                && blind.rows.windows(2).all(|rows| rows[0].id < rows[1].id),
            "blind natural roster identities disagree",
        )?;
        let protocol = DialogueProtocol::literal_roles_v2(&tokenizer)?;
        let encoder = protocol.bind(&tokenizer)?;
        let rows = blind
            .rows
            .into_iter()
            .map(|row| {
                require(
                    row.id < 128
                        && valid_prefix(&row.prefix)
                        && !row.messages.is_empty()
                        && row.messages.len() % 2 == 1
                        && row.messages.iter().enumerate().all(|(i, turn)| {
                            turn.role == if i % 2 == 0 { "user" } else { "assistant" }
                        }),
                    "invalid natural role history",
                )?;
                let messages = row
                    .messages
                    .iter()
                    .map(|turn| Message {
                        role: &turn.role,
                        content: &turn.content,
                    })
                    .collect::<Vec<_>>();
                let encoded = encoder.encode_assistant_prefix(&messages);
                require(
                    encoded.emitted_turns == messages.len()
                        && encoded.special_token_occurrences == 0
                        && encoded
                            .tokens
                            .into_iter()
                            .eq(row.prefix.iter().copied().map(u32::from)),
                    "literal role bytes disagree with original prefix IDs",
                )?;
                Ok((
                    Prefix {
                        id: row.id,
                        prefix: row.prefix,
                    },
                    serde_json::to_vec(&row.messages)?,
                ))
            })
            .collect::<Result<Vec<_>>>()?;
        Ok(Self {
            go,
            rows,
            tokenizer,
        })
    }

    fn ordinary(&self, pin: &str, output: &Path) -> Result<()> {
        fs::create_dir(output)?;
        for arm in MODELS {
            let checkpoint = &self.go.checkpoints[arm];
            let dir = output.join(arm);
            fs::create_dir(&dir)?;
            let manifest = dir.join("manifest.json");
            write_json(
                &manifest,
                &serde_json::json!({
                    "schema": "uor-r4.butterfly-v4-chat/1", "checkpoint_sha256": checkpoint.sha256,
                    "tokenizer_sha256": TOKENIZER, "dialogue_protocol": 2,
                    "vocab_size": VOCAB, "bos_id": 0, "eos_id": 1,
                }),
            )?;
            let manifest_sha = digest(&fs::read(&manifest)?);
            let mut outputs = Vec::new();
            for (row, messages) in &self.rows {
                let roles = dir.join(format!("{}.messages.json", row.id));
                create(&roles)?.write_all(messages)?;
                let trace_path = dir.join(format!("{}.trace.json", row.id));
                let result = Command::new(&self.go.chat.path)
                    .arg("--butterfly-v4")
                    .arg(&manifest)
                    .arg(&manifest_sha)
                    .arg(&checkpoint.path)
                    .arg(&self.go.tokenizer.path)
                    .arg(roles)
                    .arg(CAP.to_string())
                    .arg("--trace")
                    .arg(&trace_path)
                    .output()?;
                require(
                    result.status.success(),
                    &format!(
                        "ordinary client failed for {arm}/{}: {}",
                        row.id,
                        String::from_utf8_lossy(&result.stderr),
                    ),
                )?;
                let trace: ChatTrace = serde_json::from_slice(&fs::read(&trace_path)?)?;
                let stop = match trace.stop {
                    Stop::Eos => b"stop=eos\n".as_slice(),
                    Stop::Cap => b"stop=cap\n",
                    Stop::InvalidBos => b"stop=invalid_bos\n",
                };
                require(
                    trace.prefix == row.prefix
                        && trace.checkpoint_sha256 == checkpoint.sha256
                        && trace.manifest_sha256 == manifest_sha
                        && trace.tokenizer_sha256 == TOKENIZER
                        && trace.max_tokens == CAP
                        && (trace.bos_id, trace.eos_id, trace.vocab_size) == (0, 1, VOCAB)
                        && result.stderr == stop,
                    "ordinary trace provenance or stop disagrees",
                )?;
                let capture = Output {
                    id: row.id,
                    prefix_u16le_sha256: trace.prefix_u16le_sha256,
                    emitted: trace.emitted,
                    stop: trace.stop,
                    state_boundaries: trace.state_boundaries,
                    response_bytes: result.stdout,
                };
                validate_output(row, &capture, &self.tokenizer)?;
                outputs.push(capture);
            }
            write_capture(
                &dir.join("capture.json"),
                pin,
                &checkpoint.sha256,
                &self.go.projection.sha256,
                (ORDINARY, &self.go.chat.sha256),
                outputs,
            )?;
        }
        Ok(())
    }
}

pub(super) fn dispatch(args: &[String]) -> Result<()> {
    match args {
        [cmd, go, pin] if cmd == "preflight" => {
            let plan = Plan::load(go, pin)?;
            println!("{}", serde_json::json!({
                "schema": "uor-r4.4402-cold-preflight/1",
                "release_sha256": pin,
                "rows": plan.rows.len(),
            }));
            Ok(())
        }
        [cmd, go, pin, output] if cmd == "ordinary" => Plan::load(go, pin)?.ordinary(pin, Path::new(output)),
        #[cfg(feature = "physical")]
        [cmd, go, pin, output, ordinary] if cmd == "physical" =>
            Plan::load(go, pin)?.physical(pin, Path::new(output), Path::new(ordinary)),
        #[cfg(feature = "physical")]
        [cmd, go, pin, teacher_go, teacher_pin] if cmd == "teacher-preflight" =>
            Plan::load(go, pin)?.teacher_preflight(pin, teacher_go, teacher_pin),
        #[cfg(feature = "physical")]
        [cmd, go, pin, teacher_go, teacher_pin, output, physical] if cmd == "teacher" =>
            Plan::load(go, pin)?.teacher(pin, teacher_go, teacher_pin, Path::new(output), Path::new(physical)),
        _ => Err("preflight GO SHA | ordinary GO SHA NEW_OUTPUT | physical GO SHA NEW_OUTPUT ORDINARY | teacher-preflight GO SHA TEACHER_GO TEACHER_SHA | teacher GO SHA TEACHER_GO TEACHER_SHA NEW_OUTPUT PHYSICAL".into()),
    }
}
