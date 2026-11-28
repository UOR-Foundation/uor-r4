use crate::cuda_backend::gpu::CudaV3ButterflyEngine;
use cudarc::driver::{CudaFunction, CudaSlice, LaunchConfig, PushKernelArg};

pub(crate) type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
pub(crate) type PairRows = [[i64; 8]; 2];
pub(crate) const MARGIN: i32 = 256;
pub(crate) const RIVAL_GAIN: i32 = 32768;
pub(crate) const STEP: u64 = 3334;

pub(crate) struct Tape {
    pub tokens: Vec<u16>,
    pub mask: Vec<u8>,
    pub lens: [u32; 2],
    pub openings: [u32; 2],
    pub stride: usize,
}

pub(crate) struct Evidence {
    pub exposure: (u128, u64),
    pub strongest: Vec<i64>,
    pub pair: PairRows,
}

pub(crate) struct Attempt<'engine> {
    engine: &'engine mut CudaV3ButterflyEngine,
    evidence: Evidence,
    rows: PairRows,
    margin: i32,
    gain: i32,
    staged: CudaSlice<i64>,
}

pub(crate) struct Verified<'engine> {
    engine: &'engine mut CudaV3ButterflyEngine,
    evidence: Evidence,
    staged: CudaSlice<i64>,
}

pub(crate) fn ensure(ok: bool, message: &str) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(message.into())
    }
}

pub(crate) fn launch<'engine>(
    engine: &'engine mut CudaV3ButterflyEngine,
    kernel: &CudaFunction,
    tape: &Tape,
    eligibility: &[u64; 65],
    rows: &PairRows,
    epoch: u32,
    margin: i32,
    gain: i32,
) -> Result<Attempt<'engine>> {
    ensure(
        tape.stride.checked_mul(tape.lens.len()) == Some(tape.tokens.len())
            && tape.tokens.len() == tape.mask.len()
            && tape.lens.len() <= engine.max_batch
            && tape.lens.iter().all(|&len| {
                (2..=tape.stride).contains(&(len as usize))
                    && len as usize - 1 <= engine.max_seq_len
            })
            && tape
                .tokens
                .iter()
                .all(|&token| usize::from(token) < engine.cfg.vocab)
            && tape
                .openings
                .iter()
                .zip(tape.lens)
                .enumerate()
                .all(|(row, (&opening, len))| {
                    let index = row * tape.stride + opening as usize;
                    opening != 0 && opening < len && tape.mask[index] == 1 && tape.tokens[index] > 1
                }),
        "invalid guarded launch tape",
    )?;

    let stream = &engine.stream;
    let d_tokens = stream.clone_htod(&tape.tokens)?;
    let d_mask = stream.clone_htod(&tape.mask)?;
    let d_lens = stream.clone_htod(&tape.lens)?;
    let d_openings = stream.clone_htod(&tape.openings)?;
    let d_eligibility = stream.clone_htod(eligibility)?;
    let flat_rows = rows.iter().flatten().copied().collect::<Vec<_>>();
    let d_rows = stream.clone_htod(&flat_rows)?;
    let mut d_pair_trace = stream.alloc_zeros::<i64>(16)?;
    let mut d_strongest = stream.clone_htod(&[-3_i64, 0, 0, 0, 0].repeat(4))?;
    let mut d_loss = stream.alloc_zeros::<u64>(2)?;
    let mut d_labels = stream.alloc_zeros::<u64>(2)?;
    let mut staged = stream.alloc_zeros::<i64>(engine.d_grads.len())?;

    let stride = u32::try_from(tape.stride)?;
    let max = u32::try_from(engine.max_seq_len)?;
    let dim = u32::try_from(engine.cfg.dim)?;
    let stages = dim.trailing_zeros();
    let layers = u32::try_from(engine.cfg.layers)?;
    let branches = u32::try_from(engine.cfg.ffn_branches)?;
    let subkeys = u32::try_from(engine.cfg.pkm_sub_keys)?;
    let key_dim = u32::try_from(engine.cfg.pkm_key_dim)?;
    let (loss_code, loss_parameter) = engine.cfg.loss_kind.code();
    let loss_code = u32::from(loss_code);
    let learn_pkm = 1_u32;
    let pair_count = 2_u32;

    let mut args = stream.launch_builder(kernel);
    args.arg(&engine.d_weights);
    args.arg(&engine.d_vocab_perm);
    args.arg(&d_tokens);
    args.arg(&d_mask);
    args.arg(&d_lens);
    args.arg(&stride);
    args.arg(&dim);
    args.arg(&stages);
    args.arg(&layers);
    args.arg(&branches);
    args.arg(&subkeys);
    args.arg(&key_dim);
    args.arg(&loss_code);
    args.arg(&loss_parameter);
    args.arg(&learn_pkm);
    args.arg(&mut engine.d_act_ws);
    args.arg(&mut engine.d_carry_ws);
    args.arg(&mut engine.d_shift_ws);
    args.arg(&max);
    args.arg(&mut staged);
    args.arg(&mut d_loss);
    args.arg(&mut d_labels);
    args.arg(&d_openings);
    args.arg(&d_eligibility);
    args.arg(&MARGIN);
    args.arg(&RIVAL_GAIN);
    args.arg(&RIVAL_GAIN);
    args.arg(&mut d_strongest);
    args.arg(&d_rows);
    args.arg(&pair_count);
    args.arg(&epoch);
    args.arg(&margin);
    args.arg(&gain);
    args.arg(&mut d_pair_trace);
    // SAFETY: The source-pinned ABI uses these typed device buffers with the
    // checked two-row dimensions. They live through the synchronous readback.
    #[allow(unsafe_code)]
    unsafe {
        args.launch(LaunchConfig {
            grid_dim: (2, 1, 1),
            block_dim: (dim.min(256), 1, 1),
            shared_mem_bytes: 0,
        })?;
    }
    let losses = stream.clone_dtoh(&d_loss)?;
    let labels = stream.clone_dtoh(&d_labels)?;
    let trace = stream.clone_dtoh(&d_pair_trace)?;
    let evidence = Evidence {
        exposure: (
            losses.into_iter().map(u128::from).sum(),
            labels.iter().sum(),
        ),
        strongest: stream.clone_dtoh(&d_strongest)?,
        pair: [trace[..8].try_into()?, trace[8..].try_into()?],
    };
    Ok(Attempt {
        engine,
        evidence,
        rows: *rows,
        margin,
        gain,
        staged,
    })
}

impl<'engine> Attempt<'engine> {
    pub(crate) fn evidence(&self) -> &Evidence {
        &self.evidence
    }

    pub(crate) fn validate(
        self,
        expected: &PairRows,
        exposure: (u128, u64),
        prior_trace: &[i64],
        margin: i32,
        gain: i32,
        clips: [i64; 2],
    ) -> Result<Verified<'engine>> {
        let delta = expected.iter().map(|r| r[6] - r[7]).sum::<i64>();
        let derivative = if delta < i64::from(margin) {
            i64::from(gain)
        } else {
            0
        };
        ensure(
            self.rows == *expected
                && self.margin == margin
                && self.gain == gain
                && self.evidence.exposure == exposure
                && self.evidence.strongest == prior_trace
                && self.evidence.pair.iter().zip(expected).zip(clips).all(
                    |((actual, row), clipped)| {
                        actual[..6] == [1, 1, row[6], row[7], delta, derivative]
                            && actual[6] == clipped
                            && actual[7] == row[2]
                    },
                ),
            "pair witness refused before AdamW; staged gradients discarded",
        )?;
        Ok(Verified {
            engine: self.engine,
            evidence: self.evidence,
            staged: self.staged,
        })
    }
}

impl Verified<'_> {
    pub(crate) fn evidence(&self) -> &Evidence {
        &self.evidence
    }

    pub(crate) fn gradients(&self) -> Result<Vec<i64>> {
        Ok(self.engine.stream.clone_dtoh(&self.staged)?)
    }

    pub(crate) fn forward_workspace(&self) -> Result<Vec<i32>> {
        Ok(self.engine.stream.clone_dtoh(&self.engine.d_act_ws)?)
    }

    pub(crate) fn apply(self) -> Result<()> {
        self.engine.d_grads = self.staged;
        self.engine
            .apply_adamw_step(STEP, 512, 19, 16, true, true)?;
        Ok(())
    }
}
