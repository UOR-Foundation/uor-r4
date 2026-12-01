use super::*;

#[allow(dead_code)]
mod canonical {
    include!("../../../codex-4386/historical-device/src/main.rs");

    pub(in super::super) fn replay_device(
        artifact: &[u8],
        cubin: &[u8],
        records: &[(&[u16], usize)],
        cases: &[super::Case],
        tokenizer: &ByteBpeTokenizer,
    ) -> Result<Vec<super::Output>> {
        let captures = evaluate(artifact, cubin, records, true)?;
        require(captures.len() == cases.len(), "physical row count mismatch")?;
        captures
            .into_iter()
            .zip(cases)
            .map(|(capture, case)| {
                let stop = match capture.stop {
                    Stop::Eos => super::Stop::Eos,
                    Stop::Cap => super::Stop::Cap,
                    Stop::InvalidBos => super::Stop::InvalidBos,
                };
                require(!capture.emitted.is_empty(), "empty physical emission")?;
                let content = super::content_ids(&capture.emitted, stop);
                let response_bytes = tokenizer
                    .decode_bytes(&content.iter().copied().map(u32::from).collect::<Vec<_>>());
                Ok(super::Output {
                    id: case.id,
                    prefix_u16le_sha256: super::prefix_hash(&case.prefix),
                    emitted: capture.emitted,
                    stop,
                    state_boundaries: capture
                        .state_boundaries
                        .into_iter()
                        .map(|boundary| super::Boundary {
                            tokens_seen: boundary.tokens_seen,
                            carry_i32le_sha256: boundary.carry_i32le_sha256,
                            shift_hist_i32le_sha256: boundary.shift_hist_i32le_sha256,
                        })
                        .collect(),
                    response_bytes,
                })
            })
            .collect()
    }
}

pub(super) use canonical::replay_device as replay;
