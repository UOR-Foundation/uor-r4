// Reuse the frozen client manifest, canonical physical replay, proposal
// validation and parity checks. This release admits new sealed model digests
// and literal single-turn questions as well as multi-turn conversations.
fn load_paired(go: &str, pin: &str, projection: &str, tok: &str) -> Result<Inputs> {
    let release: Release = serde_json::from_slice(&pinned(go, pin)?)?;
    require(
        release.schema == "uor-r4.4398-eval/1"
            && release.checkpoints.len() == 3
            && ARMS
                .iter()
                .all(|arm| release.checkpoints.get(*arm).is_some_and(|h| valid_sha(h)))
            && release.checkpoints["frozen"] == FROZEN
            && release.chat_sha256 == CHAT
            && release.cubin_sha256 == CANONICAL_CUBIN
            && valid_sha(&release.client_sha256)
            && release.gpu_uuid == "GPU-7c813ad0-2151-bb1d-5efb-a3340b9a6a41",
        "wrong evaluation release",
    )?;
    let bytes = pinned(projection, &release.projection_sha256)?;
    let cases: Vec<Case> = std::str::from_utf8(&bytes)?
        .lines()
        .map(serde_json::from_str)
        .collect::<std::result::Result<_, _>>()?;
    require(
        cases.len() == CASES
            && cases.iter().enumerate().all(|(i, c)| {
                c.id == i
                    && c.messages == format!("{i:03}.json")
                    && valid_sha(&c.messages_sha256)
                    && (2..=4096 - CAP - 1).contains(&c.prefix.len())
                    && c.prefix[0] == 0
                    && c.prefix[1..]
                        .iter()
                        .all(|&v| (1..VOCAB).contains(&usize::from(v)))
            }),
        "invalid blind projection",
    )?;
    Ok(Inputs {
        release,
        cases,
        tokenizer: tokenizer(tok)?,
    })
}

fn role_files(inputs: &Inputs, projection: &str) -> Result<Vec<Vec<u8>>> {
    let root = Path::new(projection)
        .parent()
        .ok_or("missing projection root")?;
    let protocol = DialogueProtocol::literal_roles_v2(&inputs.tokenizer)?;
    let encoder = protocol.bind(&inputs.tokenizer)?;
    inputs
        .cases
        .iter()
        .map(|case| {
            let bytes = pinned(
                root.join(&case.messages).to_str().ok_or("non-UTF8 path")?,
                &case.messages_sha256,
            )?;
            let turns: Vec<Turn> = serde_json::from_slice(&bytes)?;
            require(
                turns.len() % 2 == 1
                    && turns
                        .iter()
                        .enumerate()
                        .all(|(i, t)| t.role == if i % 2 == 0 { "user" } else { "assistant" }),
                "invalid literal roles",
            )?;
            let messages: Vec<_> = turns
                .iter()
                .map(|t| Message {
                    role: &t.role,
                    content: &t.content,
                })
                .collect();
            let encoded = encoder.encode_assistant_prefix(&messages);
            require(
                encoded.emitted_turns == turns.len()
                    && encoded.special_token_occurrences == 0
                    && encoded
                        .tokens
                        .into_iter()
                        .eq(case.prefix.iter().copied().map(u32::from)),
                "original prefix disagrees with serving",
            )?;
            Ok(bytes)
        })
        .collect()
}

pub fn run_paired() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [mode, go, pin, projection, tok, rest @ ..] = args.as_slice() else {
        return Err("missing MODE GO PIN PROJECTION TOKENIZER".into());
    };
    let inputs = load_paired(go, pin, projection, tok)?;
    match (mode.as_str(), rest) {
        ("grade", [truth, truth_pin, ordinary, physical, out]) => {
            #[derive(Deserialize)]
            struct GradeRelease {
                truth_sha256: String,
            }
            let release: GradeRelease = serde_json::from_slice(&pinned(go, pin)?)?;
            require(
                release.truth_sha256 == *truth_pin,
                "truth digest differs from evaluation release",
            )?;
            score_paired(&inputs, pin, truth, truth_pin, ordinary, physical, out)
        }
        ("preflight", []) => {
            role_files(&inputs, projection)?;
            Ok(())
        }
        ("ordinary", [chat, arm, ck, template, out]) => {
            let messages = role_files(&inputs, projection)?;
            capture_paired(inputs, pin, tok, chat, arm, ck, template, out, messages)
        }
        #[cfg(feature = "physical")]
        ("physical", [arm, ck, cu, out]) => physical(inputs, pin, arm, ck, cu, out),
        ("parity", [ordinary, physical, out]) => parity(inputs, pin, ordinary, physical, out),
        _ => Err("invalid evaluation command".into()),
    }
}

#[allow(clippy::too_many_arguments)]
fn capture_paired(
    inputs: Inputs,
    pin: &str,
    tokenizer: &str,
    chat: &str,
    arm: &str,
    checkpoint: &str,
    template: &str,
    output: &str,
    messages: Vec<Vec<u8>>,
) -> Result<()> {
    let checkpoint_sha = inputs.checkpoint(arm)?;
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
