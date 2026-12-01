use super::*;

#[allow(dead_code)]
mod canonical {
    include!("../../../codex-4386/historical-device/src/main.rs");

    pub(super) fn replay_cuda<A>(
        artifact: &[u8],
        cubin: &[u8],
        inputs: &[(&[u16], usize)],
        consume: impl FnOnce(Vec<(Vec<u16>, &'static str, Vec<(usize, String, String)>)>) -> A,
    ) -> Result<A> {
        let captures = evaluate(artifact, cubin, inputs, true)?;
        Ok(consume(
            captures
                .into_iter()
                .map(|capture| {
                    let stop = match capture.stop {
                        Stop::Eos => "eos",
                        Stop::Cap => "cap",
                        Stop::InvalidBos => "invalid_bos",
                    };
                    let states = capture
                        .state_boundaries
                        .into_iter()
                        .map(|s| {
                            (
                                s.tokens_seen,
                                s.carry_i32le_sha256,
                                s.shift_hist_i32le_sha256,
                            )
                        })
                        .collect();
                    (capture.emitted, stop, states)
                })
                .collect(),
        ))
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn replay_subset(
    go: &str,
    pin: &str,
    arm: &str,
    checkpoint: &str,
    tokenizer_path: &str,
    projection_path: &str,
    roster_pin: &str,
    cubin_path: &str,
    output: &str,
) -> Result<()> {
    let (release, set) = released(go, pin, projection_path, roster_pin)?;
    require(
        std::env::var("CUDA_VISIBLE_DEVICES").as_deref() == Ok(release.gpu_uuid.as_str()),
        "physical replay GPU does not match release",
    )?;
    let binary = std::env::current_exe()?;
    pinned(
        binary.to_str().ok_or("non-UTF8 replay executable path")?,
        &release.physical_sha256,
    )?;
    let checkpoint_sha = release
        .checkpoints
        .get(arm)
        .ok_or("unknown checkpoint arm")?;
    let artifact = pinned(checkpoint, checkpoint_sha)?;
    let cubin = pinned(cubin_path, &release.cubin_sha256)?;
    let tokenizer = tokenizer(tokenizer_path)?;
    require(
        !Path::new(output).exists(),
        "physical output already exists",
    )?;
    let records: Vec<_> = set
        .rows
        .iter()
        .map(|entry| (entry.row.prefix.as_slice(), CAP))
        .collect();
    let raw = canonical::replay_cuda(&artifact, &cubin, &records, |raw| raw)?;
    require(
        raw.len() == SUBSET_ROWS,
        "physical replay row count changed",
    )?;
    let outputs = set
        .rows
        .iter()
        .zip(raw)
        .map(|(entry, (emitted, stop, states))| {
            let prefix = &entry.row;
            let stop = match stop {
                "eos" => Stop::Eos,
                "cap" => Stop::Cap,
                _ => return Err("physical replay emitted BOS".into()),
            };
            require(!emitted.is_empty(), "empty physical emission")?;
            let response_bytes = tokenizer.decode_bytes(
                &content_ids(&emitted, stop)
                    .iter()
                    .copied()
                    .map(u32::from)
                    .collect::<Vec<_>>(),
            );
            let output = Output {
                id: prefix.id,
                prefix_u16le_sha256: prefix_hash(&prefix.prefix),
                emitted,
                stop,
                state_boundaries: states
                    .into_iter()
                    .map(
                        |(tokens_seen, carry_i32le_sha256, shift_hist_i32le_sha256)| Boundary {
                            tokens_seen,
                            carry_i32le_sha256,
                            shift_hist_i32le_sha256,
                        },
                    )
                    .collect(),
                response_bytes,
            };
            validate_output(prefix, &output, &tokenizer)?;
            Ok(output)
        })
        .collect::<Result<_>>()?;
    let directory = Path::new(output);
    fs::create_dir(directory)?;
    write_capture(
        &directory.join("capture.json"),
        pin,
        checkpoint_sha,
        &release.projection_sha256,
        (PHYSICAL, &release.physical_sha256),
        outputs,
    )
}
