use super::*;

#[allow(dead_code)]
mod canonical {
    include!("../../../codex-4386/historical-device/src/main.rs");

    pub(super) fn evaluate_traced(
        artifact: &[u8],
        cubin: &[u8],
        records: &[(&[u16], usize)],
    ) -> Result<Vec<super::Core>> {
        evaluate(artifact, cubin, records, true)?
            .into_iter()
            .map(|capture| Ok(serde_json::from_value(serde_json::to_value(capture)?)?))
            .collect()
    }
}

impl Plan {
    pub(super) fn physical(&self, output: &Path, ordinary: &Path) -> Result<()> {
        require(
            std::env::var("CUDA_VISIBLE_DEVICES")? == self.release.gpu_uuid
                && std::env::var("CUDA_DISABLE_JIT")? == "1"
                && std::env::var("CUDA_DISABLE_PTX_JIT")? == "1",
            "wrong canonical CUDA launch environment",
        )?;
        let cubin = self.release.cubin.bytes()?;
        fs::create_dir(output)?;
        for arm in MODELS {
            let checkpoint = self.release.checkpoints[arm].bytes()?;
            for (cohort, rows) in &self.cohorts {
                let prompts: Vec<_> = rows
                    .iter()
                    .map(|row| (row.prefix.as_slice(), CAP))
                    .collect();
                let baseline = canonical::evaluate_traced(&checkpoint, &cubin, &prompts)?;
                require(
                    baseline.len() == rows.len(),
                    "wrong canonical baseline row count",
                )?;
                for action in actions(cohort) {
                    let stem = format!("{arm}-{cohort}-{action}");
                    let path = format!("{stem}.jsonl");
                    let expected: Vec<Capture> = jsonl(&fs::read(ordinary.join(&path))?)?;
                    require(
                        expected.len() == rows.len(),
                        "wrong ordinary capture row count",
                    )?;
                    let copy = *action == "supplied";
                    let continuations = if copy {
                        let extended = rows
                            .iter()
                            .map(|row| {
                                let mut prefix = row.prefix.clone();
                                prefix.push(
                                    row.address
                                        .as_ref()
                                        .ok_or("missing supplied opening")?
                                        .token_id,
                                );
                                Ok(prefix)
                            })
                            .collect::<Result<Vec<_>>>()?;
                        let prompts: Vec<_> = extended
                            .iter()
                            .map(|prefix| (prefix.as_slice(), CAP - 1))
                            .collect();
                        let continuations =
                            canonical::evaluate_traced(&checkpoint, &cubin, &prompts)?;
                        require(
                            continuations.len() == rows.len(),
                            "wrong canonical continuation row count",
                        )?;
                        continuations
                    } else {
                        Vec::new()
                    };
                    let mut captures = Vec::with_capacity(rows.len());
                    for (index, ((row, base), expected)) in
                        rows.iter().zip(&baseline).zip(expected).enumerate()
                    {
                        base.check(row.prefix.len())?;
                        let address = if copy { row.address.clone() } else { None };
                        let core = if let Some(source) = &address {
                            // The stock boundary precedes the supplied opening. Canonical
                            // replay commits that original ID once, then only its own proposals.
                            let tail = &continuations[index];
                            Core {
                                emitted: std::iter::once(source.token_id)
                                    .chain(tail.emitted.iter().copied())
                                    .collect(),
                                stop: tail.stop,
                                state_boundaries: std::iter::once(base.state_boundaries[0].clone())
                                    .chain(tail.state_boundaries.iter().cloned())
                                    .collect(),
                            }
                        } else {
                            base.clone()
                        };
                        let capture =
                            row.capture(core, base.emitted[0], address, &self.tokenizer)?;
                        require(
                            capture == expected,
                            &format!("canonical/ordinary divergence for {stem}/{}", row.id),
                        )?;
                        captures.push(capture);
                    }
                    if arm == "frozen" && *cohort == "guard" {
                        Self::check_guard(&self.release.guard_physical, &captures)?;
                    }
                    write_arm(&output.join(path), &captures)?;
                }
            }
        }
        Ok(())
    }
}
