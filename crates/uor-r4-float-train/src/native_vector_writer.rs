//! One learned vector table for token input, addressed output and carried tokens.
//! Model arithmetic is CUDA-only. Product addresses are identity metadata, not
//! a semantic distance inferred from token numbers. Geometry scores displacement
//! in learned vectors; fixed SpiralCore atlas ports admit a bounded candidate set.
use crate::{invalid, sha256_bytes, Result};
#[cfg(test)]
#[cfg(feature = "cuda")]
use candle_core::IndexOp;
use candle_core::{DType, Tensor, TensorId};
use serde::{Deserialize, Serialize};

pub const SCHEMA: &str = "uor-r4.shared-native-vector-writer/1";
pub const CELLS: usize = 256;
pub const MAX_PER_CELL: usize = 32;
pub const DEFAULT_KEPT_CELLS: usize = 8;
/// Includes the pinned rung0 batch16 * context384 = 6144 positions.
/// Candidate cells and tokens per cell retain their independent bounds.
/// The most rows one writer call accepts. The candidate inventory is scored in column chunks, so
/// this bound is the query's, not the inventory's (codex-55).
pub const MAX_QUERY_ROWS: usize = 65_536;
// At most 1 GiB for each materialized F32 candidate-vector intermediate.
// Retained forward/backward graphs require a separately admitted GPU budget.
pub const MAX_CANDIDATE_VECTOR_ELEMENTS: usize = 256 * 1024 * 1024;
const ABSENT_SCORE: f32 = -1.0e30;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WriterSpec {
    pub vocabulary: usize,
    pub width: usize,
    pub kept_cells: usize,
}
impl WriterSpec {
    pub fn validate(&self) -> Result<()> {
        if !(CELLS..=CELLS * MAX_PER_CELL).contains(&self.vocabulary)
            || self.width == 0
            || !self.width.is_multiple_of(8)
            || self.width > 1024
            // Up to every cell: keeping all of them is the exact full-vocabulary readout, which the
            // budget curve needs as its endpoint.
            || !(1..=CELLS).contains(&self.kept_cells)
        {
            return Err(invalid("native vector writer needs 256..8192 identities, whole 8D blocks <=1024, and 1..16 product cells"));
        }
        Ok(())
    }
    pub fn binding(&self) -> Result<serde_json::Value> {
        self.validate()?;
        let plan = crate::spiralcore_fbs::ProjectionPlan::new(8, 8)?;
        Ok(serde_json::json!({"schema":SCHEMA, "spec":self,
            "source_sha256":sha256_bytes(include_bytes!("native_vector_writer.rs")),
            "geometry":plan.fingerprint,
            "identity_partition":"token-id-modulo-256; quotient is collision slot",
            "query_ports":"first-and-last-whole-8D-block; alias at width8",
            "score":"negative-mean-L1-displacement; raw",
            "address_credit":"target-cell-versus-admitted-cell-margin; surrogate"}))
    }
}

thread_local! {
    /// Score the writer's cells by the whole carrier against their centroids (`--writer-address
    /// centroids`, codex-52) instead of two 8D ports against the 16 orbit roots. Off by default, so
    /// every existing call keeps the port address.
    static WRITER_CENTROIDS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Choose the writer's cell address for this process.
pub fn set_writer_centroids(on: bool) {
    WRITER_CENTROIDS.with(|cell| cell.set(on));
}

/// How the table's cells are partitioned, i.e. which 512 of the vocabulary's vectors the readout
/// will consider.
///
/// `Identity` is the historical partition: cell = token id mod 256, so a cell holds 32 tokens chosen
/// by their identity, not their geometry. `Geometric` re-partitions by k-means on the same L1
/// displacement the readout scores with, so a cell holds its angular neighbours. `All` skips the cell
/// stage and scores the whole vocabulary, which is the exact reference the other two approximate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cells {
    Identity,
    Geometric,
    /// The hypercube index: a cell is the sign pattern of the first eight lanes (the octonion code,
    /// 2^8 = 256 cells), addressed by Hamming distance. No centroids, no clustering, no capacity
    /// solver -- a token over a cell's capacity moves to a cell one bit away.
    Orthant,
    All,
}

static READOUT_KEEP: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// The number of cells the reader visits, shared by the model's head and the panel's writer. Zero
/// means "the spec's own count": before this the eval built its `WriterSpec` from a constant, so
/// `--kept-cells` changed the trained head and never the reader being measured.
pub fn set_readout_keep(cells: usize) {
    READOUT_KEEP.store(cells, std::sync::atomic::Ordering::Relaxed);
}

pub fn readout_keep(default: usize) -> usize {
    match READOUT_KEEP.load(std::sync::atomic::Ordering::Relaxed) {
        0 => default,
        n => n,
    }
}

/// The reader's cell partition, for the startup contract line.
pub fn writer_cells_name() -> &'static str {
    match writer_cells() {
        Cells::Identity => "identity",
        Cells::Geometric => "geometric",
        Cells::Orthant => "orthant",
        Cells::All => "all",
    }
}

/// The reader's score, for the startup contract line.
pub fn writer_score_name() -> &'static str {
    if writer_kernel().is_some() { "kernel" } else { "l1" }
}

pub fn writer_score_degree() -> usize {
    writer_kernel().unwrap_or(0)
}

thread_local! {
    /// 0 = the historical negative mean L1 displacement; 1 = the mixer's zonal kernel on the dot
    /// product. One flag switches addressing, candidate scoring and the margin together, so a run
    /// cannot end up half in one metric.
    static WRITER_SCORE: std::cell::Cell<u8> = const { std::cell::Cell::new(0) };
    pub(crate) static WRITER_DEGREE: std::cell::Cell<usize> = const { std::cell::Cell::new(4) };
    static WRITER_CELLS: std::cell::Cell<u8> = const { std::cell::Cell::new(0) };
    /// Evaluation does not need a graph through the table, and retaining one is not free: the
    /// candidate score is built in column chunks, so a full-vocabulary eval keeps 205 chunks of
    /// intermediates alive for a backward pass that never comes. That is what took the exact
    /// reference over 32 GB (13 chunks fit, 205 did not).
    static WRITER_DETACHED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// Reader-only budget override. The panel's `WriterSpec` is built from a constant, so
    /// `--kept-cells` never reached the readout being measured; this reaches it without touching the
    /// model's head or the serialized spec.
    static WRITER_KEEP: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    /// How many of a cell's own members address it (0 = the centroid).
    static WRITER_PROBES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    /// The geometric partition, built once per table: k-means is a host pass and must not run on
    /// every writer construction (the writer is built per forward).
    static GEOMETRIC_IDS: std::cell::RefCell<Option<(u64, u8, Vec<u32>, Vec<u8>)>> =
        const { std::cell::RefCell::new(None) };
    /// The partition is rebuilt whenever this changes. Keying on the table's TensorId was wrong: an
    /// in-place optimiser step does not change it, so the k-means ran once on the initial table and
    /// every later eval addressed with a partition the trained table no longer matched.
    static WRITER_GENERATION: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// Choose the readout partition for this process.
pub fn set_writer_cells(mode: Cells) {
    let code = match mode {
        Cells::Identity => 0,
        Cells::Geometric => 1,
        Cells::Orthant => 3,
        Cells::All => 2,
    };
    WRITER_CELLS.with(|cell| cell.set(code));
}

/// Choose the score function. `kernel` uses the same zonal kernel, degree bank and recurrence as the
/// time mixer (`sh_mix::zonal_normalised`), so both sides of the model rank by one piece of geometry.
pub fn set_writer_score(kernel: bool, degree: usize) {
    WRITER_SCORE.with(|cell| cell.set(u8::from(kernel)));
    WRITER_DEGREE.with(|cell| cell.set(degree.clamp(1, 12)));
}

fn writer_kernel() -> Option<usize> {
    if WRITER_SCORE.with(std::cell::Cell::get) == 1 {
        Some(WRITER_DEGREE.with(std::cell::Cell::get))
    } else {
        None
    }
}

/// The kernel's per-degree weights and gains, as f32 constants for the tensor path.
fn kernel_weights(dimension: usize, degree: usize) -> Vec<f32> {
    let d = dimension as f64;
    let alpha = (d - 2.0) / 2.0;
    (0..=degree)
        .map(|l| {
            let at_one = uor_r4_core::sh_mix::gegenbauer(l, alpha, 1.0);
            let weight = (2.0 * l as f64 + d - 2.0) / (d - 2.0);
            // The mixer's own bank, so both sides weight degree l identically.
            let gain = 1.0 / (l as f64 + 1.0);
            (gain * weight / at_one) as f32
        })
        .collect()
}

/// `sum_l g_l w_l C_l^{(d-2)/2}(dot) / C_l(1)` on a dots tensor, by the tensor recurrence.
fn kernel_from_dots(dots: &Tensor, dimension: usize, degree: usize) -> Result<Tensor> {
    let alpha = ((dimension as f64 - 2.0) / 2.0) as f32;
    let weights = kernel_weights(dimension, degree);
    let mut acc = dots.affine(0.0, f64::from(weights[0]))?; // C_0 = 1
    if degree == 0 {
        return Ok(acc);
    }
    let mut c_prev = dots.affine(0.0, 1.0)?; // C_0
    let mut c_cur = dots.affine(f64::from(2.0 * alpha), 0.0)?; // C_1
    acc = acc.add(&c_cur.affine(f64::from(weights[1]), 0.0)?)?;
    for l in 1..degree {
        let k = l as f32;
        let next = c_cur
            .affine(f64::from(2.0 * (k + alpha)), 0.0)?
            .broadcast_mul(dots)?
            .sub(&c_prev.affine(f64::from(k + 2.0 * alpha - 1.0), 0.0)?)?
            .affine(f64::from(1.0 / (k + 1.0)), 0.0)?;
        acc = acc.add(&next.affine(f64::from(weights[l + 1]), 0.0)?)?;
        c_prev = c_cur;
        c_cur = next;
    }
    Ok(acc)
}

/// One score for a query against a set of vectors, whichever metric this process is set to.
fn score_query_against(query: &Tensor, vectors: &Tensor) -> Result<Tensor> {
    // Ranking stays the metric the model was trained under, so serving parity holds. The kernel
    // belongs to the index (which cell a row is sent to), not to the final comparison.
    Ok(query.unsqueeze(1)?.broadcast_sub(vectors)?.abs()?.mean(2)?.neg()?)
}

/// Address each cell by its best `n` members instead of its centroid.
pub fn set_writer_probes(n: usize) {
    WRITER_PROBES.with(|cell| cell.set(n));
}

/// Override how many cells the reader visits (0 restores the spec's own count).
pub fn set_writer_keep(cells: usize) {
    WRITER_KEEP.with(|cell| cell.set(cells));
}

/// Score without building a graph through the table (evaluation only).
pub fn set_writer_detached(on: bool) {
    WRITER_DETACHED.with(|cell| cell.set(on));
}

/// Tell the writer that the table has moved: the geometric partition is rebuilt on the next use.
pub fn set_writer_generation(generation: u64) {
    WRITER_GENERATION.with(|cell| cell.set(generation));
}

fn writer_cells() -> Cells {
    match WRITER_CELLS.with(std::cell::Cell::get) {
        1 => Cells::Geometric,
        3 => Cells::Orthant,
        2 => Cells::All,
        _ => Cells::Identity,
    }
}

/// The hypercube partition: cell = the sign pattern of the first eight lanes, which is the octonion
/// code (`sh_mix::code8` is the same bit convention). 2^8 = 256 cells, so the cell count falls out of
/// the algebra rather than being chosen, and a token over capacity moves to the cell one bit away --
/// the least confident bit first -- instead of being re-clustered.
fn orthant_partition(table: &Tensor, spec: &WriterSpec, slots: usize) -> Result<(Vec<u32>, Vec<u8>)> {
    let (vocab, width) = (spec.vocabulary, spec.width);
    let flat = table
        .flatten_all()?
        .to_device(&candle_core::Device::Cpu)?
        .to_dtype(DType::F32)?
        .to_vec1::<f32>()?;
    if flat.len() != vocab * width || width < 8 {
        return Err(invalid("the writer table is too narrow for an 8-bit orthant index"));
    }
    let mut members: Vec<Vec<usize>> = vec![Vec::new(); CELLS];
    let mut confidence = vec![0.0f32; vocab];
    for i in 0..vocab {
        let row = &flat[i * width..(i + 1) * width];
        let mut code = 0u8;
        let mut weakest = 0usize;
        let mut weakest_abs = f32::INFINITY;
        // Which octet carries the code. Lane 0..8 is the writer's first port; the argument for it is
        // that the port is already the addressing frame. UOR_ORTHANT_OFFSET lets the same build try
        // another octet (e.g. width-8, the second port) without a rebuild.
        let offset: usize = std::env::var("UOR_ORTHANT_OFFSET")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(0)
            .min(width - 8);
        for bit in 0..8 {
            if row[offset + bit] < 0.0 {
                code |= 1 << bit;
            }
            if row[offset + bit].abs() < weakest_abs {
                weakest_abs = row[offset + bit].abs();
                weakest = bit;
            }
        }
        confidence[i] = weakest_abs;
        members[code as usize].push(i);
        let _ = weakest;
    }
    // Capacity: the least confident members move to the nearest cell with room, one bit flip first.
    let mut overflow: Vec<usize> = Vec::new();
    for cell in members.iter_mut() {
        if cell.len() > slots {
            cell.sort_by(|&a, &b| confidence[b].total_cmp(&confidence[a]));
            overflow.extend(cell.drain(slots..));
        }
    }
    let mut flip_order = |i: usize| -> Vec<usize> {
        let row = &flat[i * width..(i + 1) * width];
        let mut bits: Vec<usize> = (0..8).collect();
        bits.sort_by(|&a, &b| row[a].abs().total_cmp(&row[b].abs()));
        bits
    };
    for i in overflow {
        let mut placed = false;
        for bit in flip_order(i) {
            let mut code = 0u8;
            let offset: usize = std::env::var("UOR_ORTHANT_OFFSET")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(0)
                .min(width - 8);
            for b in 0..8 {
                if flat[i * width + offset + b] < 0.0 {
                    code |= 1 << b;
                }
            }
            let other = (code ^ (1 << bit)) as usize;
            if members[other].len() < slots {
                members[other].push(i);
                placed = true;
                break;
            }
        }
        if !placed {
            // Every one-bit neighbour is full: take any cell with room rather than drop the token.
            match (0..CELLS).find(|&c| members[c].len() < slots) {
                Some(c) => members[c].push(i),
                None => return Err(invalid("the orthant index has no room for a token")),
            }
        }
    }
    let mut ids = Vec::with_capacity(CELLS * slots);
    let mut valid = Vec::with_capacity(CELLS * slots);
    for cell in members.iter() {
        for slot in 0..slots {
            match cell.get(slot) {
                Some(&id) => {
                    ids.push(id as u32);
                    valid.push(1u8);
                }
                None => {
                    ids.push(0u32);
                    valid.push(0u8);
                }
            }
        }
    }
    Ok((ids, valid))
}

/// K-means over the table rows with the readout's own metric (negative mean absolute displacement),
/// capacity-constrained so every cell holds at most `slots` tokens and every token stays reachable.
fn geometric_partition(
    table: &Tensor,
    spec: &WriterSpec,
    slots: usize,
) -> Result<(Vec<u32>, Vec<u8>)> {
    let (vocab, width) = (spec.vocabulary, spec.width);
    let flat = table
        .flatten_all()?
        .to_device(&candle_core::Device::Cpu)?
        .to_dtype(DType::F32)?
        .to_vec1::<f32>()?;
    if flat.len() != vocab * width {
        return Err(invalid("the writer table does not hold its declared rows"));
    }
    let k = CELLS;
    let mut assign = vec![0usize; vocab];
    let mut best = vec![f64::INFINITY; vocab];
    // Start from the identity cells' own means, so k-means only moves what geometry disagrees with.
    for i in 0..vocab {
        assign[i] = i % k;
    }
    let mut cent = vec![0.0f64; k * width];
    // Seed the centroids from the identity partition's own means. Starting them at zero (the state
    // after the Lloyd swap) made every point tie at the first assignment, so cell 0 took the whole
    // table and nearly every centroid stayed at the origin -- dead cells whose address scores are
    // meaningless. This is the failure the e-means paper's crowded-cluster split exists to prevent;
    // initialising removes the cause instead.
    {
        let mut counts = vec![0usize; k];
        for i in 0..vocab {
            let c = i % k;
            counts[c] += 1;
            for (d, v) in cent[c * width..(c + 1) * width]
                .iter_mut()
                .zip(&flat[i * width..(i + 1) * width])
            {
                *d += f64::from(*v);
            }
        }
        for c in 0..k {
            if counts[c] > 0 {
                let n = counts[c] as f64;
                for d in cent[c * width..(c + 1) * width].iter_mut() {
                    *d /= n;
                }
            }
        }
    }
    // e-means (Meta FAIR, 2026): mini-batch updates with an exponential moving average, with the
    // batch and step set by its scaling laws rather than swept. Measured on this exact shape
    // (8,192 x 384 -> 256 cells, 8 passes) it reaches 19 % lower inertia than Lloyd in the same
    // wall time: 1.97964 vs 2.44244 on the probe in `examples/kmeans_probe.rs`. The 10-45x speedup
    // the paper reports is a GPU/10^6-10^10-point result and does not appear at 8k points.
    let epochs = 8usize;
    let batch = (0.035
        * (k as f64).powf(0.13)
        * (vocab as f64).powf(0.88)
        * (epochs as f64).powf(0.81))
    .log2()
    .round();
    let batch = 1usize << (batch.clamp(4.0, 15.0) as u32);
    let alpha = (0.824
        * (k as f64).powf(-0.46)
        * (batch as f64).powf(0.90)
        * (vocab as f64).powf(-0.45)
        * (epochs as f64).powf(-0.11))
    .min(1.0);
    let mut order: Vec<usize> = (0..vocab).collect();
    let mut rng = 0x9E37_79B9_7F4A_7C15u64;
    let mut next = || {
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        rng
    };
    let mut sum = vec![0.0f64; k * width];
    let mut count = vec![0usize; k];
    // Assign by the readout's own metric (mean absolute displacement), so the partition groups the
    // vectors the ranker will actually call close.
    let mut nearest = |row: &[f32], cent: &[f64]| -> (usize, f64) {
        let mut pick = 0usize;
        let mut pick_d = f64::INFINITY;
        for c in 0..k {
            let mut d = 0.0f64;
            for (a, b) in row.iter().zip(&cent[c * width..(c + 1) * width]) {
                d += (f64::from(*a) - b).abs();
            }
            if d < pick_d {
                pick_d = d;
                pick = c;
            }
        }
        (pick, pick_d)
    };
    for _ in 0..epochs {
        for i in (1..vocab).rev() {
            let j = (next() % (i as u64 + 1)) as usize;
            order.swap(i, j);
        }
        for chunk in order.chunks(batch) {
            sum.fill(0.0);
            count.fill(0);
            for &i in chunk {
                let row = &flat[i * width..(i + 1) * width];
                let (c, _) = nearest(row, &cent);
                count[c] += 1;
                for (s, v) in sum[c * width..(c + 1) * width].iter_mut().zip(row) {
                    *s += f64::from(*v);
                }
            }
            for c in 0..k {
                if count[c] > 0 {
                    let n_c = count[c] as f64;
                    for w in 0..width {
                        let mean = sum[c * width + w] / n_c;
                        cent[c * width + w] += alpha * (mean - cent[c * width + w]);
                    }
                }
            }
        }
    }
    // Final full pass: every token to its nearest centroid, with the distance the capacity step needs.
    for i in 0..vocab {
        let row = &flat[i * width..(i + 1) * width];
        let (c, d) = nearest(row, &cent);
        assign[i] = c;
        best[i] = d;
    }
    // Capacity: worst-fitting members move to the nearest cell with room, so no token is dropped.
    let mut members: Vec<Vec<usize>> = vec![Vec::new(); k];
    for (i, &c) in assign.iter().enumerate() {
        members[c].push(i);
    }
    let mut overflow: Vec<usize> = Vec::new();
    for cell in members.iter_mut() {
        cell.sort_by(|&a, &b| best[a].total_cmp(&best[b]));
        if cell.len() > slots {
            overflow.extend(cell.drain(slots..));
        }
    }
    let dist_to = |i: usize, c: usize| -> f64 {
        let row = &flat[i * width..(i + 1) * width];
        row.iter()
            .zip(&cent[c * width..(c + 1) * width])
            .map(|(a, b)| (f64::from(*a) - b).abs())
            .sum()
    };
    for i in overflow {
        let mut pick: Option<usize> = None;
        let mut pick_d = f64::INFINITY;
        for c in 0..k {
            if members[c].len() >= slots {
                continue;
            }
            let d = dist_to(i, c);
            if d < pick_d {
                pick_d = d;
                pick = Some(c);
            }
        }
        match pick {
            Some(c) => members[c].push(i),
            None => return Err(invalid("geometric partition has no room for a token")),
        }
    }
    let mut ids = Vec::with_capacity(k * slots);
    let mut valid = Vec::with_capacity(k * slots);
    for cell in members.iter() {
        for slot in 0..slots {
            match cell.get(slot) {
                Some(&id) => {
                    ids.push(id as u32);
                    valid.push(1u8);
                }
                None => {
                    ids.push(0u32);
                    valid.push(0u8);
                }
            }
        }
    }
    Ok((ids, valid))
}

#[derive(Clone)]
pub struct NativeVectorWriter {
    table: Tensor,
    spec: WriterSpec,
    roots: Tensor,
    slots: usize,
    ids: Tensor,
    valid: Tensor,
}
/// IDs and masks accompany bounded raw scores. No omitted target is inserted.
pub struct VectorCandidates {
    token_ids: Tensor,
    valid: Tensor,
    raw_scores: Tensor,
    cell_ids: Tensor,
    address_scores: Tensor,
    query: Tensor,
    table_id: TensorId,
}
pub struct VectorMargin {
    pub token_margin: Tensor,
    pub address_margin: Tensor,
}
/// Per-position losses remain on device so a rate counts positions, not an
/// aggregate loss. Token credit and address-surrogate credit stay distinct.
pub struct VectorMarginRows {
    pub token_margin: Tensor,
    pub address_margin: Tensor,
}
/// CUDA scalar losses/counts and host shape metadata only. No score vector is
/// downloaded for ranking, objective evaluation or finiteness arithmetic.
pub struct VectorMetrics {
    pub rows: usize,
    pub token_margin: Tensor,
    pub address_margin: Tensor,
    pub total_margin: Tensor,
    pub top1_count: Tensor,
    pub recall_at_k_count: Tensor,
    pub admitted_target_count: Tensor,
    /// Token-only zero-violation count, as declared by the rung0 token bar.
    pub unviolated_count: Tensor,
    pub token_unviolated_count: Tensor,
    /// Both token and address components are zero; separate from the token bar.
    pub total_unviolated_count: Tensor,
}
impl VectorMargin {
    pub fn total(&self) -> Result<Tensor> {
        Ok(self.token_margin.add(&self.address_margin)?)
    }
}
impl VectorCandidates {
    pub fn token_ids(&self) -> &Tensor {
        &self.token_ids
    }
    pub fn valid(&self) -> &Tensor {
        &self.valid
    }
    pub fn raw_scores(&self) -> &Tensor {
        &self.raw_scores
    }
    pub fn cell_ids(&self) -> &Tensor {
        &self.cell_ids
    }
    pub fn address_scores(&self) -> &Tensor {
        &self.address_scores
    }
    /// Ranked kept token list for recall@K: bounded candidates only, smallest
    /// exact token identity on a tie, no target-aware insertion.
    pub fn top_token_ids(&self, k: usize) -> Result<Tensor> {
        if k == 0
            || k > self.raw_scores.dim(1)?
            || self
                .valid
                .to_dtype(DType::U32)?
                .sum(1)?
                .ge(k as u32)?
                .min_all()?
                .to_scalar::<u8>()?
                == 0
        {
            return Err(invalid(
                "requested token shortlist exceeds admitted identities",
            ));
        }
        let mut scores = self.raw_scores.detach();
        let mut result = Vec::new();
        for _ in 0..k {
            let tied = scores
                .broadcast_eq(&scores.max_keepdim(1)?)?
                .mul(&self.valid)?;
            let id = tied
                .where_cond(
                    &self.token_ids,
                    &Tensor::full(u32::MAX, self.token_ids.shape(), self.token_ids.device())?,
                )?
                .min_keepdim(1)?;
            scores = self.token_ids.broadcast_eq(&id)?.where_cond(
                &Tensor::full(ABSENT_SCORE, scores.shape(), scores.device())?,
                &scores,
            )?;
            result.push(id);
        }
        Ok(Tensor::cat(&result, 1)?)
    }
}
/// Exact occurrence/version identity stays separate from its geometric vector.
#[derive(Clone)]
pub struct CarriedVectorToken {
    token_id: u32,
    occurrence: u64,
    version: u64,
    vector: Tensor,
    table_id: TensorId,
}
impl CarriedVectorToken {
    pub fn token_id(&self) -> u32 {
        self.token_id
    }
    pub fn occurrence(&self) -> u64 {
        self.occurrence
    }
    pub fn version(&self) -> u64 {
        self.version
    }
    pub fn vector(&self) -> &Tensor {
        &self.vector
    }
}
impl NativeVectorWriter {
    pub fn new(table: &Tensor, spec: WriterSpec) -> Result<Self> {
        // Refuse before any model arithmetic, including validation reductions.
        if !table.device().is_cuda() {
            return Err(invalid(
                "native vector writer requires CUDA; no host fallback",
            ));
        }
        if table.dtype() != DType::F32 || table.dims() != [spec.vocabulary, spec.width] {
            return Err(invalid("shared vector table shape/dtype differs"));
        }
        let mut spec = spec;
        let keep = WRITER_KEEP.with(std::cell::Cell::get);
        if keep > 0 {
            spec.kept_cells = keep.clamp(1, CELLS);
        }
        spec.validate()?;
        let g = crate::spiralcore_fbs::ProjectionPlan::new(8, 8)?;
        let roots = Tensor::from_vec(
            g.geometry
                .roots
                .iter()
                .flatten()
                .map(|v| f32::from(*v))
                .collect::<Vec<_>>(),
            (16, 8),
            table.device(),
        )?;
        let slots = spec.vocabulary.div_ceil(CELLS);
        let (ids, valid) = match writer_cells() {
            Cells::Geometric => {
                let generation = WRITER_GENERATION.with(std::cell::Cell::get);
                let cached = GEOMETRIC_IDS.with(|cell| {
                    cell.borrow()
                        .as_ref()
                        .filter(|(at, mode, _, _)| *at == generation && *mode == 1)
                        .map(|(_, _, ids, valid)| (ids.clone(), valid.clone()))
                });
                match cached {
                    Some(pair) => pair,
                    None => {
                        let pair = geometric_partition(table, &spec, slots)?;
                        GEOMETRIC_IDS.with(|cell| {
                            *cell.borrow_mut() = Some((generation, 1, pair.0.clone(), pair.1.clone()));
                        });
                        pair
                    }
                }
            }
            Cells::Orthant => {
                let generation = WRITER_GENERATION.with(std::cell::Cell::get);
                let cached = GEOMETRIC_IDS.with(|cell| {
                    cell.borrow()
                        .as_ref()
                        .filter(|(at, mode, _, _)| *at == generation && *mode == 3)
                        .map(|(_, _, ids, valid)| (ids.clone(), valid.clone()))
                });
                match cached {
                    Some(pair) => pair,
                    None => {
                        let pair = orthant_partition(table, &spec, slots)?;
                        GEOMETRIC_IDS.with(|cell| {
                            *cell.borrow_mut() = Some((generation, 3, pair.0.clone(), pair.1.clone()));
                        });
                        pair
                    }
                }
            }
            Cells::Identity | Cells::All => {
                let mut ids = Vec::with_capacity(CELLS * slots);
                let mut valid = Vec::with_capacity(CELLS * slots);
                for cell in 0..CELLS {
                    for slot in 0..slots {
                        let id = cell + CELLS * slot;
                        ids.push(if id < spec.vocabulary { id as u32 } else { 0 });
                        valid.push(u8::from(id < spec.vocabulary));
                    }
                }
                (ids, valid)
            }
        };
        Ok(Self {
            table: table.clone(),
            roots,
            slots,
            ids: Tensor::from_vec(ids, (CELLS, slots), table.device())?,
            valid: Tensor::from_vec(valid, (CELLS, slots), table.device())?,
            spec,
        })
    }
    pub fn spec(&self) -> &WriterSpec {
        &self.spec
    }
    pub fn table(&self) -> &Tensor {
        &self.table
    }
    pub fn table_id(&self) -> TensorId {
        self.table.id()
    }
    fn check(&self, value: &Tensor) -> Result<()> {
        if !value.device().is_cuda()
            || !value.device().same_device(self.table.device())
            || value.dtype() != DType::F32
        {
            return Err(invalid(
                "native vector arithmetic needs same-device CUDA F32",
            ));
        }
        // Only a validation status crosses to the host; no scores or gradients.
        if value.abs()?.le(1.0e6f32)?.min_all()?.to_scalar::<u8>()? == 0 {
            return Err(invalid(
                "native vector nonfinite or outside declared arithmetic bound",
            ));
        }
        Ok(())
    }
    pub fn encode(&self, ids: &[u32]) -> Result<Tensor> {
        if ids.is_empty() || ids.iter().any(|&id| id as usize >= self.spec.vocabulary) {
            return Err(invalid("native vector token inventory invalid"));
        }
        let at = Tensor::from_vec(ids.to_vec(), ids.len(), self.table.device())?;
        let vectors = self.table.index_select(&at, 0)?;
        self.check(&vectors)?;
        Ok(vectors)
    }
    pub fn carry(
        &self,
        token_id: u32,
        occurrence: u64,
        version: u64,
    ) -> Result<CarriedVectorToken> {
        Ok(CarriedVectorToken {
            token_id,
            occurrence,
            version,
            vector: self.encode(&[token_id])?,
            table_id: self.table.id(),
        })
    }
    pub fn read_carried(&self, token: &CarriedVectorToken) -> Result<Tensor> {
        if token.table_id != self.table.id() || token.token_id as usize >= self.spec.vocabulary {
            return Err(invalid(
                "carried token belongs to another shared parameter allocation",
            ));
        }
        self.check(&token.vector)?;
        Ok(token.vector.clone())
    }
    /// Each cell's centroid: the mean of its own table rows (`token-id mod CELLS` partitions the
    /// table), derived from the served table and carrying no new learned parameter.
    fn cell_centroids(&self) -> Result<Tensor> {
        let (vocab, width) = self.table.dims2()?;
        let slots = vocab / CELLS;
        if slots == 0 || slots * CELLS != vocab {
            return Err(invalid(
                "the cell centroids need a table whose vocabulary is a whole multiple of 256",
            ));
        }
        Ok(self
            .table
            .reshape((slots, CELLS, width))?
            .mean(0)?)
    }

    fn address_scores(&self, query: &Tensor) -> Result<Tensor> {
        // The whole-vector address (codex-52): score every cell by the carrier's distance to the
        // cell's centroid over all lanes, instead of two 8D ports against the 16 orbit roots. The
        // ports read 16 of the width's coordinates; the centroid reads all of them, and it is
        // derived from the same table and the same partition.
        if WRITER_PROBES.with(std::cell::Cell::get) > 0 {
            // Address a cell by its best few members rather than its centroid. A cell of 32 spread
            // members has a mean that is far from every one of them, so the centroid ranks the cell
            // containing the answer too low; the best member is what the ranking will actually use.
            let per_cell = WRITER_PROBES.with(std::cell::Cell::get).clamp(1, self.slots);
            // The same detach the candidate path does: this branch reads the table once per cell
            // chunk, so under eval a graph through the table keeps every chunk alive (32 of them).
            let table = if WRITER_DETACHED.with(std::cell::Cell::get) {
                self.table.detach()
            } else {
                self.table.clone()
            };
            let rows = query.dim(0)?;
            let cols = self.ids.narrow(1, 0, per_cell)?;
            let ok = self.valid.narrow(1, 0, per_cell)?;
            let mut parts = Vec::new();
            let mut start = 0usize;
            while start < CELLS {
                // Bound the probe chunk: cells x probes x rows x width is the whole cost, and 32 x 32
                // at a wide panel is a card-sized intermediate.
                let n = 8.min(CELLS - start);
                let ids = cols.narrow(0, start, n)?.flatten_all()?;
                let valid = ok.narrow(0, start, n)?.flatten_all()?;
                let vectors = table.index_select(&ids, 0)?.reshape((1, n * per_cell, self.spec.width))?;
                let score = query
                    .unsqueeze(1)?
                    .broadcast_sub(&vectors)?
                    .abs()?
                    .mean(2)?
                    .neg()?
                    .reshape((rows, n, per_cell))?;
                let masked = valid
                    .reshape((1, n, per_cell))?
                    .broadcast_as((rows, n, per_cell))?
                    .where_cond(&score, &Tensor::full(ABSENT_SCORE, (rows, n, per_cell), self.table.device())?)?;
                parts.push(masked.max(2)?);
                start += n;
            }
            return Ok(Tensor::cat(&parts, 1)?);
        }
        if writer_cells() == Cells::Orthant {
            // Hamming distance between the query's 8-bit code and each cell's, as an agreement count
            // (higher is nearer). Same cells and same bits the partition used, so addressing cannot
            // drift from membership.
            let rows = query.dim(0)?;
            let offset: usize = std::env::var("UOR_ORTHANT_OFFSET")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(0)
                .min(self.spec.width - 8);
            let q8 = query.narrow(1, offset, 8)?;
            let q_sign = q8.gt(0f32)?.to_dtype(DType::F32)?.affine(2.0, -1.0)?;
            let mut bits = vec![0.0f32; CELLS * 8];
            for c in 0..CELLS {
                for b in 0..8 {
                    bits[c * 8 + b] = if (c >> b) & 1 == 1 { -1.0 } else { 1.0 };
                }
            }
            let cells = Tensor::from_vec(bits, (CELLS, 8), self.table.device())?;
            return Ok(q_sign
                .unsqueeze(1)?
                .broadcast_mul(&cells.unsqueeze(0)?)?
                .sum(2)?
                .reshape((rows, CELLS))?);
        }
        if let Some(degree) = writer_kernel() {
            // The kernel is evaluated where its degree structure still has range: the same two 8D
            // port blocks the port address reads, at d = 8. At d = width the kernel is `sum g_l x^l`
            // with x near zero, so every degree past the first contributes nothing and the "spherical"
            // address would just be a cosine.
            let centroids = self.cell_centroids()?;
            let rows = query.dim(0)?;
            let width = self.spec.width;
            let kernel_port = |start: usize| -> Result<Tensor> {
                let q = query.narrow(1, start, 8)?;
                let c = centroids.narrow(1, start, 8)?;
                let dots = q.unsqueeze(1)?.broadcast_mul(&c.unsqueeze(0)?)?.sum(2)?;
                kernel_from_dots(&dots, 8, degree)
            };
            let a = kernel_port(0)?;
            let b = kernel_port(width - 8)?;
            return Ok(a.add(&b)?.reshape((rows, CELLS))?);
        }
        if WRITER_CENTROIDS.with(|cell| cell.get()) {
            let centroids = self.cell_centroids()?;
            return Ok(query
                .unsqueeze(1)?
                .broadcast_sub(&centroids.unsqueeze(0)?)?
                .abs()?
                .mean(2)?
                .neg()?);
        }
        let rows = query.dim(0)?;
        let port = |start| -> Result<Tensor> {
            Ok(query
                .narrow(1, start, 8)?
                .unsqueeze(1)?
                .broadcast_sub(&self.roots.unsqueeze(0)?)?
                .abs()?
                .mean(2)?
                .neg()?)
        };
        let a = port(0)?;
        let b = port(self.spec.width - 8)?;
        Ok(a.unsqueeze(2)?
            .broadcast_add(&b.unsqueeze(1)?)?
            .reshape((rows, CELLS))?)
    }
    /// The most rows one candidate-vector call can materialise at this vocabulary and width: the
    /// 1 GiB intermediate bound divided by one row's `kept_cells × slots × width`, never above
    /// `MAX_QUERY_ROWS`. At the sheet's shape this is the whole panel; at width 512 and 32 slots it
    /// is 2,048 rows.
    pub fn max_query_rows(&self) -> Result<usize> {
        // A row's cost is its candidate count, so the row bound has to follow it: with sixteen cells
        // a row holds 512 candidates and 65,536 rows are fine; with all 256 cells a row holds 8,192
        // and the same row count asks for 426 M candidates at once -- which is what took the exact
        // reference over 32 GB. The bound keeps each materialised candidate tensor near 32 M.
        let cells = if writer_cells() == Cells::All {
            CELLS
        } else {
            self.spec.kept_cells
        };
        // A row costs its candidates in ranking, but probe addressing costs CELLS x probes per row
        // whatever the kept count -- the bound has to follow the larger of the two, or probe mode
        // passes 52k rows and asks for a multi-gigabyte address tensor.
        let probes = WRITER_PROBES.with(std::cell::Cell::get);
        let per_row = cells
            .saturating_mul(self.slots)
            .max(CELLS.saturating_mul(probes))
            .max(1);
        let budget = if probes > 0 { 8 * 1024 * 1024 } else { 32 * 1024 * 1024 };
        Ok((budget / per_row).clamp(256, MAX_QUERY_ROWS))
    }

    /// The candidate inventory for `query`, in row chunks no larger than [`Self::max_query_rows`].
    /// The rows come back in order, so a panel of 14,287 rows scores at a width whose one-shot
    /// intermediate would exceed the cap.
    pub fn candidates(&self, query: &Tensor) -> Result<VectorCandidates> {
        if query.dims().len() != 2 || query.dim(0)? == 0 || query.dim(0)? > MAX_QUERY_ROWS {
            return Err(invalid(
                "native writer query needs 1..8192 rows of complete vector blocks",
            ));
        }
        let rows = query.dim(0)?;
        let chunk = self.max_query_rows()?;
        if rows <= chunk {
            return self.candidates_unchunked(query);
        }
        let mut parts = Vec::new();
        let mut start = 0;
        while start < rows {
            let len = (rows - start).min(chunk);
            parts.push(self.candidates_unchunked(&query.narrow(0, start, len)?)?);
            start += len;
        }
        let cat = |f: fn(&VectorCandidates) -> Tensor| -> Result<Tensor> {
            let tensors: Vec<Tensor> = parts.iter().map(f).collect();
            Ok(Tensor::cat(&tensors, 0)?)
        };
        Ok(VectorCandidates {
            token_ids: cat(|p| p.token_ids.clone())?,
            valid: cat(|p| p.valid.clone())?,
            raw_scores: cat(|p| p.raw_scores.clone())?,
            cell_ids: cat(|p| p.cell_ids.clone())?,
            address_scores: cat(|p| p.address_scores.clone())?,
            query: query.clone(),
            table_id: self.table.id(),
        })
    }

    fn candidates_unchunked(&self, query: &Tensor) -> Result<VectorCandidates> {
        if query.dims().len() != 2
            || query.dim(0)? == 0
            || query.dim(0)? > MAX_QUERY_ROWS
            || query.dim(1)? != self.spec.width
        {
            return Err(invalid(
                "native writer query needs 1..8192 rows of complete vector blocks",
            ));
        }
        self.check(query)?;
        let query = query.to_dtype(DType::F32)?;
        // Detaching the table alone was not enough: the query still carried a graph, so every column
        // chunk's intermediates were kept alive through it and a second pass over the same inventory
        // (write after candidates, or recall after the panel metrics) went over the card. Both
        // operands detach together, in the one place that owns the operator.
        let query = if WRITER_DETACHED.with(std::cell::Cell::get) {
            query.detach()
        } else {
            query
        };
        let rows = query.dim(0)?;
        if std::env::var_os("UOR_MEM_TRACE").is_some() {
            eprintln!("[mem] candidates enter rows {rows} width {}", self.spec.width);
        }
        let address_scores = self.address_scores(&query)?;
        let addresses = Tensor::from_vec(
            (0..CELLS as u32).collect::<Vec<_>>(),
            CELLS,
            self.table.device(),
        )?
        .unsqueeze(0)?
        .broadcast_as((rows, CELLS))?;
        let mut left = address_scores.detach();
        let mut cells = Vec::new();
        let keep = if writer_cells() == Cells::All { CELLS } else { self.spec.kept_cells };
        // The exact reference needs no selection at all: every cell is a candidate. Running the
        // 256-iteration top-k loop and then discarding it is what pushed this mode over 32 GB.
        let all_cells = writer_cells() == Cells::All;
        for _ in 0..(if all_cells { 0 } else { keep }) {
            // Exact score tie -> smallest cell identity, never a score epsilon.
            let best = left.max_keepdim(1)?;
            let tied = left.broadcast_eq(&best)?;
            let absent = Tensor::full(u32::MAX, (rows, CELLS), self.table.device())?;
            let cell = tied.where_cond(&addresses, &absent)?.min_keepdim(1)?;
            left = addresses.broadcast_eq(&cell)?.where_cond(
                &Tensor::full(ABSENT_SCORE, (rows, CELLS), self.table.device())?,
                &left,
            )?;
            cells.push(cell);
        }
        let cell_ids = if all_cells {
            addresses.clone()
        } else {
            Tensor::cat(&cells, 1)?
        };
        let flat = cell_ids.flatten_all()?;
        let count = cell_ids.dim(1)? * self.slots;
        let token_ids = self.ids.index_select(&flat, 0)?.reshape((rows, count))?;
        let valid = self.valid.index_select(&flat, 0)?.reshape((rows, count))?;
        // Score the candidate inventory in column chunks (codex-55). Materialising
        // `(rows, count, width)` is 537 M elements at 4,096 rows, 8,192 tokens and width 512; the
        // chunk keeps the intermediate inside a fraction of the same budget, and the per-column
        // score is independent, so the result is unchanged.
        if std::env::var_os("UOR_MEM_TRACE").is_some() {
            eprintln!("[mem] candidates count {count} cell_ids {:?}", cell_ids.dims());
        }
        let table = if WRITER_DETACHED.with(std::cell::Cell::get) {
            self.table.detach()
        } else {
            self.table.clone()
        };
        let budget = MAX_CANDIDATE_VECTOR_ELEMENTS / 4;
        let chunk_cols = (budget / (rows * self.spec.width).max(1)).max(1);
        let mut parts = Vec::new();
        let mut start = 0;
        while start < count {
            let n = chunk_cols.min(count - start);
            let cols = token_ids.narrow(1, start, n)?;
            let vectors = table
                .index_select(&cols.flatten_all()?, 0)?
                .reshape((rows, n, self.spec.width))?;
            self.check(&vectors)?;
            parts.push(score_query_against(&query, &vectors)?);
            start += n;
        }
        let scores = Tensor::cat(&parts, 1)?;
        let raw_scores = valid.where_cond(
            &scores,
            &Tensor::full(ABSENT_SCORE, (rows, count), self.table.device())?,
        )?;
        Ok(VectorCandidates {
            token_ids,
            valid,
            raw_scores,
            cell_ids,
            address_scores,
            query,
            table_id: self.table.id(),
        })
    }
    pub fn write(&self, query: &Tensor) -> Result<Tensor> {
        let c = self.candidates(query)?;
        let best = c.raw_scores.max_keepdim(1)?;
        let tied = c.raw_scores.broadcast_eq(&best)?.mul(&c.valid)?;
        Ok(tied
            .where_cond(
                &c.token_ids,
                &Tensor::full(u32::MAX, c.token_ids.shape(), self.table.device())?,
            )?
            .min(1)?)
    }
    /// Native loss explicitly scores an omitted target but never changes admission.
    /// Admission margin supplies a labelled auxiliary surrogate, not hard-topK's derivative.
    pub fn margin_rows(
        &self,
        c: &VectorCandidates,
        targets: &[u32],
        rivals: usize,
    ) -> Result<VectorMarginRows> {
        let rows = c.query.dim(0)?;
        if c.table_id != self.table.id() || targets.len() != rows || !(1..=8).contains(&rivals) {
            return Err(invalid(
                "native vector objective binding/target/rival inventory differs",
            ));
        }
        let target_vectors = self.encode(targets)?;
        let target_score = c
            .query
            .sub(&target_vectors)?
            .abs()?
            .mean(1)?
            .neg()?
            .unsqueeze(1)?;
        let target_ids = Tensor::from_vec(targets.to_vec(), (rows, 1), self.table.device())?;
        let available = c.token_ids.broadcast_ne(&target_ids)?.mul(&c.valid)?;
        if available
            .to_dtype(DType::U32)?
            .sum(1)?
            .ge(rivals as u32)?
            .min_all()?
            .to_scalar::<u8>()?
            == 0
        {
            return Err(invalid(
                "declared rivals exceed admitted non-target identities",
            ));
        }
        // For V>=256 each cell contains at least one real token; exclude self.
        let mut selected = available.where_cond(
            &c.raw_scores,
            &Tensor::full(ABSENT_SCORE, c.raw_scores.shape(), self.table.device())?,
        )?;
        let mut losses = Vec::new();
        let indices = Tensor::from_vec(
            (0..selected.dim(1)? as u32).collect::<Vec<_>>(),
            selected.dim(1)?,
            self.table.device(),
        )?
        .unsqueeze(0)?
        .broadcast_as(selected.shape())?;
        for _ in 0..rivals {
            let tied = selected
                .broadcast_eq(&selected.max_keepdim(1)?)?
                .mul(&available)?;
            let id = tied
                .where_cond(
                    &c.token_ids,
                    &Tensor::full(u32::MAX, c.token_ids.shape(), self.table.device())?,
                )?
                .min_keepdim(1)?;
            let at = c
                .token_ids
                .broadcast_eq(&id)?
                .mul(&c.valid)?
                .to_dtype(DType::U32)?
                .argmax_keepdim(1)?;
            let rival = selected.gather(&at, 1)?;
            let hinge = rival
                .broadcast_sub(&target_score)?
                .affine(1., 1.)?
                .maximum(&Tensor::zeros((rows, 1), DType::F32, self.table.device())?)?;
            losses.push(hinge);
            selected = indices.broadcast_eq(&at)?.where_cond(
                &Tensor::full(ABSENT_SCORE, selected.shape(), self.table.device())?,
                &selected,
            )?;
        }
        let target_cells = Tensor::from_vec(
            targets
                .iter()
                .map(|id| id % CELLS as u32)
                .collect::<Vec<_>>(),
            (rows, 1),
            self.table.device(),
        )?;
        let target_address = c.address_scores.gather(&target_cells, 1)?;
        let admitted = c.address_scores.gather(&c.cell_ids, 1)?;
        let other = c.cell_ids.broadcast_ne(&target_cells)?;
        let address_rival = other
            .where_cond(
                &admitted,
                &Tensor::full(ABSENT_SCORE, admitted.shape(), self.table.device())?,
            )?
            .max_keepdim(1)?;
        let address_loss = address_rival
            .sub(&target_address)?
            .affine(1., 1.)?
            .maximum(&Tensor::zeros((rows, 1), DType::F32, self.table.device())?)?;
        Ok(VectorMarginRows {
            token_margin: Tensor::cat(&losses, 1)?.mean(1)?,
            address_margin: address_loss.squeeze(1)?,
        })
    }
    pub fn margin_components(
        &self,
        c: &VectorCandidates,
        targets: &[u32],
        rivals: usize,
    ) -> Result<VectorMargin> {
        let rows = self.margin_rows(c, targets, rivals)?;
        Ok(VectorMargin {
            token_margin: rows.token_margin.mean_all()?,
            address_margin: rows.address_margin.mean_all()?,
        })
    }
    /// Measures bounded raw output and the exact objective components. An
    /// omitted target is scored by the objective but never inserted into the
    /// kept list, so recall and admission can remain zero even with low loss.
    pub fn metrics(
        &self,
        c: &VectorCandidates,
        targets: &[u32],
        rivals: usize,
        k: usize,
    ) -> Result<VectorMetrics> {
        let margins = self.margin_rows(c, targets, rivals)?;
        let rows = targets.len();
        let targets = Tensor::from_vec(targets.to_vec(), (rows, 1), self.table.device())?;
        let ranked = c.top_token_ids(k)?;
        let top1_count = ranked
            .narrow(1, 0, 1)?
            .eq(&targets)?
            .to_dtype(DType::U32)?
            .sum_all()?;
        let recall_at_k_count = ranked
            .broadcast_eq(&targets)?
            .to_dtype(DType::U32)?
            .sum(1)?
            .gt(0u32)?
            .to_dtype(DType::U32)?
            .sum_all()?;
        let admitted_target_count = c
            .token_ids
            .broadcast_eq(&targets)?
            .mul(&c.valid)?
            .to_dtype(DType::U32)?
            .sum(1)?
            .gt(0u32)?
            .to_dtype(DType::U32)?
            .sum_all()?;
        let token_zero = margins.token_margin.eq(0f32)?;
        let token_unviolated_count = token_zero.to_dtype(DType::U32)?.sum_all()?;
        let total_unviolated_count = token_zero
            .mul(&margins.address_margin.eq(0f32)?)?
            .to_dtype(DType::U32)?
            .sum_all()?;
        let token_margin = margins.token_margin.mean_all()?;
        let address_margin = margins.address_margin.mean_all()?;
        Ok(VectorMetrics {
            rows,
            total_margin: token_margin.add(&address_margin)?,
            token_margin,
            address_margin,
            top1_count,
            recall_at_k_count,
            admitted_target_count,
            unviolated_count: token_unviolated_count.clone(),
            token_unviolated_count,
            total_unviolated_count,
        })
    }
    pub fn margin(&self, c: &VectorCandidates, targets: &[u32], rivals: usize) -> Result<Tensor> {
        self.margin_components(c, targets, rivals)?.total()
    }
}

impl NativeVectorWriter {
    /// Full-V compatibility allocation, with no additional vector comparisons
    /// or parameter scan. The native margin never consumes omitted sentinels.
    pub fn compatibility_scores(&self, query: &Tensor) -> Result<Tensor> {
        let c = self.candidates(query)?;
        let rows = query.dim(0)?;
        let zero = Tensor::zeros(c.raw_scores.shape(), DType::F32, self.table.device())?;
        let values = c.valid.where_cond(&c.raw_scores, &zero)?;
        let base = Tensor::zeros(
            (rows, self.spec.vocabulary),
            DType::F32,
            self.table.device(),
        )?;
        let scores = base.scatter_add(&c.token_ids, &values, 1)?;
        let present = base
            .scatter_add(&c.token_ids, &c.valid.to_dtype(DType::F32)?, 1)?
            .gt(0f32)?;
        Ok(present.where_cond(
            &scores,
            &Tensor::full(ABSENT_SCORE, scores.shape(), self.table.device())?,
        )?)
    }
}

/// The compiler/store/emitter path borrows the very same learned parameter
/// tensor as the stack. It cannot rebuild another prototype table or silently
/// reinterpret an old packed/probability artifact. Exact store control is host
/// metadata; encode, carrier transport, selection and learning stay on CUDA.
#[derive(Clone)]
pub struct NativeVectorChannel {
    writer: NativeVectorWriter,
}
impl NativeVectorChannel {
    pub fn new(writer: NativeVectorWriter) -> Self {
        Self { writer }
    }
    pub fn writer(&self) -> &NativeVectorWriter {
        &self.writer
    }
    pub fn compile_tokens(
        &self,
        ids: &[u32],
        first_occurrence: u64,
        version: u64,
    ) -> Result<Vec<CarriedVectorToken>> {
        let vectors = self.writer.encode(ids)?;
        ids.iter()
            .enumerate()
            .map(|(i, &token_id)| {
                Ok(CarriedVectorToken {
                    token_id,
                    occurrence: first_occurrence
                        .checked_add(i as u64)
                        .ok_or_else(|| invalid("vector occurrence overflow"))?,
                    version,
                    vector: vectors.narrow(0, i, 1)?,
                    table_id: self.writer.table_id(),
                })
            })
            .collect()
    }
    pub fn store_read(
        &self,
        token: &CarriedVectorToken,
        occurrence: u64,
        version: u64,
    ) -> Result<Tensor> {
        if token.occurrence != occurrence || token.version != version {
            return Err(invalid("vector occurrence/version witness differs"));
        }
        self.writer.read_carried(token)
    }
    pub fn transport(&self, token: &CarriedVectorToken, queries: &Tensor) -> Result<Tensor> {
        let carrier = self.writer.read_carried(token)?;
        crate::spiralcore_fbs::ProjectionPlan::new(self.writer.spec.width, self.writer.spec.width)?
            .forward(queries, &carrier)
    }
    pub fn emit(&self, vector: &Tensor) -> Result<Tensor> {
        self.writer.write(vector)
    }
    pub fn loss(&self, vector: &Tensor, targets: &[u32], rivals: usize) -> Result<Tensor> {
        self.writer
            .margin(&self.writer.candidates(vector)?, targets, rivals)
    }
}

#[cfg(test)]
mod contract_tests {
    use super::*;
    #[test]
    fn binding_and_cpu_refusal() -> Result<()> {
        let spec = WriterSpec {
            vocabulary: 4096,
            width: 8,
            kept_cells: 8,
        };
        let binding = spec.binding()?;
        assert_eq!(binding["schema"], SCHEMA);
        assert_eq!(binding, spec.binding()?);
        assert!(WriterSpec {
            width: 7,
            ..spec.clone()
        }
        .validate()
        .is_err());
        assert!(WriterSpec {
            vocabulary: 8193,
            ..spec.clone()
        }
        .validate()
        .is_err());
        let table = Tensor::zeros((4096, 8), DType::F32, &candle_core::Device::Cpu)?;
        assert!(NativeVectorWriter::new(&table, spec).is_err());
        Ok(())
    }
}
#[cfg(all(test, feature = "cuda"))]
mod cuda_tests {
    use super::*;
    use candle_core::{Device, Var};
    fn fixture(vocab: usize, width: usize, kept: usize) -> Result<(Var, NativeVectorWriter)> {
        let device = Device::new_cuda(0)?; // Missing CUDA is a failure, not a skipped PASS.
                                           // Fixed input constants, not a host-side forward/reference calculation.
        let table = Var::from_tensor(&Tensor::zeros((vocab, width), DType::F32, &device)?)?;
        let writer = NativeVectorWriter::new(
            table.as_tensor(),
            WriterSpec {
                vocabulary: vocab,
                width,
                kept_cells: kept,
            },
        )?;
        Ok((table, writer))
    }
    #[test]
    fn ties_identity_and_shared_channel() -> Result<()> {
        let (_, w) = fixture(257, 8, 8)?;
        let q = Tensor::zeros((1, 8), DType::F32, w.table.device())?;
        let c = w.candidates(&q)?;
        assert_eq!(
            c.cell_ids.to_vec2::<u32>()?[0],
            vec![0, 1, 2, 3, 4, 5, 6, 7]
        );
        assert_eq!(w.write(&q)?.to_vec1::<u32>()?, vec![0]);
        assert_eq!(
            c.top_token_ids(8)?.to_vec2::<u32>()?[0],
            vec![0, 1, 2, 3, 4, 5, 6, 7]
        );
        // Repeated identities at collision slots survive; padding never emits.
        assert_eq!(c.token_ids.to_vec2::<u32>()?[0][1], 256);
        assert_eq!(c.valid.to_vec2::<u8>()?[0][3], 0);
        let channel = NativeVectorChannel::new(w.clone());
        assert_eq!(channel.writer.table_id(), w.table_id());
        let tokens = channel.compile_tokens(&[256, 0], 42, 9)?;
        assert_eq!(tokens[0].token_id, 256);
        assert_eq!(tokens[1].occurrence, 43);
        assert_eq!(
            channel.store_read(&tokens[0], 42, 9)?.to_vec2::<f32>()?,
            vec![vec![0.; 8]]
        );
        assert!(channel.store_read(&tokens[0], 42, 8).is_err());
        assert_eq!(
            channel
                .emit(&channel.store_read(&tokens[0], 42, 9)?)?
                .to_vec1::<u32>()?,
            w.write(&q)?.to_vec1::<u32>()?
        );
        let (_, other) = fixture(257, 8, 8)?;
        assert!(other.read_carried(&tokens[0]).is_err());
        Ok(())
    }
    #[test]
    fn local_distance_adjoints_and_omitted_target() -> Result<()> {
        let (table, w) = fixture(512, 16, 8)?;
        let q = Var::from_tensor(&Tensor::full(0.5f32, (1, 16), w.table.device())?)?;
        let c = w.candidates(q.as_tensor())?;
        // Fixed analytic expectation: displacement .5 in each coordinate.
        for value in c.raw_scores.to_vec2::<f32>()?[0].iter() {
            assert_eq!(*value, -0.5);
        }
        let grads = c.raw_scores.i((0, 0))?.backward()?;
        assert_eq!(
            grads
                .get(q.as_tensor())
                .ok_or_else(|| invalid("query credit absent"))?
                .to_vec2::<f32>()?,
            vec![vec![-0.0625; 16]]
        );
        let tg = grads
            .get(table.as_tensor())
            .ok_or_else(|| invalid("table credit absent"))?
            .to_vec2::<f32>()?;
        let first = c.token_ids.to_vec2::<u32>()?[0][0] as usize;
        assert_eq!(tg[first], vec![0.0625; 16]);
        assert_eq!(tg.iter().filter(|r| r.iter().any(|x| *x != 0.)).count(), 1);
        let admitted = c.token_ids.to_vec2::<u32>()?[0].clone();
        let target = (0..512u32)
            .find(|id| !admitted.contains(id))
            .ok_or_else(|| invalid("fixture needs omitted target"))?;
        let before = c.token_ids.to_vec2::<u32>()?;
        let loss = w.margin(&c, &[target], 1)?;
        assert!(loss.to_scalar::<f32>()?.is_finite());
        let gradients = loss.backward()?;
        let address = w.margin_components(&c, &[target], 1)?.address_margin;
        let address_grads = address.backward()?;
        assert!(
            address_grads
                .get(q.as_tensor())
                .ok_or_else(|| invalid("address credit absent"))?
                .abs()?
                .sum_all()?
                .to_scalar::<f32>()?
                > 0.
        );
        assert_eq!(
            w.compatibility_scores(q.as_tensor())?
                .i((0, first))?
                .to_scalar::<f32>()?,
            -0.5
        );
        assert_eq!(
            w.compatibility_scores(q.as_tensor())?
                .i((0, target as usize))?
                .to_scalar::<f32>()?,
            ABSENT_SCORE
        );
        assert!(
            gradients
                .get(table.as_tensor())
                .ok_or_else(|| invalid("omitted target credit absent"))?
                .i(target as usize)?
                .abs()?
                .sum_all()?
                .to_scalar::<f32>()?
                > 0.
        );
        assert_eq!(c.token_ids.to_vec2::<u32>()?, before); // No target-injected inference.
        assert_eq!(
            NativeVectorChannel::new(w.clone())
                .loss(q.as_tensor(), &[target], 1)?
                .to_scalar::<f32>()?,
            loss.to_scalar::<f32>()?
        );
        Ok(())
    }
    #[test]
    fn numerical_and_device_boundaries() -> Result<()> {
        let (_, w) = fixture(256, 8, 8)?;
        let dev = w.table.device();
        assert!(w.candidates(&Tensor::full(f32::NAN, (1, 8), dev)?).is_err());
        assert!(w
            .candidates(&Tensor::zeros((1, 7), DType::F32, dev)?)
            .is_err());
        assert!(w
            .candidates(&Tensor::zeros((1, 8), DType::F32, &Device::Cpu)?)
            .is_err());
        assert!(w.encode(&[256]).is_err());
        assert!(w.encode(&[]).is_err());
        Ok(())
    }

    #[test]
    fn device_metrics_keep_token_and_address_bars_distinct() -> Result<()> {
        let (_, w) = fixture(257, 8, 8)?;
        let q = Tensor::zeros((4, 8), DType::F32, w.table.device())?;
        let candidates = w.candidates(&q)?;
        let metrics = w.metrics(&candidates, &[0, 7, 8, 256], 1, 8)?;
        assert_eq!(metrics.rows, 4);
        assert_eq!(metrics.token_margin.to_scalar::<f32>()?, 1.);
        assert_eq!(metrics.address_margin.to_scalar::<f32>()?, 1.);
        assert_eq!(metrics.total_margin.to_scalar::<f32>()?, 2.);
        // Zero query: all address and token scores tie. Admission is cells0..7,
        // shortlist0..7; collision256 is admitted but outside recall@8.
        assert_eq!(metrics.top1_count.to_scalar::<u32>()?, 1);
        assert_eq!(metrics.recall_at_k_count.to_scalar::<u32>()?, 2);
        assert_eq!(metrics.admitted_target_count.to_scalar::<u32>()?, 3);
        assert_eq!(metrics.unviolated_count.to_scalar::<u32>()?, 0);
        assert_eq!(metrics.total_unviolated_count.to_scalar::<u32>()?, 0);

        let dev = w.table.device();
        let table = Tensor::cat(
            &[
                Tensor::zeros((1, 8), DType::F32, dev)?,
                Tensor::full(2f32, (255, 8), dev)?,
            ],
            0,
        )?;
        let separated = NativeVectorWriter::new(
            &table,
            WriterSpec {
                vocabulary: 256,
                width: 8,
                kept_cells: 8,
            },
        )?;
        let query = Tensor::zeros((1, 8), DType::F32, dev)?;
        let metrics = separated.metrics(&separated.candidates(&query)?, &[0], 1, 8)?;
        assert_eq!(metrics.token_margin.to_scalar::<f32>()?, 0.);
        assert_eq!(metrics.address_margin.to_scalar::<f32>()?, 1.);
        assert_eq!(metrics.token_unviolated_count.to_scalar::<u32>()?, 1);
        assert_eq!(metrics.unviolated_count.to_scalar::<u32>()?, 1);
        assert_eq!(metrics.total_unviolated_count.to_scalar::<u32>()?, 0);

        let (_, singleton) = fixture(256, 8, 1)?;
        let singleton_query = Tensor::zeros((1, 8), DType::F32, singleton.table.device())?;
        let only = singleton.candidates(&singleton_query)?;
        assert!(singleton.margin(&only, &[0], 1).is_err());
        assert!(singleton.metrics(&only, &[0], 1, 1).is_err());
        assert!(only.top_token_ids(2).is_err());
        Ok(())
    }

    #[test]
    fn rung0_full_batch_writer_forward_backward_without_updates() -> Result<()> {
        // Exact pinned head shape, independently of a whole-trunk fixture.
        // 6144*128*256 F32 values = 768MiB per materialized vector intermediate;
        // declared retained-graph budget is separate from this 1GiB guard.
        let (table, writer) = fixture(4096, 256, 8)?;
        let dev = writer.table.device();
        let rows = 16 * 384;
        let query = Var::from_tensor(&Tensor::full(0.5f32, (rows, 256), dev)?)?;
        let candidates = writer.candidates(query.as_tensor())?;
        assert_eq!(candidates.raw_scores.dims(), [rows, 128]);
        assert_eq!(
            candidates
                .raw_scores
                .affine(1., 0.5)?
                .abs()?
                .max_all()?
                .to_scalar::<f32>()?,
            0.
        );
        let metrics = writer.metrics(&candidates, &vec![0; rows], 8, 8)?;
        assert_eq!(metrics.rows, rows);
        assert_eq!(metrics.token_margin.to_scalar::<f32>()?, 1.);
        let gradients = metrics.total_margin.backward()?;
        for parameter in [query.as_tensor(), table.as_tensor()] {
            let gradient = gradients
                .get(parameter)
                .ok_or_else(|| invalid("full-shape writer parameter gradient absent"))?;
            assert_eq!(gradient.dims(), parameter.dims());
            assert_eq!(
                gradient.abs()?.le(1.0e6f32)?.min_all()?.to_scalar::<u8>()?,
                1
            );
        }
        // No optimizer exists in this test. GPU checks verify unchanged values.
        assert_eq!(table.abs()?.max_all()?.to_scalar::<f32>()?, 0.);
        assert_eq!(query.eq(0.5f32)?.min_all()?.to_scalar::<u8>()?, 1);
        assert!(writer
            .candidates(&Tensor::zeros((MAX_QUERY_ROWS + 1, 256), DType::F32, dev)?)
            .is_err());
        Ok(())
    }

    #[test]
    fn actual_stack_store_channel_and_artifact_identity() -> Result<()> {
        use crate::geometric_stack::{QuaternionWeights, StackArch, StackConfig, StackModel};
        let dev = Device::new_cuda(0)?;
        let mut config = StackConfig::transformer_control(3);
        config.arch = StackArch::Geometric;
        // Parameter preparation uses the same admitted geometric recurrence as
        // the native trunk; the historical initializer is excluded under D29.
        config.rec_gates = crate::geometric_stack::RecGates::Geometric;
        config.gate = crate::geometric_stack::Gate::Hamilton;
        config.pattern = "r".into();
        config.width = 32;
        config.heads = 4;
        config.mlp_hidden = 64;
        config.vocab_size = 257;
        config.context = 4;
        let mut model = StackModel::new(config, &dev)?; // Parameter preparation only.
        model.set_quaternion_weights(QuaternionWeights::SpiralcoreFbs)?;
        model.set_native_vector_head(8)?;
        assert!(model
            .add_pointer(crate::geometric_stack::PointerConfig::new(128), 0)
            .is_err());
        model.config.pointer = Some(crate::geometric_stack::PointerConfig::new(128));
        assert!(model.native_vector_writer().is_err());
        model.config.pointer = None;
        let writer = model.native_vector_writer()?;
        let channel = model.native_vector_channel()?;
        assert!(model.target_nll(&[0], &[0], 1, 1).is_err());
        assert!(model.next_scores(&[0]).is_err());
        assert!(model.next_scores_with_pointer(&[0]).is_err());
        assert!(model.last_pointer_selection(&[0]).is_err());
        assert_eq!(writer.table_id(), channel.writer().table_id());
        let vectors = model.embed(&[0, 1], 1, 2)?.reshape((2, 32))?;
        assert_eq!(
            vectors.to_vec2::<f32>()?,
            writer.encode(&[0, 1])?.to_vec2::<f32>()?
        );
        assert_eq!(
            model.head(&vectors)?.to_vec2::<f32>()?,
            writer.compatibility_scores(&vectors)?.to_vec2::<f32>()?
        );
        assert_eq!(
            channel.emit(&vectors)?.to_vec1::<u32>()?,
            writer.write(&vectors)?.to_vec1::<u32>()?
        );
        let carried_tokens = channel.compile_tokens(&[7, 7], 0, 9)?;
        assert_eq!(
            carried_tokens
                .iter()
                .map(|t| t.occurrence)
                .collect::<Vec<_>>(),
            vec![0, 1]
        );
        let plan = crate::spiralcore_fbs::ProjectionPlan::new(32, 32)?;
        let queries = Tensor::zeros(&plan.query_shape(), DType::F32, &dev)?;
        let routed = channel.transport(&carried_tokens[0], &queries)?;
        assert_eq!(
            routed.to_vec2::<f32>()?,
            plan.forward(&queries, carried_tokens[0].vector())?
                .to_vec2::<f32>()?
        );
        assert_eq!(
            channel.emit(&routed)?.to_vec1::<u32>()?,
            writer.write(&routed)?.to_vec1::<u32>()?
        );
        let root = std::path::PathBuf::from(
            std::env::var_os("CARGO_TARGET_DIR")
                .ok_or_else(|| invalid("owned artifact directory required"))?,
        )
        .join(format!(
            "vector-artifact-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_err(|e| invalid(e.to_string()))?
                .as_nanos()
        ));
        std::fs::create_dir(&root)?;
        model.save(&root)?;
        let restored = StackModel::load(&root, &dev)?;
        assert_eq!(restored.native_vector_writer()?.spec(), writer.spec());
        assert_eq!(
            restored
                .native_vector_writer()?
                .encode(&[0, 1])?
                .to_vec2::<f32>()?,
            vectors.to_vec2::<f32>()?
        );
        let file = root.join("config.json");
        let original = std::fs::read(&file)?;
        let mut saved: serde_json::Value = serde_json::from_slice(&original)?;
        saved
            .as_object_mut()
            .ok_or_else(|| invalid("config object absent"))?
            .remove("native_vector_head");
        std::fs::write(&file, serde_json::to_vec(&saved)?)?;
        assert!(StackModel::load(&root, &dev).is_err());
        std::fs::write(&file, original)?;
        Ok(())
    }
}
