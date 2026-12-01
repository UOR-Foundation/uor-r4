//! Physical opening-loss witness over the pinned V4 CUDA engine.

#[allow(dead_code)]
mod upstream {
    include!(concat!(env!("OUT_DIR"), "/cuda_backend.rs"));
}
pub use upstream::{FlatV4AdamWBuffers, gpu};

use cudarc::driver::{LaunchConfig, Ptx, PushKernelArg, sys::CUevent_flags};
use gpu::CudaV4ButterflyEngine;
use serde_json::{Value, json};
use uor_r4_native_vector::butterfly_rotor::{ACT_CLAMP, HIER_COARSE, HIER_VOCAB, LossKind};
use uor_r4_native_vector::butterfly_rotor_v4::{
    ButterflyV4AdamState, ButterflyV4Config, ButterflyV4Grad, ButterflyV4Model,
    ButterflyV4Prepared, ButterflyV4StepOutput,
};

const H: usize = HIER_COARSE;
const MARGIN: i64 = 256;
const GAIN: i32 = 32768;
const BOS_SLOT: usize = 3 * H + 2;

#[derive(Debug, serde::Serialize)]
pub struct PairWork {
    pub own_partner_gaps_q15: [i32; 2],
    pub weaker_lane: usize,
    pub distinguishing_head: &'static str,
    pub staged_forward_ids: u64,
    pub staged_score_words: u64,
    pub staged_gap_score_reads: u64,
    pub shadow_state_bytes: usize,
    pub kernel_launches: u64,
    pub staged_forward_ns: u64,
}

impl CudaV4ButterflyEngine {
    pub fn accumulate_paired_batch(
        &mut self,
        tokens: &[u16],
        mask: &[u8],
        lengths: &[u32],
        stride: usize,
        reset_on_bos: bool,
        eos_shift: u32,
    ) -> Result<((u128, u64), PairWork), String> {
        self.accumulate_paired(
            tokens,
            mask,
            lengths,
            stride,
            reset_on_bos,
            eos_shift,
            false,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn accumulate_paired(
        &mut self,
        tokens: &[u16],
        mask: &[u8],
        lengths: &[u32],
        stride: usize,
        reset_on_bos: bool,
        eos_shift: u32,
        verify_stage_isolation: bool,
    ) -> Result<((u128, u64), PairWork), String> {
        let stride_u32 = u32::try_from(stride).map_err(error)?;
        check(
            lengths.len() == 2
                && self.max_batch >= 2
                && eos_shift == 0
                && stride.checked_mul(2) == Some(tokens.len())
                && mask.len() == tokens.len(),
            "paired batch requires exactly two rows and zero EOS scaling",
        )?;
        let mut targets = [0; 2];
        for (lane, &len) in lengths.iter().enumerate() {
            let len = len as usize;
            check(
                (2..=stride).contains(&len) && len - 1 <= self.max_seq_len,
                "paired batch length exceeds stride or activation workspace",
            )?;
            let offset = lane * stride;
            let end = offset + len;
            targets[lane] = tokens[end - 1];
            check(
                targets[lane] != 0
                    && tokens[offset..end]
                        .iter()
                        .all(|&token| usize::from(token) < HIER_VOCAB)
                    && mask[offset..end - 1].iter().all(|&value| value == 0)
                    && mask[end - 1] == 2
                    && mask[end..offset + stride].iter().all(|&value| value == 0),
                "paired batch requires one eligible opening target at each tail",
            )?;
        }
        check(targets[0] != targets[1], "paired labels must differ")?;

        let stream = &self.stream;
        let d_tokens = stream.clone_htod(tokens).map_err(error)?;
        let d_mask = stream.clone_htod(mask).map_err(error)?;
        let d_lengths = stream.clone_htod(lengths).map_err(error)?;
        let mut d_gaps = stream.alloc_zeros::<i32>(3).map_err(error)?;
        let mut d_loss = stream.alloc_zeros::<u64>(2).map_err(error)?;
        let mut d_sup = stream.alloc_zeros::<u64>(2).map_err(error)?;
        let mut shadow_carry = stream.clone_dtod(&self.d_carry_state).map_err(error)?;
        let mut shadow_shift = stream.clone_dtod(&self.d_shift_state).map_err(error)?;

        let dim = self.cfg.dim as u32;
        let stages = dim.trailing_zeros();
        let layers = self.cfg.layers as u32;
        let reglu_branches = self.cfg.reglu_branches as u32;
        let pkm_heads = self.cfg.pkm_heads as u32;
        let sub_keys = self.cfg.pkm_sub_keys as u32;
        let pkm_head_dim = self.cfg.pkm_head_dim() as u32;
        let pkm_key_dim = self.cfg.pkm_key_dim() as u32;
        let (loss_code, loss_param) = self.cfg.loss_kind.code();
        let loss_code = u32::from(loss_code);
        let reset = u32::from(reset_on_bos);
        let max_seq = u32::try_from(self.max_seq_len).map_err(error)?;
        let cfg = LaunchConfig {
            grid_dim: (2, 1, 1),
            block_dim: (dim.min(256), 1, 1),
            shared_mem_bytes: 0,
        };
        let shadow_state_bytes = (shadow_carry.len() + shadow_shift.len()) * size_of::<i32>();
        let before_stage = if verify_stage_isolation {
            Some((self.download_carry_and_shift()?, self.download_grads()?))
        } else {
            None
        };
        let timing = Some(CUevent_flags::CU_EVENT_DEFAULT);
        let staged_start = stream.record_event(timing).map_err(error)?;
        let staged_end = self.ctx.new_event(timing).map_err(error)?;
        // Stream ordering makes the staged gaps visible to both backward
        // blocks. The stage runs from cloned state with the same weights.
        for phase in [1u32, 2] {
            let (carry, shift) = if phase == 1 {
                (&mut shadow_carry, &mut shadow_shift)
            } else {
                (&mut self.d_carry_state, &mut self.d_shift_state)
            };
            let mut launch = stream.launch_builder(&self.fn_fwd_bwd);
            launch
                .arg(&self.d_weights)
                .arg(&self.d_vocab_perm)
                .arg(&d_tokens)
                .arg(&d_mask)
                .arg(&d_lengths)
                .arg(&stride_u32)
                .arg(&dim)
                .arg(&stages)
                .arg(&layers)
                .arg(&reglu_branches)
                .arg(&pkm_heads)
                .arg(&sub_keys)
                .arg(&pkm_head_dim)
                .arg(&pkm_key_dim)
                .arg(&loss_code)
                .arg(&loss_param)
                .arg(&reset)
                .arg(&eos_shift)
                .arg(&mut self.d_act_ws)
                .arg(carry)
                .arg(shift)
                .arg(&mut self.d_dh_carry_ws)
                .arg(&mut self.d_dshift_ws)
                .arg(&max_seq)
                .arg(&mut self.d_grads)
                .arg(&mut d_loss)
                .arg(&mut d_sup)
                .arg(&phase)
                .arg(&mut d_gaps);
            // Buffers use the pinned engine dimensions and the launch ABI
            // matches the same generated kernel used by ordinary batches.
            unsafe { launch.launch(cfg) }.map_err(error)?;
            if phase == 1 {
                staged_end.record(stream).map_err(error)?;
                if let Some((state, grads)) = &before_stage {
                    check(
                        &self.download_carry_and_shift()? == state
                            && &self.download_grads()? == grads,
                        "staging changed live carry, shift or gradients before backward",
                    )?;
                }
            }
        }
        let gaps = stream.clone_dtoh(&d_gaps).map_err(error)?;
        let losses = stream.clone_dtoh(&d_loss).map_err(error)?;
        let support = stream.clone_dtoh(&d_sup).map_err(error)?;
        // Event timing spans the staged kernel, after the state clones. The
        // driver reports milliseconds as a diagnostic floating-point value.
        let staged_forward_ns = (f64::from(staged_start.elapsed_ms(&staged_end).map_err(error)?)
            * 1_000_000.0)
            .round() as u64;
        check(
            support == [1, 1],
            "paired supervision did not reach both tails",
        )?;
        Ok((
            (losses.iter().map(|&value| u128::from(value)).sum(), 2),
            PairWork {
                own_partner_gaps_q15: [gaps[0], gaps[1]],
                weaker_lane: usize::from(gaps[0] > gaps[1]),
                distinguishing_head: if gaps[2] == 0 { "coarse" } else { "fine" },
                staged_forward_ids: lengths.iter().map(|&len| u64::from(len - 1)).sum(),
                staged_score_words: (2 * H) as u64,
                staged_gap_score_reads: 4,
                shadow_state_bytes,
                kernel_launches: 2,
                staged_forward_ns,
            },
        ))
    }
}

fn error(value: impl std::fmt::Display) -> String {
    value.to_string()
}

fn check(condition: bool, message: impl Into<String>) -> Result<(), String> {
    if condition {
        Ok(())
    } else {
        Err(message.into())
    }
}

struct Case {
    name: &'static str,
    args: [u32; 4],
    scores: [i32; H],
    rival: usize,
    loss: u64,
    gradient: [i32; H],
}

impl Case {
    fn new(name: &'static str, mask: u32, slot: usize, fine: bool) -> Self {
        Self {
            name,
            args: [mask, slot as u32, BOS_SLOT as u32, u32::from(fine)],
            scores: [0; H],
            rival: H,
            loss: 0,
            gradient: [0; H],
        }
    }
}

fn head_cases() -> Vec<Case> {
    let mut coarse = Case::new("coarse_third_rival_tie", 2, 3 * H + 7, false);
    coarse.scores.fill(-500);
    coarse.scores[3] = -200;
    coarse.scores[4] = -90; // The partner's group loses to a third group.
    coarse.scores[5] = -40;
    coarse.scores[6] = -40;
    coarse.rival = 5;
    coarse.loss = 416;
    coarse.gradient[3] = -GAIN;
    coarse.gradient[5] = GAIN;

    let mut fine = Case::new("fine_bos_at_permuted_slot", 2, 3 * H + 7, true);
    fine.scores[2] = 20_000;
    fine.scores[6] = 100;
    fine.scores[7] = 100; // Native tie goes to the earlier admissible slot.
    fine.scores[8] = 100;
    fine.rival = 6;
    fine.loss = 256;
    fine.gradient[7] = -GAIN;
    fine.gradient[6] = GAIN;

    let mut other_cell = Case::new("fine_same_index_as_bos_in_other_cell", 2, 4 * H + 9, true);
    other_cell.scores[2] = 400;
    other_cell.scores[9] = 600; // Already ahead, but by less than the margin.
    other_cell.rival = 2;
    other_cell.loss = 56;
    other_cell.gradient[9] = -GAIN;
    other_cell.gradient[2] = GAIN;

    let mut exact_margin = Case::new("zero_hinge_at_margin", 2, 3 * H + 7, true);
    exact_margin.scores[2] = 32_000;
    exact_margin.scores[7] = 256;
    exact_margin.rival = 0;

    let mut inactive = Case::new("inactive_beyond_margin", 2, 4 * H + 9, false);
    inactive.scores[4] = 257;
    inactive.rival = 0;

    let mut masked = Case::new("mask_zero_skips_active_candidate", 0, 3 * H + 7, true);
    masked.scores[7] = -400;

    let mut stock = Case::new("mask_one_preserves_hb64", 1, 3 * H + 7, false);
    stock.scores[3] = 32512;
    stock.scores[5] = 64;
    stock.gradient[3] = -16384;
    stock.gradient[5] = 64;
    stock.loss = 64;

    vec![
        coarse,
        fine,
        other_cell,
        exact_margin,
        inactive,
        masked,
        stock,
    ]
}

fn check_head_cases(engine: &CudaV4ButterflyEngine) -> Result<Vec<Value>, String> {
    let cases = head_cases();
    let scores: Vec<_> = cases.iter().flat_map(|case| case.scores).collect();
    let args: Vec<_> = cases.iter().flat_map(|case| case.args).collect();
    let module = engine
        .ctx
        .load_module(Ptx::from_binary(gpu::INT_V4_CUBIN_BYTES.to_vec()))
        .map_err(error)?;
    let function = module
        .load_function("bfy_v4_opening_witness")
        .map_err(error)?;
    let stream = &engine.stream;
    let d_scores = stream.clone_htod(&scores).map_err(error)?;
    let d_args = stream.clone_htod(&args).map_err(error)?;
    let mut d_witness = stream
        .alloc_zeros::<i32>((H + 1) * cases.len())
        .map_err(error)?;
    let mut d_loss = stream.alloc_zeros::<u64>(cases.len()).map_err(error)?;
    let mut launch = stream.launch_builder(&function);
    launch
        .arg(&d_scores)
        .arg(&d_args)
        .arg(&mut d_witness)
        .arg(&mut d_loss);
    // One thread per case. The kernel writes exactly H gradient words and
    // one rival and loss for each block into the buffers allocated above.
    unsafe {
        launch.launch(LaunchConfig {
            grid_dim: (cases.len() as u32, 1, 1),
            block_dim: (1, 1, 1),
            shared_mem_bytes: 0,
        })
    }
    .map_err(error)?;
    let witness = stream.clone_dtoh(&d_witness).map_err(error)?;
    let losses = stream.clone_dtoh(&d_loss).map_err(error)?;

    let mut report = Vec::with_capacity(cases.len());
    for (i, case) in cases.iter().enumerate() {
        let gradient = &witness[i * H..(i + 1) * H];
        let rival = witness[cases.len() * H + i] as usize;
        check(
            gradient == case.gradient && rival == case.rival && losses[i] == case.loss,
            format!(
                "physical {}: loss {}, rival {rival}, gradient {gradient:?}",
                case.name, losses[i]
            ),
        )?;
        let slot = case.args[1] as usize;
        let head = if case.args[3] == 0 { "coarse" } else { "fine" };
        report.push(json!({
            "case": case.name, "mask": case.args[0], "head": head,
            "target_slot": slot, "bos_slot": case.args[2],
            "target_row": if head == "coarse" { slot / H } else { slot % H },
            "rival_row": (rival < H).then_some(rival),
            "scores_q15": case.scores.as_slice(), "loss_q15": losses[i],
            "signed_gradients_q15": gradient,
        }));
    }
    Ok(report)
}

fn check_contrast_cases(engine: &CudaV4ButterflyEngine) -> Result<Vec<Value>, String> {
    let cases = [
        // A and B choose distinct coarse rows. A has the lower own-partner
        // gap even though both histories lose to an eligible third row.
        (
            "coarse_weaker_a",
            [2, 3 * H + 7, 4 * H + 9, BOS_SLOT, 0],
            [-100, 50],
            [
                [(3, -32768), (4, 16384), (5, 16384)],
                [(4, -32768), (5, 32768), (0, 0)],
            ],
            [311, 276],
        ),
        (
            "coarse_weaker_b",
            [2, 3 * H + 7, 4 * H + 9, BOS_SLOT, 0],
            [50, -100],
            [
                [(3, -32768), (5, 32768), (0, 0)],
                [(4, -32768), (3, 16384), (5, 16384)],
            ],
            [276, 311],
        ),
        // The high BOS score inside this shared true cell is excluded. Equal
        // own-partner gaps choose A, and a tied third score chooses row 5.
        (
            "fine_shared_cell_tie",
            [2, 3 * H + 3, 3 * H + 4, BOS_SLOT, 1],
            [-100, -100],
            [
                [(3, -32768), (4, 16384), (5, 16384)],
                [(4, -32768), (5, 32768), (0, 0)],
            ],
            [303, 251],
        ),
        (
            "mask_zero",
            [0, 3 * H + 7, 4 * H + 9, BOS_SLOT, 0],
            [-100, 50],
            [[(0, 0); 3]; 2],
            [0, 0],
        ),
        (
            "partner_inactive",
            [2, 3 * H + 7, 4 * H + 9, BOS_SLOT, 0],
            [300, 301],
            [
                [(3, -16384), (5, 16384), (0, 0)],
                [(4, -32768), (5, 32768), (0, 0)],
            ],
            [113, 226],
        ),
        (
            "third_at_margin",
            [2, 3 * H + 7, 4 * H + 9, BOS_SLOT, 0],
            [-100, 50],
            [[(3, -16384), (4, 16384), (0, 0)], [(0, 0); 3]],
            [178, 0],
        ),
        (
            "partner_at_margin",
            [2, 3 * H + 7, 4 * H + 9, BOS_SLOT, 0],
            [256, 301],
            [
                [(3, -16384), (5, 16384), (0, 0)],
                [(4, -32768), (5, 32768), (0, 0)],
            ],
            [113, 226],
        ),
    ];
    let mut scores = vec![0i32; cases.len() * 2 * H];
    let mut specs = Vec::with_capacity(cases.len() * 5);
    let mut staged = Vec::<i32>::with_capacity(cases.len() * 2);
    for (i, (_, spec, gaps, _, _)) in cases.iter().enumerate() {
        specs.extend(spec.map(|value| value as u32));
        staged.extend(gaps);
        for (lane, &gap) in gaps.iter().enumerate() {
            let lane_scores = &mut scores[(2 * i + lane) * H..(2 * i + lane + 1) * H];
            lane_scores.fill(-500);
            lane_scores[2] = if spec[4] == 1 { 20_000 } else { -500 };
            lane_scores[3 + lane] = 0;
            lane_scores[4 - lane] = -gap;
            let third = match (i, lane) {
                (0 | 1, _) if gap == -100 => 10,
                (0 | 1, _) => 20,
                (2, 0) => -6,
                (2, 1) => -5,
                (4 | 6, _) => -30,
                (5, 0) => -256,
                (5, 1) => -257,
                _ => 0,
            };
            lane_scores[5] = third;
            lane_scores[6] = third;
        }
    }
    let module = engine
        .ctx
        .load_module(Ptx::from_binary(gpu::INT_V4_CUBIN_BYTES.to_vec()))
        .map_err(error)?;
    let function = module
        .load_function("bfy_v4_contrast_witness")
        .map_err(error)?;
    let stream = &engine.stream;
    let d_scores = stream.clone_htod(&scores).map_err(error)?;
    let d_specs = stream.clone_htod(&specs).map_err(error)?;
    let d_staged = stream.clone_htod(&staged).map_err(error)?;
    let mut d_gradients = stream.alloc_zeros::<i32>(scores.len()).map_err(error)?;
    let mut d_losses = stream.alloc_zeros::<u64>(cases.len() * 2).map_err(error)?;
    let mut d_weaker = stream.alloc_zeros::<u32>(cases.len()).map_err(error)?;
    let mut launch = stream.launch_builder(&function);
    launch
        .arg(&d_scores)
        .arg(&d_specs)
        .arg(&d_staged)
        .arg(&mut d_gradients)
        .arg(&mut d_losses)
        .arg(&mut d_weaker);
    // The witness uses one thread per case, covering exactly two lanes.
    unsafe {
        launch.launch(LaunchConfig {
            grid_dim: (cases.len() as u32, 1, 1),
            block_dim: (1, 1, 1),
            shared_mem_bytes: 0,
        })
    }
    .map_err(error)?;
    let gradients = stream.clone_dtoh(&d_gradients).map_err(error)?;
    let losses = stream.clone_dtoh(&d_losses).map_err(error)?;
    let weaker = stream.clone_dtoh(&d_weaker).map_err(error)?;
    let mut report = Vec::with_capacity(cases.len());
    for (i, (name, spec, gaps, expected, expected_losses)) in cases.into_iter().enumerate() {
        let range = 2 * i * H..(2 * i + 2) * H;
        let mut oracle = [0; 2 * H];
        for (lane, words) in expected.into_iter().enumerate() {
            for (row, value) in words {
                oracle[lane * H + row] = value;
            }
        }
        check(
            gradients[range.clone()] == oracle
                && losses[2 * i..2 * i + 2] == expected_losses
                && weaker[i] == u32::from(gaps[0] > gaps[1]),
            format!("physical contrast witness mismatch at {name}"),
        )?;
        report.push(json!({
            "case": name, "mask": spec[0], "target_slots": [spec[1], spec[2]],
            "bos_slot": spec[3], "head": if spec[4] == 0 { "coarse" } else { "fine" },
            "own_partner_gaps_q15": gaps, "weaker_lane": weaker[i],
            "scores_q15": scores[range.clone()].chunks_exact(H).collect::<Vec<_>>(),
            "signed_gradients_q15": gradients[range].chunks_exact(H).collect::<Vec<_>>(),
            "loss_q15": &losses[2 * i..2 * i + 2],
        }));
    }
    Ok(report)
}

pub(crate) const INPUTS: [u16; 2] = [11, 12];
pub(crate) const TARGETS: [u16; 2] = [21, 22];
pub(crate) const PRIOR: [[u16; 2]; 2] = [[31, 32], [33, 34]];
pub(crate) const DIRTY: u16 = 41;
pub(crate) const ROW: usize = 6;
const LR_Q8: i32 = 128;
const EPS: u64 = 1;
const TARGET_SLOTS: [usize; 2] = [3 * H + 7, 4 * H + 9];
const COARSE_RIVALS: [usize; 2] = [5, 6];
const FINE_RIVALS: [usize; 2] = [3 * H + 6, 4 * H + 8];

pub(crate) fn planted_model() -> Result<ButterflyV4Model, String> {
    let cfg = ButterflyV4Config {
        vocab: HIER_VOCAB,
        dim: 32,
        layers: 2,
        reglu_branches: 2,
        pkm_heads: 4,
        pkm_sub_keys: 4,
        loss_kind: LossKind::HuiBelkinRescaledSquare { pos_weight_k: 64 },
        seed: 4390,
    };
    let mut model = ButterflyV4Model::new(cfg).map_err(error)?;
    let mut perm: Vec<_> = (0..HIER_VOCAB as u16).collect();
    perm.swap(0, BOS_SLOT);
    for (target, slot) in TARGETS.into_iter().zip(TARGET_SLOTS) {
        perm.swap(usize::from(target), slot);
    }
    model.set_vocab_perm(perm).map_err(error)?;
    model.embeddings.fill(0);
    model.readout_emb.fill(0);
    model.coarse_centroids.fill(0);
    model.head_proj_coarse.diag_q12.fill(0);
    model.head_proj_fine.diag_q12.fill(0);
    for layer in &mut model.layers {
        layer.attn_b_in.shears.fill(0);
        layer.rotor_out.diag_q12.fill(0);
        layer.key_out.diag_q12.fill(0);
        layer.query_out.diag_q12.fill(0);
        layer.value_out.diag_q12.fill(512);
        layer.value_out.b_out.shears.fill(0);
        for projection in &mut layer.ffn_out {
            projection.diag_q12.fill(0);
        }
        layer.pkm.values.fill(0);
    }
    let mut write_feature = |token: u16, feature: usize, magnitude: i16| {
        let slot = usize::from(model.vocab_perm[usize::from(token)]);
        // The Walsh transform maps this signed pattern to a single coordinate.
        for d in 0..cfg.dim {
            let sign = if (d & feature).count_ones().is_multiple_of(2) {
                1
            } else {
                -1
            };
            model.embeddings[slot * cfg.dim + d] = sign * magnitude;
        }
    };
    write_feature(DIRTY, 4, 4096);
    for (side, input) in INPUTS.into_iter().enumerate() {
        write_feature(input, side, 16384);
        write_feature(PRIOR[side][0], side + 2, 4096);
        write_feature(PRIOR[side][1], side + 2, 8192);
        model.coarse_centroids[COARSE_RIVALS[side] * cfg.dim + side] = 65;
        model.coarse_centroids[COARSE_RIVALS[side] * cfg.dim + side + 2] = 1024;
        model.readout_emb[FINE_RIVALS[side] * cfg.dim + side] = 65;
        model.readout_emb[FINE_RIVALS[side] * cfg.dim + side + 2] = 1024;
    }
    model.readout_emb[BOS_SLOT * cfg.dim] = 32767;
    Ok(model)
}

fn reference_prefix(
    model: &ButterflyV4Model,
    prefix: &[u16],
) -> Result<
    (
        ButterflyV4StepOutput,
        uor_r4_native_vector::butterfly_rotor_v4::ButterflyV4Session,
    ),
    String,
> {
    let (&last, previous) = prefix.split_last().ok_or("empty finite prefix")?;
    let mut state = model.new_session();
    for &id in previous {
        if id == 0 {
            state.reset();
        }
        model.step(id, &mut state).map_err(error)?;
    }
    Ok((model.step(last, &mut state).map_err(error)?, state))
}

fn score(hidden: &[i32], weights: &[i16]) -> i32 {
    let shift = ButterflyV4Model::head_dot_shift(hidden.len());
    let sum: i64 = hidden
        .iter()
        .zip(weights)
        .map(|(&h, &w)| i64::from(h) * i64::from(w))
        .sum();
    (((sum + (1i64 << (shift - 1))) >> shift) as i32).clamp(-ACT_CLAMP, ACT_CLAMP)
}

fn planted_margin(
    model: &ButterflyV4Model,
    output: &ButterflyV4StepOutput,
    side: usize,
) -> [i32; 2] {
    let dim = model.cfg.dim;
    let row = |slot: usize| &model.readout_emb[slot * dim..(slot + 1) * dim];
    let fine = &output.hidden_fine_q15;
    [
        output.coarse_scores[TARGET_SLOTS[side] / H] - output.coarse_scores[COARSE_RIVALS[side]],
        score(fine, row(TARGET_SLOTS[side])) - score(fine, row(FINE_RIVALS[side])),
    ]
}

fn check_full_update(
    engine: &mut CudaV4ButterflyEngine,
    mut model: ButterflyV4Model,
) -> Result<Value, String> {
    let tokens = [
        DIRTY,
        0,
        PRIOR[0][0],
        PRIOR[0][1],
        INPUTS[0],
        TARGETS[0],
        DIRTY,
        0,
        PRIOR[1][0],
        PRIOR[1][1],
        INPUTS[1],
        TARGETS[1],
    ];
    let lengths = [ROW as u32; 2];
    let mut stock_mask = [0; 2 * ROW];
    let mut opening_mask = [0; 2 * ROW];
    for index in [ROW - 1, 2 * ROW - 1] {
        stock_mask[index] = 1;
        opening_mask[index] = 2;
    }
    let dims = model.cfg.dim;
    let mut adam = ButterflyV4AdamState::zeros(model.cfg);
    let base = FlatV4AdamWBuffers::pack(&model, &adam);
    engine.zero_grads()?;
    engine.reset_stream_states()?;
    check(
        engine.accumulate_batch(&tokens, &[0; 2 * ROW], &lengths, ROW, true, 0)? == (0, 0)
            && engine.download_grads()?.iter().all(|&x| x == 0),
        "mask-zero training wrote a gradient",
    )?;

    engine.reset_stream_states()?;
    let stock = engine.accumulate_batch(&tokens, &stock_mask, &lengths, ROW, true, 0)?;
    let mut stock_grad = ButterflyV4Grad::zeros(model.cfg);
    let mut stock_loss = 0u128;
    for row in tokens.chunks_exact(ROW) {
        let mut state = model.new_session();
        let (loss, count) = model
            .accumulate_sequence_grad_with_state(
                row,
                &stock_mask[..ROW],
                &mut state.carry,
                &mut state.shift_hist,
                true,
                0,
                &mut stock_grad,
            )
            .map_err(error)?;
        check(count == 1, "portable mask-one supervision miss")?;
        stock_loss += u128::from(loss);
    }
    check(
        stock == (stock_loss, 2)
            && engine.download_grads()? == FlatV4AdamWBuffers::pack_grad(&model, &stock_grad),
        "mask-one physical gradient differs from stock portable V4",
    )?;

    let mut expected_carry = Vec::new();
    let mut expected_shift = Vec::new();
    let mut expected = ButterflyV4Grad::zeros(model.cfg);
    let mut before = Vec::new();
    let mut expected_loss = 0u128;
    for (side, row) in tokens.chunks_exact(ROW).enumerate() {
        let (output, state) = reference_prefix(&model, &row[..ROW - 1])?;
        let (short_output, _) = reference_prefix(&model, &[0, INPUTS[side]])?;
        check(
            state.carry.iter().flatten().any(|&x| x != 0)
                && state.shift_hist.iter().flatten().any(|&x| x != 0)
                && output.hidden_coarse_q15 != short_output.hidden_coarse_q15,
            "real masked prior tokens failed to influence the planted opening state",
        )?;
        expected_carry.extend(state.carry.into_iter().flatten());
        expected_shift.extend(state.shift_hist.into_iter().flatten());
        let margins = planted_margin(&model, &output, side);
        check(
            output.hidden_coarse_q15.iter().enumerate().all(|(d, &h)| {
                if d == side || d == side + 2 {
                    h > 0
                } else {
                    h == 0
                }
            }) && output.hidden_coarse_q15 == output.hidden_fine_q15
                && margins.iter().all(|&margin| margin < 0)
                && TARGET_SLOTS
                    .iter()
                    .all(|&slot| output.coarse_scores[slot / H] == 0),
            "planted features or active rivals were lost",
        )?;
        let shift = ButterflyV4Model::head_dot_shift(dims);
        let third_gain = if side == 0 { GAIN / 2 } else { GAIN };
        for (field, h, rows) in [
            (
                &mut expected.g_coarse_centroids,
                &output.hidden_coarse_q15,
                [
                    (TARGET_SLOTS[side] / H, -GAIN),
                    (COARSE_RIVALS[side], third_gain),
                    (TARGET_SLOTS[1 - side] / H, GAIN - third_gain),
                ],
            ),
            (
                &mut expected.g_readout_emb,
                &output.hidden_fine_q15,
                [
                    (TARGET_SLOTS[side], -GAIN),
                    (FINE_RIVALS[side], GAIN),
                    (0, 0),
                ],
            ),
        ] {
            for (row, gradient) in rows {
                for (coordinate, &hidden) in h.iter().enumerate() {
                    field[row * dims + coordinate] +=
                        (i64::from(hidden) * i64::from(gradient) + (1i64 << (shift - 1))) >> shift;
                }
            }
        }
        let coarse_loss = MARGIN - i64::from(margins[0]);
        let fine_loss = MARGIN - i64::from(margins[1]);
        expected_loss += (fine_loss
            + if side == 0 {
                (coarse_loss + MARGIN) / 2
            } else {
                coarse_loss
            }) as u128;
        before.push(margins);
    }

    engine.zero_grads()?;
    engine.reset_stream_states()?;
    let ordinary_loss = engine.accumulate_batch(&tokens, &opening_mask, &lengths, ROW, true, 0)?;
    let ordinary_gradients = engine.download_grads()?;
    engine.zero_grads()?;
    engine.reset_stream_states()?;
    let (loss, work) =
        engine.accumulate_paired_batch(&tokens, &opening_mask, &lengths, ROW, true, 0)?;
    check(
        loss == (expected_loss, 2)
            && work.own_partner_gaps_q15 == [0, 0]
            && work.weaker_lane == 0
            && work.distinguishing_head == "coarse",
        format!("active physical loss/support {loss:?} expected ({expected_loss}, 2)"),
    )?;
    let actual = engine.download_grads()?;
    check(
        ordinary_loss.1 == 2 && actual != ordinary_gradients,
        "paired and ordinary opening backwards produced equal gradients",
    )?;
    let oracle = FlatV4AdamWBuffers::pack_grad(&model, &expected);
    let (carry, shift) = engine.download_carry_and_shift()?;
    check(
        carry == expected_carry && shift == expected_shift,
        "planted carry/history differs from portable V4",
    )?;
    for head in [1, 2] {
        // Untied readout embeddings and coarse centroids.
        let start = base.slices.offsets[head] as usize;
        let end = start + base.slices.lens[head] as usize;
        check(
            actual[start..end] == oracle[start..end],
            format!("signed physical gradient mismatch in head slice {head}"),
        )?;
    }

    let embedding_delta = |id: u16| {
        let slot = usize::from(model.vocab_perm[usize::from(id)]);
        actual[slot * dims..(slot + 1) * dims]
            .iter()
            .filter(|&&v| v != 0)
            .count()
    };
    let prior_embedding_words = PRIOR.map(|ids| ids.map(embedding_delta));
    check(
        prior_embedding_words.iter().flatten().all(|&n| n > 0)
            && embedding_delta(DIRTY) == 0
            && TARGETS.map(embedding_delta) == [0, 0],
        format!(
            "early transition or BOS gradient cut failed: prior {prior_embedding_words:?}, dirty {}, target {:?}",
            embedding_delta(DIRTY),
            TARGETS.map(embedding_delta)
        ),
    )?;

    let mut exchanged = tokens;
    exchanged.swap(ROW - 1, 2 * ROW - 1);
    engine.zero_grads()?;
    engine.reset_stream_states()?;
    check(
        engine
            .accumulate_paired_batch(&exchanged, &opening_mask, &lengths, ROW, true, 0)?
            .0
            .1
            == 2
            && engine.download_carry_and_shift()? == (carry.clone(), shift.clone())
            && engine.download_grads()? != actual,
        "target exchange touched causal state or failed to change the training gradient",
    )?;

    engine.reset_stream_states()?;
    check(
        engine.accumulate_batch(&tokens, &[0; 2 * ROW], &lengths, ROW, false, 0)? == (0, 0)
            && engine.download_carry_and_shift()? != (carry, shift),
        "dirty prelude failed to distinguish the explicit BOS reset",
    )?;

    engine.zero_grads()?;
    engine.reset_stream_states()?;
    check(
        engine
            .accumulate_paired_batch(&tokens, &opening_mask, &lengths, ROW, true, 0)?
            .0
            == loss
            && engine.download_grads()? == actual,
        "restaged opening gradient changed",
    )?;

    engine.apply_adamw_step(4390, LR_Q8, 0, EPS, true, true)?;
    engine.download_into(&mut model, &mut adam)?;
    model.step = model.step.checked_add(1).ok_or("finite step overflow")?;
    let changed = FlatV4AdamWBuffers::pack(&model, &adam);
    let moved = changed
        .weights
        .iter()
        .zip(&base.weights)
        .filter(|(a, b)| a != b)
        .count();
    let cold = ButterflyV4Model::from_bytes(&model.to_bytes()).map_err(error)?;
    check(
        cold == model && cold.step == 1 && cold.vocab_perm[0] as usize == BOS_SLOT,
        "physical artifact failed exact reload or changed permutation",
    )?;
    let prepared = ButterflyV4Prepared::from_model(&cold).map_err(error)?;
    let (_, physical) =
        engine.eval_records(&tokens, &stock_mask, &[0, ROW as u64], &lengths, true)?;
    let mut sides = Vec::new();
    for (side, row) in tokens.chunks_exact(ROW).enumerate() {
        let input = INPUTS[side];
        let (output, _) = reference_prefix(&cold, &row[..ROW - 1])?;
        let mut state = prepared.new_session();
        let mut prepared_id = 0;
        for &token in &row[1..ROW - 1] {
            prepared_id = prepared.step_greedy(token, &mut state).map_err(error)?;
        }
        check(
            output.greedy_token == prepared_id && prepared_id == physical[(side + 1) * ROW - 1],
            format!("side {side} cold prepared/physical writer mismatch"),
        )?;
        let after = planted_margin(&cold, &output, side);
        check(
            after.iter().zip(before[side]).all(|(&a, b)| a > b),
            format!(
                "side {side} did not improve both margins: {:?} -> {after:?}",
                before[side]
            ),
        )?;
        let mut movements = Vec::new();
        for (head, target, rival) in [
            (1, TARGET_SLOTS[side], FINE_RIVALS[side]),
            (2, TARGET_SLOTS[side] / H, COARSE_RIVALS[side]),
        ] {
            let start = base.slices.offsets[head] as usize;
            let target = start + target * dims + side;
            let rival = start + rival * dims + side;
            check(
                changed.weights[target] >= base.weights[target]
                    && changed.weights[rival] <= base.weights[rival]
                    && changed.adam_m[target] < 0
                    && changed.adam_m[rival] > 0
                    && changed.adam_v[target] > 0
                    && changed.adam_v[rival] > 0,
                format!("side {side} optimizer movement incorrect in head slice {head}"),
            )?;
            movements.push(json!({
                "head": if head == 1 { "fine" } else { "coarse" },
                "target_gradient": actual[target], "rival_gradient": actual[rival],
                "target_weights": [base.weights[target], changed.weights[target]],
                "rival_weights": [base.weights[rival], changed.weights[rival]],
                "target_moment": changed.adam_m[target], "rival_moment": changed.adam_m[rival],
            }));
        }
        sides.push(json!({"input_id": input, "target_id": TARGETS[side], "native_first_id": prepared_id,
            "coarse_fine_margin_before": before[side], "coarse_fine_margin_after": after, "movement": movements}));
    }
    Ok(
        json!({"supervised": loss.1, "loss_q15": loss.0, "step": cold.step, "changed_weights": moved,
        "paired_work": work, "ordinary_opening_gradient_differs": true,
        "full_head_gradient_match": true, "carry_shift_replay_match": true, "cold_writer_match": true,
        "masked_gradient_zero": true, "stock_gradient_match": true,
        "registered_optimizer": {"lr_q8": LR_Q8, "epsilon": EPS, "rounding_key": 4390},
        "prefix_causality": {"prior_embedding_gradient_words": prior_embedding_words, "dirty_embedding_gradient_words": 0,
            "supervised_tail_embedding_gradient_words": [0, 0], "dirty_prelude_changes_unreset_state": true,
            "exchanged_labels_preserve_carry_and_shift": true, "exchanged_labels_change_gradient": true}, "sides": sides}),
    )
}

fn check_same_cell_staging(mut model: ButterflyV4Model) -> Result<Value, String> {
    let cell = TARGET_SLOTS[0] / H;
    let slots = [TARGET_SLOTS[0], cell * H + 9];
    let mut permutation = model.vocab_perm.clone();
    let old_slot_owner = model.vocab_inv[slots[1]];
    permutation.swap(usize::from(TARGETS[1]), usize::from(old_slot_owner));
    model.set_vocab_perm(permutation).map_err(error)?;

    let dim = model.cfg.dim;
    // On each lane, the other label is positive and the own label is
    // exactly zero. Lane B sees the larger competing-label score.
    model.readout_emb[slots[1] * dim] = 1024;
    model.readout_emb[slots[0] * dim + 1] = 4096;
    // Plant third evidence within the shared cell along both causal paths.
    let third = cell * H + 8;
    for d in [0, 1, 2, 3] {
        model.readout_emb[third * dim + d] = 1024;
    }
    let tokens = [
        DIRTY,
        0,
        PRIOR[0][0],
        PRIOR[0][1],
        INPUTS[0],
        TARGETS[0],
        DIRTY,
        0,
        PRIOR[1][0],
        PRIOR[1][1],
        INPUTS[1],
        TARGETS[1],
    ];
    let mut mask = [0; 2 * ROW];
    mask[ROW - 1] = 2;
    mask[2 * ROW - 1] = 2;
    let lengths = [ROW as u32; 2];
    let (a, state_a) = reference_prefix(&model, &tokens[..ROW - 1])?;
    let (b, state_b) = reference_prefix(&model, &tokens[ROW..2 * ROW - 1])?;
    let outputs = [a, b];
    let mut expected_fine = vec![0i64; model.readout_emb.len()];
    let mut gaps = [0; 2];
    let shift = ButterflyV4Model::head_dot_shift(dim);
    for (lane, output) in outputs.iter().enumerate() {
        let hidden = &output.hidden_fine_q15;
        let score_at = |slot| score(hidden, &model.readout_emb[slot * dim..(slot + 1) * dim]);
        let own = score_at(slots[lane]);
        let rival = score_at(third);
        gaps[lane] = own - score_at(slots[1 - lane]);
        check(
            rival > own && gaps[lane] < 0,
            "same-cell witness lacks active rivals",
        )?;
        let rival_gradient = if lane == 0 { GAIN } else { GAIN / 2 };
        for (row, gradient) in [
            (slots[lane], -GAIN),
            (third, rival_gradient),
            (slots[1 - lane], GAIN - rival_gradient),
        ] {
            for (d, &h) in hidden.iter().enumerate() {
                expected_fine[row * dim + d] +=
                    (i64::from(gradient) * i64::from(h) + (1i64 << (shift - 1))) >> shift;
            }
        }
    }
    check(
        gaps[1] < gaps[0],
        "same-cell witness did not plant the weaker lane B",
    )?;
    let adam = ButterflyV4AdamState::zeros(model.cfg);
    let mut engine = CudaV4ButterflyEngine::new(&model, &adam, 2, ROW - 1)?;
    let (_, work) = engine.accumulate_paired_batch(&tokens, &mask, &lengths, ROW, true, 0)?;
    let gradients = engine.download_grads()?;
    let fine_offset = engine.slices.offsets[1] as usize;
    check(
        work.distinguishing_head == "fine"
            && work.weaker_lane == 1
            && work.own_partner_gaps_q15 == gaps
            && gradients[fine_offset..fine_offset + expected_fine.len()] == expected_fine,
        "same-cell physical staging or signed fine gradient disagrees with oracle",
    )?;
    let (carry, shift) = engine.download_carry_and_shift()?;
    let expected_carry: Vec<_> = state_a
        .carry
        .into_iter()
        .chain(state_b.carry)
        .flatten()
        .collect();
    let expected_shift: Vec<_> = state_a
        .shift_hist
        .into_iter()
        .chain(state_b.shift_hist)
        .flatten()
        .collect();
    check(
        carry == expected_carry && shift == expected_shift,
        "same-cell staging changed carry or shift boundary",
    )?;
    Ok(json!({
        "paired_work": work, "target_slots": slots, "third_slot": third,
        "full_fine_gradient_match": true, "carry_shift_replay_match": true
    }))
}

fn check_warm_stage_isolation(engine: &mut CudaV4ButterflyEngine) -> Result<Value, String> {
    let tokens = [
        DIRTY,
        PRIOR[0][0],
        PRIOR[0][1],
        INPUTS[0],
        TARGETS[0],
        DIRTY,
        PRIOR[1][0],
        PRIOR[1][1],
        INPUTS[1],
        TARGETS[1],
    ];
    let lengths = [5u32; 2];
    let warm_mask = [0; 10];
    let opening_mask = [0, 0, 0, 0, 2, 0, 0, 0, 0, 2];
    engine.zero_grads()?;
    engine.reset_stream_states()?;
    engine.accumulate_batch(&tokens, &warm_mask, &lengths, 5, false, 0)?;
    // Seed nonzero gradients as well, so staging cannot silently clear them.
    engine.accumulate_batch(&tokens, &opening_mask, &lengths, 5, false, 0)?;
    let warm = engine.download_carry_and_shift()?;
    check(
        warm.0.iter().any(|&v| v != 0) && warm.1.iter().any(|&v| v != 0),
        "stage isolation fixture requires nonzero carry and shift",
    )?;
    check(
        engine.download_grads()?.iter().any(|&v| v != 0),
        "stage isolation fixture requires nonzero accumulated gradients",
    )?;
    let ((_, support), work) =
        engine.accumulate_paired(&tokens, &opening_mask, &lengths, 5, false, 0, true)?;
    check(
        support == 2,
        "stage isolation fixture did not backpropagate both tails",
    )?;
    Ok(json!({
        "carry_unchanged_immediately_after_staging": true,
        "shift_unchanged_immediately_after_staging": true,
        "gradients_unchanged_immediately_after_staging": true,
        "nonzero_starting_carry_shift_and_gradients": true,
        "reset_on_bos": false,
        "paired_work": work
    }))
}

pub fn finite() -> Result<Value, String> {
    let model = planted_model()?;
    let adam = ButterflyV4AdamState::zeros(model.cfg);
    let mut engine = CudaV4ButterflyEngine::new(&model, &adam, 2, ROW - 1)?;
    let cases = check_head_cases(&engine)?;
    let contrast = check_contrast_cases(&engine)?;
    let same_cell = check_same_cell_staging(model.clone())?;
    let stage_isolation = check_warm_stage_isolation(&mut engine)?;
    let update = check_full_update(&mut engine, model)?;
    Ok(
        json!({"schema": "uor-r4.4391-physical-finite/1", "margin_q15": MARGIN,
        "gain_q15": GAIN, "head_cases": cases, "contrast_head_cases": contrast,
        "same_cell_staging": same_cell, "warm_stage_isolation": stage_isolation,
        "optimizer_and_replay": update}),
    )
}
