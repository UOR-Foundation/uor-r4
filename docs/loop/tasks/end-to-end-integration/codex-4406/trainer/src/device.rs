use super::*;
use cudarc::driver::{
    CudaContext, CudaFunction, CudaSlice, CudaStream, LaunchConfig, PushKernelArg,
};
use cudarc::ptx::Ptx;
use std::sync::Arc;

struct DeviceHead {
    hidden: CudaSlice<i32>,
    bases: CudaSlice<i32>,
    targets: CudaSlice<i32>,
    eligibility: CudaSlice<i32>,
    peaks: CudaSlice<i32>,
    dots: CudaSlice<i64>,
    online_dots: CudaSlice<i64>,
    rows: CudaSlice<i16>,
}

pub struct FitResult {
    pub rows: [Vec<i16>; 2],
    pub touched: [BTreeSet<usize>; 2],
    pub backend: String,
    pub cubin_sha256: String,
}

impl DeviceHead {
    fn new(stream: &Arc<CudaStream>, head: &Head, rows: &[i16]) -> Result<Self> {
        Ok(Self {
            hidden: stream.clone_htod(&head.hidden)?,
            bases: stream.clone_htod(&head.bases)?,
            targets: stream.clone_htod(&head.targets)?,
            eligibility: stream.clone_htod(&head.eligibility)?,
            peaks: stream.clone_htod(&head.peaks)?,
            dots: stream.alloc_zeros(WIDTH)?,
            online_dots: stream.alloc_zeros(head.targets.len() * WIDTH)?,
            rows: stream.clone_htod(rows)?,
        })
    }

    fn score(
        &mut self,
        stream: &Arc<CudaStream>,
        kernel: &CudaFunction,
        sample: usize,
    ) -> Result<()> {
        let mut launch = stream.launch_builder(kernel);
        let dim = DIM as i32;
        let sample = sample as i32;
        launch
            .arg(&self.rows)
            .arg(&self.hidden)
            .arg(&self.bases)
            .arg(&mut self.dots)
            .arg(&dim)
            .arg(&sample);
        // The grid enumerates candidates for one position. The scratch has WIDTH words.
        unsafe {
            launch.launch(LaunchConfig {
                grid_dim: (WIDTH as u32, 1, 1),
                block_dim: (128, 1, 1),
                shared_mem_bytes: 0,
            })?;
        }
        Ok(())
    }

    fn update(
        &mut self,
        stream: &Arc<CudaStream>,
        kernel: &CudaFunction,
        records: &mut CudaSlice<i64>,
        sample: usize,
        offset: usize,
    ) -> Result<()> {
        let mut launch = stream.launch_builder(kernel);
        let dim = DIM as i32;
        let shift = ButterflyV4Model::head_dot_shift(DIM) as i32;
        let sample = sample as i32;
        let offset = offset as i32;
        launch
            .arg(&mut self.rows)
            .arg(&self.hidden)
            .arg(&self.bases)
            .arg(&self.targets)
            .arg(&self.eligibility)
            .arg(&self.peaks)
            .arg(&self.dots)
            .arg(&mut self.online_dots)
            .arg(records)
            .arg(&dim)
            .arg(&shift)
            .arg(&ACT_CLAMP)
            .arg(&sample)
            .arg(&offset);
        // An ordered launch follows the sample's complete candidate scoring.
        // The masks, rows, and record offsets are validated on the host.
        unsafe {
            launch.launch(LaunchConfig {
                grid_dim: (1, 1, 1),
                block_dim: (128, 1, 1),
                shared_mem_bytes: 0,
            })?;
        }
        Ok(())
    }
}

fn verify_dots(head: &Head, sample: usize, rows: &[i16], scores: &[i64; WIDTH]) -> Result<()> {
    let base = head.bases[sample] as usize;
    let hidden = &head.hidden[sample * DIM..(sample + 1) * DIM];
    for (j, &gpu) in scores.iter().enumerate() {
        let start = (base + j) * DIM;
        ensure(
            gpu == dot(hidden, &rows[start..start + DIM]),
            "raw GPU dot differs from pinned host arithmetic",
        )?;
    }
    Ok(())
}

fn frozen_rank(
    stream: &Arc<CudaStream>,
    score_kernel: &CudaFunction,
    device: &mut DeviceHead,
    head: &Head,
    sample: usize,
    witness_rows: Option<&[i16]>,
) -> Result<Rank> {
    device.score(stream, score_kernel, sample)?;
    let mut scores = [0i64; WIDTH];
    stream.memcpy_dtoh(&device.dots, scores.as_mut_slice())?;
    stream.synchronize()?;

    if let Some(rows) = witness_rows {
        verify_dots(head, sample, rows, &scores)?;
    }
    Ok(rank(
        &scores,
        &head.eligibility[sample * WIDTH..(sample + 1) * WIDTH],
        head.bases[sample] as usize,
        head.targets[sample] as usize,
    ))
}

pub fn train(
    model: &ButterflyV4Model,
    heads: [&Head; 2],
    labels: &[Label],
    sweeps: &mut impl Write,
    steps: &mut impl Write,
) -> Result<FitResult> {
    let ctx = CudaContext::new(0)?;
    ensure(
        ctx.compute_capability()? == (8, 9),
        "requires an SM89 CUDA device",
    )?;
    let backend = ctx.name()?;
    ensure(backend.contains("4090"), "requires Wick RTX 4090")?;
    let stream = ctx.default_stream();
    let cubin_path = env!("ANSWER_FIT_CUBIN");
    let cubin_sha256 = sha(&fs::read(cubin_path)?);
    let module = ctx.load_module(Ptx::from_file(cubin_path))?;
    let score_kernel = module.load_function("score_candidates")?;
    let update_kernel = module.load_function("fit_target")?;
    let initial = [&model.coarse_centroids, &model.readout_emb];
    let mut gpu = [
        DeviceHead::new(&stream, heads[0], initial[0])?,
        DeviceHead::new(&stream, heads[1], initial[1])?,
    ];
    let count = labels.len();
    let mut records = stream.alloc_zeros::<i64>(count * 2 * STEP_WORDS)?;
    let mut touched = [BTreeSet::new(), BTreeSet::new()];
    let names = ["coarse", "fine"];
    let mut final_rows = [Vec::new(), Vec::new()];

    for sweep in 0..=SWEEPS {
        let mut violations = [0; 2];
        let mut clipped = [0; 2];
        if sweep > 0 {
            for sample in 0..count {
                for (level, device) in gpu.iter_mut().enumerate() {
                    device.score(&stream, &score_kernel, sample)?;
                    device.update(
                        &stream,
                        &update_kernel,
                        &mut records,
                        sample,
                        sample * 2 + level,
                    )?;
                }
            }
            let telemetry = stream.clone_dtoh(&records)?;
            let online_dots = [
                stream.clone_dtoh(&gpu[0].online_dots)?,
                stream.clone_dtoh(&gpu[1].online_dots)?,
            ];
            for (k, words) in telemetry.chunks_exact(STEP_WORDS).enumerate() {
                let (sample, level) = (k / 2, k % 2);
                let head = heads[level];
                let base = head.bases[sample] as usize;
                let target = base + head.targets[sample] as usize;
                let rival = usize::try_from(words[1])?;
                let target_index = head.targets[sample] as usize;
                let candidates = &online_dots[level][sample * WIDTH..(sample + 1) * WIDTH];
                let allowed = &head.eligibility[sample * WIDTH..(sample + 1) * WIDTH];
                let oracle = rank(candidates, allowed, base, target_index);
                ensure(
                    words[0] == target as i64
                        && rival == oracle.rival_row
                        && words[2] == oracle.rank as i64
                        && words[3] == oracle.ties as i64
                        && words[6] == candidates[target_index]
                        && words[7] == candidates[rival - base],
                    "device target, strongest eligible rival, rank or ties disagreed with online oracle",
                )?;
                let gap_before = words[4] - words[5];
                ensure(
                    q15(words[6]) as i64 == words[4]
                        && q15(words[7]) as i64 == words[5]
                        && i64::from(q15(words[6] + words[10]) - q15(words[7] - words[10]))
                            == words[13]
                        && (0..=64).contains(&words[8])
                        && words[9] >= words[10]
                        && words[10] >= 0,
                    "invalid quantized movement telemetry",
                )?;
                violations[level] += usize::from(gap_before < i64::from(MARGIN));
                clipped[level] += words[11];
                if words[12] > 0 {
                    touched[level].extend([target, rival]);
                }
                jsonl(
                    steps,
                    &json!({
                        "sweep":sweep,"id":labels[sample].id,"target_token":labels[sample].target,"level":names[level],
                        "target_row":target,"rival_row":rival,"rank_before":words[2],"ties_before":words[3],
                        "target_score_before":words[4],"rival_score_before":words[5],"gap_before_q15":gap_before,
                        "target_dot_before":words[6],"rival_dot_before":words[7],"coordinate_scale":words[8],
                        "unclipped_predicted_gap_dot_movement":2 * words[9],
                        "clipped_predicted_gap_dot_movement":2 * words[10],"clipped_coordinates":words[11],
                        "changed_coordinates_per_row":words[12],"updated_pair_gap_q15":words[13]
                    }),
                )?;
            }
        }
        let mut ranks = [Vec::new(), Vec::new()];
        for (level, device) in gpu.iter_mut().enumerate() {
            let witness_rows = match sweep {
                0 => Some(initial[level].as_slice()),
                SWEEPS => {
                    final_rows[level] = stream.clone_dtoh(&device.rows)?;
                    Some(final_rows[level].as_slice())
                }
                _ => None,
            };
            for sample in 0..count {
                ranks[level].push(frozen_rank(
                    &stream,
                    &score_kernel,
                    device,
                    heads[level],
                    sample,
                    witness_rows,
                )?);
            }
        }
        let positions: Vec<_> = labels.iter().zip(ranks[0].iter().zip(&ranks[1])).map(|(label, (coarse, fine))| {
            json!({"id":label.id,"target_token":label.target,"coarse":coarse,"fine":fine})
        }).collect();
        jsonl(
            sweeps,
            &json!({
                "sweep":sweep,"position_ranks":positions,"online_margin_violations_coarse_fine":violations,
                "online_clipped_coordinates_coarse_fine":clipped,
            }),
        )?;
    }
    stream.synchronize()?;
    Ok(FitResult {
        rows: final_rows,
        touched,
        backend,
        cubin_sha256,
    })
}

pub fn planted() -> Result<()> {
    let ctx = CudaContext::new(0)?;
    ensure(
        ctx.compute_capability()? == (8, 9) && ctx.name()?.contains("4090"),
        "requires Wick SM89 RTX 4090",
    )?;
    let stream = ctx.default_stream();
    let module = ctx.load_module(Ptx::from_file(env!("ANSWER_FIT_CUBIN")))?;
    let score_kernel = module.load_function("score_candidates")?;
    let update_kernel = module.load_function("fit_target")?;
    let mut result = Vec::new();
    for base in [0, WIDTH * 4] {
        let mut head = Head {
            hidden: vec![0; 3 * DIM],
            bases: vec![base as i32; 3],
            targets: vec![0, 1, 1],
            eligibility: vec![1; 3 * WIDTH],
            peaks: vec![ACT_CLAMP; 3],
        };
        head.hidden[0] = ACT_CLAMP;
        head.hidden[DIM + 1] = -ACT_CLAMP;
        head.hidden[2 * DIM] = ACT_CLAMP;
        for mask in head.eligibility.chunks_exact_mut(WIDTH) {
            mask[WIDTH - 1] = 0;
        }
        let labels = [
            Label { id: 0, target: 1 },
            Label { id: 1, target: 2 },
            Label { id: 2, target: 2 },
        ];
        let collisions = collision_summary(&head, &labels);
        ensure(
            collisions["exact_conflicts"] == 1,
            "planted conflict was missed",
        )?;
        let mut rows = vec![0; (base + WIDTH) * DIM];
        rows[(base + 2) * DIM] = 6;
        rows[(base + 2) * DIM + 1] = -6;
        rows[(base + WIDTH - 1) * DIM] = 30000;
        rows[(base + WIDTH - 1) * DIM + 1] = -30000;
        let mut gpu = DeviceHead::new(&stream, &head, &rows)?;
        let mut records = stream.alloc_zeros::<i64>(2 * STEP_WORDS)?;
        let read_rank = |device: &mut DeviceHead, rows: &[i16]| -> Result<Vec<Rank>> {
            (0..head.targets.len())
                .map(|sample| {
                    frozen_rank(&stream, &score_kernel, device, &head, sample, Some(rows))
                })
                .collect()
        };
        let before = read_rank(&mut gpu, &rows)?;
        ensure(
            before[..2]
                .iter()
                .all(|r| r.rank == 2 && r.rival_row == base + 2),
            "planted rows should initially lose",
        )?;
        for sample in 0..2 {
            gpu.score(&stream, &score_kernel, sample)?;
            gpu.update(&stream, &update_kernel, &mut records, sample, sample)?;
        }
        let fitted = stream.clone_dtoh(&gpu.rows)?;
        let after = read_rank(&mut gpu, &fitted)?;
        let update = stream.clone_dtoh(&records)?;
        ensure(
            after[..2]
                .iter()
                .all(|r| r.rank == 1 && r.ties == 0 && r.target_score - r.rival_score >= MARGIN),
            "planted rows failed strict margin",
        )?;
        for (k, words) in update.chunks_exact(STEP_WORDS).enumerate() {
            ensure(
                words[0] == (base + k) as i64
                    && words[1] == (base + 2) as i64
                    && words[8] == 4
                    && words[11] == 0
                    && words[12] == 1
                    && fitted[(base + k) * DIM + k] == if k == 0 { 4 } else { -4 },
                "planted exact symmetric step differed",
            )?;
        }
        ensure(
            fitted[(base + 2) * DIM..(base + 2) * DIM + 2] == [2, -2],
            "planted exact rival movement differed",
        )?;
        result.push(
            json!({"base":base,"before":&before[..2],"after":&after[..2],"conflicts":collisions,
            "step_words":update}),
        );
    }
    println!("{}", serde_json::to_string_pretty(&result)?);
    Ok(())
}
