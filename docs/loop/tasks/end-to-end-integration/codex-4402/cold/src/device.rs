use super::*;
use cudarc::driver::CudaContext;
use uor_r4_native_vector::butterfly_rotor_v4::ButterflyV4AdamState;

#[allow(dead_code)]
mod canonical {
    include!("../../../codex-4386/historical-device/src/main.rs");

    pub(super) fn traced(
        artifact: &[u8],
        cubin: &[u8],
        records: &[(&[u16], usize)],
    ) -> Result<Vec<super::DeviceTrace>> {
        evaluate(artifact, cubin, records, true)?
            .into_iter()
            .map(|capture| Ok(serde_json::from_value(serde_json::to_value(capture)?)?))
            .collect()
    }
}

#[allow(dead_code)]
#[path = "../../../antigravity-7/butterfly-v4/src/cuda_backend.rs"]
mod stock;

fn verify_gpu() -> Result<()> {
    use std::env;
    require(
        env::var("CUDA_VISIBLE_DEVICES").as_deref() == Ok(GPU)
            && env::var("CUDA_DISABLE_PTX_JIT").as_deref() == Ok("1")
            && env::var("CUDA_DISABLE_JIT").as_deref() == Ok("1")
            && env::var_os("CUDA_FORCE_PTX_JIT").is_none()
            && env::var_os("CUDA_FORCE_JIT").is_none()
            && digest(stock::gpu::INT_V4_CUBIN_BYTES) == CANONICAL_CUBIN,
        "wrong CUDA selection, JIT policy or linked stock cubin",
    )?;
    require(
        CudaContext::device_count()? == 1,
        "expected one visible GPU",
    )?;
    let ctx = CudaContext::new(0)?;
    let uuid: String = ctx
        .uuid()?
        .bytes
        .iter()
        .map(|&b| format!("{:02x}", b as u8))
        .collect();
    require(
        ctx.compute_capability()? == (8, 9) && uuid == GPU[4..].replace('-', ""),
        "Wick stock SM89 device identity changed",
    )
}

#[derive(Deserialize)]
struct DeviceTrace {
    emitted: Vec<u16>,
    stop: Stop,
    state_boundaries: Vec<Boundary>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TeacherRelease {
    schema: String,
    cold_release_sha256: String,
    truth: Pin,
}

#[derive(Deserialize)]
struct Truth {
    schema: String,
    projection_sha256: String,
    rows: Vec<Answer>,
}

#[derive(Deserialize)]
struct Answer {
    id: usize,
    pair: usize,
    cohort: String,
    domain: String,
    partner_id: usize,
    prefix_u16le_sha256: String,
    original: Vec<u16>,
    exchanged: Vec<u16>,
}

#[derive(Serialize)]
struct Probe {
    id: usize,
    target_id: usize,
    prefix_u16le_sha256: String,
    expected: Vec<u16>,
    predicted: Vec<u16>,
    target_in_prompt: Vec<bool>,
}

struct Batch {
    tokens: Vec<u16>,
    mask: Vec<u8>,
    offsets: Vec<u64>,
    lengths: Vec<u32>,
    ranges: Vec<std::ops::Range<usize>>,
    probes: Vec<Probe>,
}

fn prepare(plan: &Plan, truth: Truth) -> Result<Batch> {
    let by_id: BTreeMap<_, _> = truth.rows.iter().map(|row| (row.id, row)).collect();
    require(
        truth.schema == "uor-r4.4402-natural-truth/1"
            && truth.projection_sha256 == plan.go.projection.sha256
            && truth.rows.len() == plan.rows.len()
            && by_id.len() == truth.rows.len()
            && truth.rows.iter().filter(|row| row.cohort == "fit").count() == 64,
        "reference roster identity or count changed",
    )?;
    let mut batch = Batch {
        tokens: Vec::new(),
        mask: Vec::new(),
        offsets: Vec::new(),
        lengths: Vec::new(),
        ranges: Vec::new(),
        probes: Vec::new(),
    };
    for (row, _) in &plan.rows {
        let source = by_id.get(&row.id).ok_or("missing reference row")?;
        let other = by_id.get(&source.partner_id).ok_or("missing partner")?;
        require(
            source.cohort == (if row.id < 64 { "fit" } else { "held" })
                && source.domain == (if row.id % 64 < 32 { "squad" } else { "d87" })
                && source.pair == row.id / 2
                && source.pair == other.pair
                && source.domain == other.domain
                && source.cohort == other.cohort
                && source.id != other.id
                && other.partner_id == source.id
                && source.original != source.exchanged
                && source.exchanged == other.original
                && source.prefix_u16le_sha256 == prefix_hash(&row.prefix),
            "invalid reference pair, split or prefix",
        )?;
        for (target_id, expected) in [(source.id, &source.original), (other.id, &other.original)] {
            require(
                (2..=CAP).contains(&expected.len())
                    && expected.last() == Some(&1)
                    && expected[..expected.len() - 1]
                        .iter()
                        .all(|&id| (2..VOCAB as u16).contains(&id)),
                "invalid complete reference through EOS",
            )?;
            let start = batch.tokens.len();
            batch.offsets.push(start as u64);
            batch.tokens.extend_from_slice(&row.prefix);
            batch.mask.resize(batch.tokens.len(), 0);
            let opening = batch.tokens.len();
            batch.tokens.extend_from_slice(expected);
            batch.mask.resize(batch.tokens.len(), 1);
            batch.lengths.push((batch.tokens.len() - start) as u32);
            batch.ranges.push(opening..batch.tokens.len());
            batch.probes.push(Probe {
                id: row.id,
                target_id,
                prefix_u16le_sha256: source.prefix_u16le_sha256.clone(),
                expected: expected.clone(),
                predicted: Vec::new(),
                target_in_prompt: expected
                    .iter()
                    .map(|&id| id >= 2 && row.prefix.contains(&id))
                    .collect(),
            });
        }
    }
    Ok(batch)
}

impl Plan {
    fn capture(&self, root: &Path, arm: &str, pin: &str, backend: &str) -> Result<Captures> {
        let capture: Captures =
            serde_json::from_slice(&fs::read(root.join(arm).join("capture.json"))?)?;
        let backend_sha = if backend == ORDINARY {
            &self.go.chat.sha256
        } else {
            &self.go.driver.sha256
        };
        require(
            capture.schema == "uor-r4.4390-reply-captures/1"
                && capture.release_sha256 == pin
                && capture.projection_sha256 == self.go.projection.sha256
                && capture.checkpoint_sha256 == self.go.checkpoints[arm].sha256
                && capture.backend == backend
                && capture.backend_sha256 == *backend_sha
                && capture.rows.len() == self.rows.len(),
            "free-running capture provenance or roster size disagrees",
        )?;
        for ((row, _), output) in self.rows.iter().zip(&capture.rows) {
            validate_output(row, output, &self.tokenizer)?;
        }
        Ok(capture)
    }

    pub(super) fn physical(&self, pin: &str, output: &Path, ordinary: &Path) -> Result<()> {
        verify_gpu()?;
        let cubin = self.go.cubin.bytes()?;
        let prompts: Vec<_> = self
            .rows
            .iter()
            .map(|(row, _)| (row.prefix.as_slice(), CAP))
            .collect();
        fs::create_dir(output)?;
        for arm in MODELS {
            let checkpoint = &self.go.checkpoints[arm];
            let captures = canonical::traced(&checkpoint.bytes()?, &cubin, &prompts)?;
            let ordinary = self.capture(ordinary, arm, pin, ORDINARY)?;
            require(
                captures.len() == self.rows.len(),
                "physical roster size changed",
            )?;
            let outputs = self
                .rows
                .iter()
                .zip(captures)
                .zip(ordinary.rows)
                .map(|(((row, _), trace), expected)| {
                    require(!trace.emitted.is_empty(), "device trace omitted proposals")?;
                    let response_bytes = self.tokenizer.decode_bytes(
                        &content_ids(&trace.emitted, trace.stop)
                            .iter()
                            .copied()
                            .map(u32::from)
                            .collect::<Vec<_>>(),
                    );
                    let actual = Output {
                        id: row.id,
                        prefix_u16le_sha256: prefix_hash(&row.prefix),
                        emitted: trace.emitted,
                        stop: trace.stop,
                        state_boundaries: trace.state_boundaries,
                        response_bytes,
                    };
                    require(
                        actual == expected,
                        &format!(
                            "ordinary and canonical state or reply differ for {arm}/{}",
                            row.id
                        ),
                    )?;
                    Ok(actual)
                })
                .collect::<Result<Vec<_>>>()?;
            let dir = output.join(arm);
            fs::create_dir(&dir)?;
            write_capture(
                &dir.join("capture.json"),
                pin,
                &checkpoint.sha256,
                &self.go.projection.sha256,
                (PHYSICAL, &self.go.driver.sha256),
                outputs,
            )?;
        }
        Ok(())
    }

    fn load_teacher(
        &self,
        cold_pin: &str,
        release: &str,
        pin: &str,
    ) -> Result<(TeacherRelease, Batch)> {
        let release: TeacherRelease = serde_json::from_slice(&pinned(release, pin)?)?;
        require(
            release.schema == "uor-r4.4402-teacher-release/1"
                && release.cold_release_sha256 == cold_pin,
            "teacher release identity mismatch",
        )?;
        let batch = prepare(self, serde_json::from_slice(&release.truth.bytes()?)?)?;
        Ok((release, batch))
    }

    pub(super) fn teacher_preflight(&self, cold_pin: &str, release: &str, pin: &str) -> Result<()> {
        let (release, batch) = self.load_teacher(cold_pin, release, pin)?;
        println!(
            "{}",
            serde_json::json!({
                "schema": "uor-r4.4402-teacher-preflight/1",
                "cold_release_sha256": cold_pin,
                "release_sha256": pin,
                "truth_sha256": release.truth.sha256,
                "probes": batch.probes.len(),
                "target_positions": batch.ranges.iter().map(|range| range.len()).sum::<usize>(),
            })
        );
        Ok(())
    }

    pub(super) fn teacher(
        &self,
        cold_pin: &str,
        release: &str,
        pin: &str,
        output: &Path,
        physical: &Path,
    ) -> Result<()> {
        verify_gpu()?;
        let (release, mut batch) = self.load_teacher(cold_pin, release, pin)?;
        fs::create_dir(output)?;
        for arm in MODELS {
            let checkpoint = &self.go.checkpoints[arm];
            let free = self.capture(physical, arm, cold_pin, PHYSICAL)?;
            let model = model(&checkpoint.path, &checkpoint.sha256)?;
            let engine = stock::gpu::CudaV4ButterflyEngine::new(
                &model,
                &ButterflyV4AdamState::zeros(model.cfg),
                1,
                1,
            )?;
            let (_, ids) = engine.eval_records(
                &batch.tokens,
                &batch.mask,
                &batch.offsets,
                &batch.lengths,
                false,
            )?;
            require(
                ids.len() == batch.tokens.len(),
                "stock teacher output length mismatch",
            )?;
            let mut common_history_steps = 0;
            for ((probes, ranges), free) in batch
                .probes
                .chunks_exact_mut(2)
                .zip(batch.ranges.chunks_exact(2))
                .zip(free.rows)
            {
                for (probe, range) in probes.iter_mut().zip(ranges) {
                    probe.predicted = ids[range.clone()].to_vec();
                    require(
                        probe.id == free.id
                            && probe
                                .predicted
                                .iter()
                                .all(|id| (1..VOCAB as u16).contains(id)),
                        "invalid stock teacher proposal",
                    )?;
                    for ((&predicted, &target), &actual) in probe
                        .predicted
                        .iter()
                        .zip(&probe.expected)
                        .zip(&free.emitted)
                    {
                        require(
                            predicted == actual,
                            "teacher and free-running proposal differ on common prefix",
                        )?;
                        common_history_steps += 1;
                        if target != actual {
                            break;
                        }
                    }
                }
            }
            write_json(
                &output.join(format!("{arm}.json")),
                &serde_json::json!({
                    "schema": "uor-r4.4402-teacher-trace/1", "arm": arm,
                    "release_sha256": pin, "cold_release_sha256": cold_pin,
                    "projection_sha256": self.go.projection.sha256,
                    "checkpoint_sha256": checkpoint.sha256, "truth_sha256": release.truth.sha256,
                    "common_history_steps": common_history_steps, "rows": batch.probes,
                }),
            )?;
        }
        Ok(())
    }
}
