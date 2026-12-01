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
            std::env::var("CUDA_VISIBLE_DEVICES")? == self.release.gpu_uuid,
            "physical GPU differs from the release",
        )?;
        let checkpoint = self.release.checkpoint.bytes()?;
        let cubin = self.release.cubin.bytes()?;
        let inputs = self
            .rows
            .iter()
            .map(|row| (row.prefix.as_slice(), CAP))
            .collect::<Vec<_>>();
        let baseline = canonical::evaluate_traced(&checkpoint, &cubin, &inputs)?;
        require(
            baseline.len() == self.rows.len(),
            "wrong physical baseline row count",
        )?;
        // Cache identical continuations. Source addresses changing within one
        // prompt have the same recurrent effect if their original IDs agree.
        let mut extended = BTreeMap::new();
        for addresses in self.addresses.values() {
            for (row, address) in self.rows.iter().zip(addresses) {
                if let Some(address) = address {
                    extended
                        .entry((row.id, address.token_id))
                        .or_insert_with(|| {
                            let mut teacher_prefix = row.prefix.clone();
                            teacher_prefix.push(address.token_id);
                            teacher_prefix
                        });
                }
            }
        }
        let inputs = extended
            .values()
            .map(|prefix| (prefix.as_slice(), CAP - 1))
            .collect::<Vec<_>>();
        let continuations = if inputs.is_empty() {
            Vec::new()
        } else {
            canonical::evaluate_traced(&checkpoint, &cubin, &inputs)?
        };
        require(
            continuations.len() == extended.len(),
            "wrong physical continuation count",
        )?;
        let continuations = extended
            .keys()
            .zip(continuations)
            .collect::<BTreeMap<_, _>>();
        fs::create_dir(output)?;
        for arm in ARMS {
            let expected: Vec<Capture> = jsonl(&fs::read(ordinary.join(format!("{arm}.jsonl")))?)?;
            require(
                expected.len() == self.rows.len(),
                "wrong ordinary capture row count",
            )?;
            let mut captures = Vec::new();
            for (row, (base, expected)) in self.rows.iter().zip(baseline.iter().zip(expected)) {
                base.check(row.prefix.len())?;
                let vocabulary_proposal = base.emitted[0];
                let core = match &self.addresses[arm][row.id] {
                    None => base.clone(),
                    Some(address) => {
                        // Original prefix replay supplies the pre-copy boundary.
                        // The same frozen kernel rebuilds that state and commits
                        // exactly one teacher ID before autonomous continuation.
                        let continuation = &continuations[&(row.id, address.token_id)];
                        let emitted = std::iter::once(address.token_id)
                            .chain(continuation.emitted.iter().copied())
                            .collect();
                        let state_boundaries = std::iter::once(base.state_boundaries[0].clone())
                            .chain(continuation.state_boundaries.iter().cloned())
                            .collect();
                        Core {
                            emitted,
                            stop: continuation.stop,
                            state_boundaries,
                        }
                    }
                };
                let measured = self.capture(arm, row, core, vocabulary_proposal)?;
                require(
                    measured == expected,
                    &format!("canonical/ordinary divergence for {arm}/{}", row.id),
                )?;
                captures.push(measured);
            }
            if arm == "absent" {
                self.check_stock(&captures)?;
            }
            write_arm(&output.join(format!("{arm}.jsonl")), &captures)?;
        }
        Ok(())
    }
}
