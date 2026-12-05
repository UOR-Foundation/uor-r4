//! D5-b address assignment with measured co-access and distance (#2657, D38).
//!
//! `cargo xtask d5b-coaccess --artifact T.d11 --dev DIR --train DIR --out DIR`
//!
//! The M1 writer is a parameter memory addressed by a fixed E8-orbit codebook:
//! each of the 4,096 token keys owns one writer row and sits in one of 256
//! cells `a * 16 + b` (orbit roots `a` and `b`, [`spiralcore_orbit_roots`]),
//! and a served step reads only the rows of the `kept_cells` cells its reader
//! opens. This instrument gives that memory the three pieces the D5-b memo
//! (`archive/ops/D5B_ADDRESS_ASSIGNMENT_MEMO.md`) left missing:
//!
//! 1. **The co-access matrix, exported.** `A[k1, k2]` counts the turns of the
//!    public `mw-balp` workload in which keys `k1` and `k2` are both targets: a
//!    turn is a run of consecutive scored positions inside one document, the
//!    rows the M1 panel scores. It is built from TRAIN (to fit) and from DEV
//!    (to measure). The served trace adds `S[c1, c2]`, the steps at which the
//!    served M1 reader opened cells `c1` and `c2` together on DEV.
//! 2. **An objective that uses the distance term.** `J(cell) = Σ_{k1<k2}
//!    A[k1, k2] · D[cell(k1), cell(k2)]`, with `D` the reader's own metric
//!    between cells: the L1 distance of their first roots plus that of their
//!    last roots (`address_distance` in `discrete_d11.rs`). Co-read keys in
//!    nearby cells cost little, so a turn's reads stay in a small neighbourhood
//!    of the board. The memo's same-cell co-access mass is reported beside it.
//! 3. **A solver and the comparison.** Swap moves between keys in different
//!    cells keep every cell's occupancy, so the assignment stays on the same
//!    board at the same quota. Acceptance is integer threshold accepting with a
//!    linearly falling threshold and a fixed seed: no exponential, no floating
//!    point. The solved assignment is fitted on TRAIN only and compared on DEV
//!    with the current M1 assignment and a seeded quota-preserving shuffle.
//!
//! What this is not: the solved assignment is never served. Moving a key to a
//! different cell changes what the reader can admit, so its effect on
//! admission or replies would be a model change that needs its own GPU
//! qualification (CHARTER §3.5). The trace runs the unchanged served artifact
//! on the public DEV split to record which cells it opens; it computes no
//! score. Every quantity is an integer count; means are printed as integer
//! thousandths.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use uor_r4_integer::discrete_d11::{spiralcore_orbit_roots, IntegerDiscreteModel};

/// The board: 16 orbit roots squared.
pub const CELLS: usize = 256;
/// The M1 vocabulary (one writer row per key).
pub const KEYS: usize = 4096;
/// The `<|bos|>` id, which starts every document (`corpus.rs`).
const BOS: u32 = 0;
/// The UORT corpus header length (`corpus.rs`, `UORT_HEADER_BYTES`).
const UORT_HEADER: usize = 64;
/// The causal context the M1 panel reads (`cpu-public-discrete-parity`).
const CONTEXT: usize = 192;

/// One public input: the file under its directory and its SHA-256.
struct Pin {
    file: &'static str,
    sha256: &'static str,
}

/// The two public M1 trunks (`caseyallard/uor-r4-m1-model`, `SHA256SUMS`).
const ARTIFACTS: [(&str, &str); 2] = [
    (
        "t16-frozen-zero-seed1-trunk.d11",
        "04652a3de8e966a23539b04fbd77c7d9872d9f13a541fcb224d48e766e2c147d",
    ),
    (
        "t16-frozen-zero-seed2-trunk.d11",
        "1b49e8bd823a1021e31de55c767111f9cf43807d3e6d007644e49281935877de",
    ),
];
/// Seed 1's DEV admission count, pinned by `cpu-public-discrete-parity`: the
/// trace must reproduce it before any of its matrices is reported.
const SEED1_DEV_ADMITTED: u64 = 9_012;

/// A public `mw-balp` split (`datasets/caseyallard/uor-r4-data`).
struct SplitPin {
    name: &'static str,
    tokens: Pin,
    mask: Pin,
    payload: u64,
    eligible: u64,
}

const DEV: SplitPin = SplitPin {
    name: "dev",
    tokens: Pin {
        file: "tokens.u16",
        sha256: "0919e90f953e988edf05cbb8a69e24bafda0cb8b8ddbbb5d1e9d808c81a6555b",
    },
    mask: Pin {
        file: "response_mask.u8",
        sha256: "a838bb1a67e96572cb10a86b5a3587dda25f0190eaf85133026e04c281afb078",
    },
    payload: 42_856,
    eligible: 14_287,
};

const TRAIN: SplitPin = SplitPin {
    name: "train",
    tokens: Pin {
        file: "tokens.u16",
        sha256: "3dee858f84b750f507ceb3dc3f393711741950954735efaaf61bf704c017a4c8",
    },
    mask: Pin {
        file: "response_mask.u8",
        sha256: "b5e7352d67d6883a833155a5fd397a03f6d4f1b2649e3d4ec3e2ea7d95b949e3",
    },
    payload: 7_512_797,
    eligible: 2_425_925,
};

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for byte in digest {
        let _ = write!(out, "{byte:02x}");
    }
    out
}

fn read_pinned(path: &Path, sha256: &str) -> Result<Vec<u8>, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let got = sha256_hex(&bytes);
    if got != sha256 {
        return Err(format!(
            "{}: SHA-256 {got} is not the pinned public input {sha256}",
            path.display()
        ));
    }
    Ok(bytes)
}

/// A scored corpus: its tokens, document starts and eligible target positions,
/// admitted by the same rules as `uor_r4_discrete::corpus::PreparedCorpus`.
pub struct Corpus {
    pub tokens: Vec<u32>,
    pub documents: Vec<usize>,
    pub eligible: Vec<usize>,
}

impl Corpus {
    /// Parse a UORT corpus and its mask: the 64-byte header (`UORT`, version 1,
    /// payload count, vocabulary, zero reserve), a binary mask of payload length,
    /// a leading `<|bos|>`, and every eligible target `p > 0`, not `<|bos|>`,
    /// mask 1.
    pub fn parse(bytes: &[u8], mask: &[u8], payload: u64, eligible: u64) -> Result<Self, String> {
        if bytes.len() < UORT_HEADER || &bytes[..4] != b"UORT" {
            return Err("corpus: not a UORT file".into());
        }
        let u32_at = |at: usize| {
            u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
        };
        let mut count = [0u8; 8];
        count.copy_from_slice(&bytes[8..16]);
        let count = u64::from_le_bytes(count);
        if u32_at(4) != 1
            || u32_at(16) as usize != KEYS
            || bytes[20..UORT_HEADER].iter().any(|&b| b != 0)
        {
            return Err("corpus: UORT version, vocabulary or reserved header differs".into());
        }
        if count != payload || bytes.len() as u64 != UORT_HEADER as u64 + 2 * count {
            return Err(format!(
                "corpus: payload {count} is not the pinned {payload}"
            ));
        }
        if mask.len() as u64 != count || mask.iter().any(|&m| m > 1) {
            return Err("corpus: the mask is not binary or not of payload length".into());
        }
        let tokens: Vec<u32> = bytes[UORT_HEADER..]
            .chunks_exact(2)
            .map(|w| u32::from(u16::from_le_bytes([w[0], w[1]])))
            .collect();
        if tokens.first() != Some(&BOS) || tokens.iter().any(|&t| t as usize >= KEYS) {
            return Err(
                "corpus: does not start at <|bos|> or holds an id past the vocabulary".into(),
            );
        }
        let documents: Vec<usize> = (0..tokens.len()).filter(|&p| tokens[p] == BOS).collect();
        let positions: Vec<usize> = (1..tokens.len())
            .filter(|&p| tokens[p] != BOS && mask[p] == 1)
            .collect();
        if positions.len() as u64 != eligible {
            return Err(format!(
                "corpus: {} eligible targets, not the pinned {eligible}",
                positions.len()
            ));
        }
        Ok(Self {
            tokens,
            documents,
            eligible: positions,
        })
    }

    /// The document start at or before `position`.
    fn document_start(&self, position: usize) -> usize {
        let at = self.documents.partition_point(|&start| start <= position);
        self.documents[at - 1]
    }

    /// The turns: maximal runs of consecutive eligible positions, as index
    /// ranges into `eligible`. A run never crosses a document: every document
    /// starts at a `<|bos|>`, which is never eligible, so its position is a gap.
    pub fn turns(&self) -> Vec<std::ops::Range<usize>> {
        let mut turns = Vec::new();
        let mut start = 0usize;
        for i in 1..=self.eligible.len() {
            let breaks = i == self.eligible.len() || self.eligible[i] != self.eligible[i - 1] + 1;
            if breaks {
                turns.push(start..i);
                start = i;
            }
        }
        turns
    }

    /// The distinct target keys of one turn, ascending.
    pub fn turn_keys(&self, turn: std::ops::Range<usize>) -> Vec<u16> {
        let mut keys: Vec<u16> = self.eligible[turn]
            .iter()
            .map(|&p| self.tokens[p] as u16)
            .collect();
        keys.sort_unstable();
        keys.dedup();
        keys
    }

    /// One turn's target ids in order: the reply as written.
    pub fn turn_targets(&self, turn: std::ops::Range<usize>) -> Vec<u32> {
        self.eligible[turn]
            .iter()
            .map(|&p| self.tokens[p])
            .collect()
    }

    /// The causal window the M1 panel reads for the target at `position`: up to
    /// `CONTEXT` tokens before it, inside its document.
    fn window(&self, position: usize) -> &[u32] {
        let start = position
            .saturating_sub(CONTEXT)
            .max(self.document_start(position));
        &self.tokens[start..position]
    }
}

/// A symmetric co-access matrix over `n` indices, kept as its strictly upper
/// triangle `(i, j, count)` with `i < j`, ascending, and as adjacency lists.
pub struct CoAccess {
    pub n: usize,
    pub entries: Vec<(u16, u16, u32)>,
    adjacency: Vec<Vec<(u16, u32)>>,
}

impl CoAccess {
    /// Count every pair of distinct indices inside each group (each group's
    /// indices distinct and ascending).
    pub fn from_groups<'a>(n: usize, groups: impl Iterator<Item = &'a [u16]>) -> Self {
        let mut counts: HashMap<u32, u32> = HashMap::new();
        for group in groups {
            for (x, &i) in group.iter().enumerate() {
                for &j in &group[x + 1..] {
                    *counts
                        .entry((u32::from(i) << 16) | u32::from(j))
                        .or_insert(0) += 1;
                }
            }
        }
        let mut entries: Vec<(u16, u16, u32)> = counts
            .into_iter()
            .map(|(key, count)| ((key >> 16) as u16, key as u16, count))
            .collect();
        entries.sort_unstable();
        Self::from_entries(n, entries)
    }

    fn from_entries(n: usize, entries: Vec<(u16, u16, u32)>) -> Self {
        let mut adjacency = vec![Vec::new(); n];
        for &(i, j, count) in &entries {
            adjacency[i as usize].push((j, count));
            adjacency[j as usize].push((i, count));
        }
        Self {
            n,
            entries,
            adjacency,
        }
    }

    /// The total co-access mass `Σ A`.
    pub fn mass(&self) -> u64 {
        self.entries.iter().map(|&(_, _, c)| u64::from(c)).sum()
    }

    /// The export: `UORD5BCA`, version 1, `n`, the entry count, then each
    /// `(i u16, j u16, count u32)` little-endian, ascending.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(24 + 8 * self.entries.len());
        out.extend_from_slice(b"UORD5BCA");
        out.extend_from_slice(&1u32.to_le_bytes());
        out.extend_from_slice(&(self.n as u32).to_le_bytes());
        out.extend_from_slice(&(self.entries.len() as u64).to_le_bytes());
        for &(i, j, c) in &self.entries {
            out.extend_from_slice(&i.to_le_bytes());
            out.extend_from_slice(&j.to_le_bytes());
            out.extend_from_slice(&c.to_le_bytes());
        }
        out
    }
}

/// `D[c1, c2]`: the L1 distance between the cells' first roots plus that
/// between their last roots, the metric the M1 reader ranks cells by.
pub fn cell_distances() -> Vec<u32> {
    let roots = spiralcore_orbit_roots();
    let l1 = |a: usize, b: usize| -> u32 {
        roots[a]
            .iter()
            .zip(&roots[b])
            .map(|(&x, &y)| (i32::from(x) - i32::from(y)).unsigned_abs())
            .sum()
    };
    let mut d = vec![0u32; CELLS * CELLS];
    for c1 in 0..CELLS {
        for c2 in 0..CELLS {
            d[c1 * CELLS + c2] = l1(c1 >> 4, c2 >> 4) + l1(c1 & 15, c2 & 15);
        }
    }
    d
}

/// `J = Σ_{k1<k2} A[k1, k2] · D[cell(k1), cell(k2)]`.
pub fn objective(a: &CoAccess, cells: &[u8], d: &[u32]) -> u64 {
    a.entries
        .iter()
        .map(|&(i, j, c)| {
            u64::from(c)
                * u64::from(
                    d[usize::from(cells[i as usize]) * CELLS + usize::from(cells[j as usize])],
                )
        })
        .sum()
}

/// The memo's collision cost: co-access mass between keys in the same cell.
pub fn same_cell_mass(a: &CoAccess, cells: &[u8]) -> u64 {
    a.entries
        .iter()
        .filter(|&&(i, j, _)| cells[i as usize] == cells[j as usize])
        .map(|&(_, _, c)| u64::from(c))
        .sum()
}

/// The change in `J` from swapping the cells of keys `x` and `y`.
pub fn swap_delta(a: &CoAccess, cells: &[u8], d: &[u32], x: usize, y: usize) -> i64 {
    let (cx, cy) = (usize::from(cells[x]), usize::from(cells[y]));
    if cx == cy {
        return 0;
    }
    let mut delta = 0i64;
    for (key, from, to) in [(x, cx, cy), (y, cy, cx)] {
        let other = if key == x { y } else { x };
        for &(n, c) in &a.adjacency[key] {
            let n = n as usize;
            if n == other {
                continue; // D is symmetric: the pair's own term is unchanged.
            }
            let cn = usize::from(cells[n]);
            delta +=
                i64::from(c) * (i64::from(d[to * CELLS + cn]) - i64::from(d[from * CELLS + cn]));
        }
    }
    delta
}

/// SplitMix64, the deterministic stream every seeded step below draws from.
pub struct SplitMix(u64);

impl SplitMix {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    /// A uniform index below `n` (`n > 0`), by rejection so no index is favoured.
    pub fn below(&mut self, n: usize) -> usize {
        let n = n as u64;
        let zone = u64::MAX - (u64::MAX % n);
        loop {
            let v = self.next();
            if v < zone {
                return (v % n) as usize;
            }
        }
    }
}

/// The seeded quota-preserving control: the current cell labels permuted
/// across keys (Fisher-Yates), so each cell keeps its occupancy.
pub fn shuffled(cells: &[u8], seed: u64) -> Vec<u8> {
    let mut out = cells.to_vec();
    let mut rng = SplitMix::new(seed);
    for i in (1..out.len()).rev() {
        out.swap(i, rng.below(i + 1));
    }
    out
}

/// The solver's record: the best assignment found and its trajectory.
pub struct Solve {
    pub cells: Vec<u8>,
    pub start: u64,
    pub best: u64,
    pub threshold0: i64,
    pub accepted: u64,
    pub improving: u64,
}

/// Integer threshold accepting from `start`: `iterations` random swaps between
/// keys in different cells, each accepted when its change in `J` is at most a
/// threshold that falls linearly from `threshold0` to zero. `threshold0` is the
/// median positive change over `iterations / 64` (at least 1,024) sampled
/// swaps from the start. Returns the lowest-`J` assignment visited.
pub fn solve(a: &CoAccess, start: &[u8], d: &[u32], iterations: u64, seed: u64) -> Solve {
    let mut cells = start.to_vec();
    let mut rng = SplitMix::new(seed);
    let n = cells.len();
    let draw = |rng: &mut SplitMix, cells: &[u8]| loop {
        let (x, y) = (rng.below(n), rng.below(n));
        if cells[x] != cells[y] {
            return (x, y);
        }
    };
    let samples = (iterations / 64).max(1024);
    let mut uphill: Vec<i64> = (0..samples)
        .map(|_| {
            let (x, y) = draw(&mut rng, &cells);
            swap_delta(a, &cells, d, x, y)
        })
        .filter(|&delta| delta > 0)
        .collect();
    uphill.sort_unstable();
    let threshold0 = uphill.get(uphill.len() / 2).copied().unwrap_or(0);

    let start_j = objective(a, &cells, d);
    let (mut current, mut best) = (start_j, start_j);
    let mut best_cells = cells.clone();
    let (mut accepted, mut improving) = (0u64, 0u64);
    for i in 0..iterations {
        let threshold = (i128::from(threshold0) * i128::from(iterations - i)
            / i128::from(iterations.max(1))) as i64;
        let (x, y) = draw(&mut rng, &cells);
        let delta = swap_delta(a, &cells, d, x, y);
        if delta <= threshold {
            cells.swap(x, y);
            current = (current as i64 + delta) as u64;
            accepted += 1;
            if current < best {
                best = current;
                best_cells.copy_from_slice(&cells);
                improving += 1;
            }
        }
    }
    Solve {
        cells: best_cells,
        start: start_j,
        best,
        threshold0,
        accepted,
        improving,
    }
}

/// `num / den` in integer thousandths, rounded half up.
pub fn milli(num: u64, den: u64) -> u64 {
    if den == 0 {
        return 0;
    }
    (u128::from(num) * 1000 + u128::from(den) / 2).div_euclid(u128::from(den)) as u64
}

/// Each cell's occupancy under an assignment.
pub fn occupancy(cells: &[u8]) -> Vec<u32> {
    let mut count = vec![0u32; CELLS];
    for &c in cells {
        count[usize::from(c)] += 1;
    }
    count
}

/// One assignment's measurement on a workload: `J`, the same-cell mass and the
/// distinct cells (and writer rows) holding each turn's keys.
fn measure(a: &CoAccess, turn_keys: &[Vec<u16>], cells: &[u8], d: &[u32]) -> Value {
    let rows = occupancy(cells);
    let (mut touched, mut row_sum) = (0u64, 0u64);
    let mut seen = [false; CELLS];
    for keys in turn_keys {
        let mut cells_here = Vec::new();
        for &k in keys {
            let c = usize::from(cells[k as usize]);
            if !seen[c] {
                seen[c] = true;
                cells_here.push(c);
            }
        }
        touched += cells_here.len() as u64;
        row_sum += cells_here.iter().map(|&c| u64::from(rows[c])).sum::<u64>();
        for c in cells_here {
            seen[c] = false;
        }
    }
    let turns = turn_keys.len() as u64;
    json!({
        "objective_j": objective(a, cells, d),
        "same_cell_mass": same_cell_mass(a, cells),
        "cells_per_turn_milli": milli(touched, turns),
        "writer_rows_per_turn_milli": milli(row_sum, turns),
    })
}

/// The served trace on DEV: at each scored row, the cells the unchanged
/// artifact's reader opens. Returns the per-step co-open matrix over cells,
/// the target-admitted count, the writer rows read per step and the distinct
/// cells opened per turn.
struct Served {
    coopen: CoAccess,
    rows: u64,
    admitted: u64,
    writer_rows: u64,
    turn_cells: u64,
    turns: u64,
}

fn trace(
    model: &IntegerDiscreteModel,
    dev: &Corpus,
    turns: &[std::ops::Range<usize>],
) -> Result<Served, String> {
    let cells = model.cells();
    let occupancy = {
        let mut count = vec![0u64; CELLS];
        for &c in cells {
            count[c as usize] += 1;
        }
        count
    };
    let mut opened: Vec<Vec<u16>> = Vec::with_capacity(dev.eligible.len());
    let (mut admitted, mut writer_rows, mut turn_cells) = (0u64, 0u64, 0u64);
    for turn in turns {
        let mut union = [false; CELLS];
        for &position in &dev.eligible[turn.clone()] {
            let evaluation = model
                .evaluate_prefix(dev.window(position))
                .map_err(|e| format!("served row at {position}: {e}"))?;
            let target_cell = cells[dev.tokens[position] as usize];
            admitted += u64::from(evaluation.admitted_cells.contains(&target_cell));
            writer_rows += evaluation
                .admitted_cells
                .iter()
                .map(|&c| occupancy[c as usize])
                .sum::<u64>();
            let mut step: Vec<u16> = evaluation
                .admitted_cells
                .iter()
                .map(|&c| c as u16)
                .collect();
            for &c in &step {
                union[c as usize] = true;
            }
            step.sort_unstable();
            opened.push(step);
        }
        turn_cells += union.iter().filter(|&&u| u).count() as u64;
    }
    Ok(Served {
        coopen: CoAccess::from_groups(CELLS, opened.iter().map(Vec::as_slice)),
        rows: opened.len() as u64,
        admitted,
        writer_rows,
        turn_cells,
        turns: turns.len() as u64,
    })
}

fn load_split(dir: &Path, pin: &SplitPin) -> Result<(Corpus, Value), String> {
    let tokens = read_pinned(&dir.join(pin.tokens.file), pin.tokens.sha256)?;
    let mask = read_pinned(&dir.join(pin.mask.file), pin.mask.sha256)?;
    let corpus = Corpus::parse(&tokens, &mask, pin.payload, pin.eligible)?;
    let binding = json!({
        "split": pin.name,
        "tokens_sha256": pin.tokens.sha256,
        "mask_sha256": pin.mask.sha256,
        "payload_tokens": pin.payload,
        "eligible_targets": pin.eligible,
        "documents": corpus.documents.len(),
    });
    Ok((corpus, binding))
}

struct Args {
    artifact: PathBuf,
    dev: PathBuf,
    train: PathBuf,
    out: PathBuf,
    iterations: u64,
    seed: u64,
}

fn parse_args(args: &[String]) -> Result<Args, String> {
    let usage = "usage: cargo xtask d5b-coaccess --artifact T.d11 --dev DIR --train DIR --out DIR [--iterations N] [--seed N]";
    let mut map: HashMap<&str, &str> = HashMap::new();
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        let value = it
            .next()
            .ok_or_else(|| format!("{flag} needs a value\n{usage}"))?;
        map.insert(flag.as_str(), value.as_str());
    }
    let path = |flag: &str| {
        map.get(flag)
            .map(PathBuf::from)
            .ok_or_else(|| format!("missing {flag}\n{usage}"))
    };
    let number = |flag: &str, default: u64| -> Result<u64, String> {
        map.get(flag).map_or(Ok(default), |v| {
            v.parse::<u64>().map_err(|e| format!("{flag}: {e}"))
        })
    };
    for flag in map.keys() {
        if ![
            "--artifact",
            "--dev",
            "--train",
            "--out",
            "--iterations",
            "--seed",
        ]
        .contains(flag)
        {
            return Err(format!("unknown flag {flag}\n{usage}"));
        }
    }
    Ok(Args {
        artifact: path("--artifact")?,
        dev: path("--dev")?,
        train: path("--train")?,
        out: path("--out")?,
        iterations: number("--iterations", 4_000_000)?.max(1),
        seed: number("--seed", 2657)?,
    })
}

fn write_export(out: &Path, name: &str, bytes: &[u8]) -> Result<Value, String> {
    let path = out.join(name);
    std::fs::write(&path, bytes).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(json!({ "file": name, "bytes": bytes.len(), "sha256": sha256_hex(bytes) }))
}

pub fn run(_root: &Path, args: &[String]) -> Result<(), String> {
    let args = parse_args(args)?;
    let name = args
        .artifact
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or("artifact: no file name")?;
    let (_, artifact_sha) = ARTIFACTS
        .iter()
        .find(|(file, _)| *file == name)
        .ok_or_else(|| format!("artifact: {name} is not one of the public M1 trunks"))?;
    let artifact = read_pinned(&args.artifact, artifact_sha)?;
    let model =
        IntegerDiscreteModel::from_bytes(&artifact).map_err(|e| format!("artifact: {e}"))?;
    let shape = model.shape();
    if shape.vocabulary as usize != KEYS
        || model.cells().len() != KEYS
        || model.cells().iter().any(|&c| c as usize >= CELLS)
    {
        return Err("artifact: not a 4,096-key writer on the 256-cell board".into());
    }
    let current: Vec<u8> = model.cells().iter().map(|&c| c as u8).collect();

    let (dev, dev_binding) = load_split(&args.dev, &DEV)?;
    let (train, train_binding) = load_split(&args.train, &TRAIN)?;
    let dev_turns = dev.turns();
    let train_turns = train.turns();
    let dev_keys: Vec<Vec<u16>> = dev_turns.iter().map(|t| dev.turn_keys(t.clone())).collect();
    let train_keys: Vec<Vec<u16>> = train_turns
        .iter()
        .map(|t| train.turn_keys(t.clone()))
        .collect();
    let a_train = CoAccess::from_groups(KEYS, train_keys.iter().map(Vec::as_slice));
    let a_dev = CoAccess::from_groups(KEYS, dev_keys.iter().map(Vec::as_slice));
    // Most DEV replies also occur word for word in TRAIN, which the solver is
    // fitted on. The DEV turns whose reply never occurs there are the unseen read.
    let train_replies: std::collections::HashSet<Vec<u32>> = train_turns
        .iter()
        .map(|t| train.turn_targets(t.clone()))
        .collect();
    let novel_keys: Vec<Vec<u16>> = dev_turns
        .iter()
        .zip(&dev_keys)
        .filter(|(t, _)| !train_replies.contains(&dev.turn_targets((*t).clone())))
        .map(|(_, keys)| keys.clone())
        .collect();
    let a_novel = CoAccess::from_groups(KEYS, novel_keys.iter().map(Vec::as_slice));

    let served = trace(&model, &dev, &dev_turns)?;
    if served.rows != DEV.eligible {
        return Err(format!("trace: {} rows, not {}", served.rows, DEV.eligible));
    }
    if name == ARTIFACTS[0].0 && served.admitted != SEED1_DEV_ADMITTED {
        return Err(format!(
            "trace: seed 1 admitted {} DEV targets, not the pinned {SEED1_DEV_ADMITTED}; the trace is not the served path",
            served.admitted
        ));
    }

    let d = cell_distances();
    let solve = solve(&a_train, &current, &d, args.iterations, args.seed);
    let control = shuffled(&current, args.seed ^ 0x5348_5546_464c_4544);
    if occupancy(&solve.cells) != occupancy(&current) || occupancy(&control) != occupancy(&current)
    {
        return Err("solver: an assignment left the current occupancy".into());
    }

    // A finished output is a record: a rerun goes to a new directory, never over it.
    if args.out.exists() {
        return Err(format!(
            "{}: already exists; write each run to a new directory",
            args.out.display()
        ));
    }
    std::fs::create_dir_all(&args.out).map_err(|e| format!("{}: {e}", args.out.display()))?;
    let exports = json!({
        "workload_train": write_export(&args.out, "coaccess-workload-train.bin", &a_train.to_bytes())?,
        "workload_dev": write_export(&args.out, "coaccess-workload-dev.bin", &a_dev.to_bytes())?,
        "served_dev_cells": write_export(&args.out, "coaccess-served-dev-cells.bin", &served.coopen.to_bytes())?,
        "solved_assignment": write_export(&args.out, "assignment-solved.u8", &solve.cells)?,
    });
    let occupancy_current = occupancy(&current);
    let moved = current
        .iter()
        .zip(&solve.cells)
        .filter(|(a, b)| a != b)
        .count();
    let receipt = json!({
        "schema": "uor-r4.d5b-coaccess/1",
        "issue": 2657,
        "artifact": { "file": name, "sha256": artifact_sha, "kept_cells": shape.kept_cells, "blocks": shape.blocks },
        "inputs": [train_binding, dev_binding],
        "turn_rule": "a maximal run of consecutive eligible target positions (a <|bos|> is never eligible, so a run stays in one document)",
        "novel_rule": "a DEV turn whose reply (its target ids in order) is not the reply of any TRAIN turn",
        "distance_rule": "D[c1,c2] = L1(root[c1>>4], root[c2>>4]) + L1(root[c1&15], root[c2&15]), the M1 reader's cell metric",
        "board": {
            "cells": CELLS,
            "keys": KEYS,
            "occupied_cells": occupancy_current.iter().filter(|&&c| c > 0).count(),
            "occupancy_min": occupancy_current.iter().filter(|&&c| c > 0).min(),
            "occupancy_max": occupancy_current.iter().max(),
        },
        "workload": {
            "train_turns": train_turns.len(),
            "dev_turns": dev_turns.len(),
            "train_pairs": a_train.entries.len(),
            "train_mass": a_train.mass(),
            "dev_pairs": a_dev.entries.len(),
            "dev_mass": a_dev.mass(),
            "dev_turns_verbatim_in_train": dev_turns.len() - novel_keys.len(),
            "dev_turns_novel": novel_keys.len(),
            "dev_novel_mass": a_novel.mass(),
        },
        "served_dev": {
            "rows": served.rows,
            "target_admitted": served.admitted,
            "writer_rows_per_step_milli": milli(served.writer_rows, served.rows),
            "cells_opened_per_turn_milli": milli(served.turn_cells, served.turns),
            "coopen_pairs": served.coopen.entries.len(),
        },
        "solver": {
            "fit_on": "train",
            "rule": "swap two keys in different cells; accept when the change in J is at most a threshold falling linearly to 0",
            "iterations": args.iterations,
            "seed": args.seed,
            "threshold0": solve.threshold0,
            "accepted": solve.accepted,
            "improving": solve.improving,
            "train_j_start": solve.start,
            "train_j_best": solve.best,
            "keys_moved": moved,
        },
        "comparison_dev": {
            "current": measure(&a_dev, &dev_keys, &current, &d),
            "solved": measure(&a_dev, &dev_keys, &solve.cells, &d),
            "shuffled_control": measure(&a_dev, &dev_keys, &control, &d),
        },
        "comparison_dev_novel": {
            "current": measure(&a_novel, &novel_keys, &current, &d),
            "solved": measure(&a_novel, &novel_keys, &solve.cells, &d),
            "shuffled_control": measure(&a_novel, &novel_keys, &control, &d),
        },
        "comparison_train": {
            "current": measure(&a_train, &train_keys, &current, &d),
            "solved": measure(&a_train, &train_keys, &solve.cells, &d),
            "shuffled_control": measure(&a_train, &train_keys, &control, &d),
        },
        "exports": exports,
        "not_measured": "the solved assignment is never served: its effect on admission, top-1 or replies needs a model change and its own GPU qualification",
    });
    let text = serde_json::to_string_pretty(&receipt).map_err(|e| e.to_string())?;
    let path = args.out.join("receipt.json");
    std::fs::write(&path, format!("{text}\n")).map_err(|e| format!("{}: {e}", path.display()))?;
    println!("{text}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn uort(tokens: &[u16]) -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"UORT");
        bytes.extend_from_slice(&1u32.to_le_bytes());
        bytes.extend_from_slice(&(tokens.len() as u64).to_le_bytes());
        bytes.extend_from_slice(&(KEYS as u32).to_le_bytes());
        bytes.resize(UORT_HEADER, 0);
        for &t in tokens {
            bytes.extend_from_slice(&t.to_le_bytes());
        }
        bytes
    }

    #[test]
    fn turns_break_at_gaps_and_documents() {
        // Document 1 scores positions 2 and 3 (one turn); document 2 scores 6 and 7 (a second).
        let tokens = [0u16, 5, 6, 7, 8, 0, 9, 9];
        let mask = [0u8, 0, 1, 1, 0, 0, 1, 1];
        let corpus = Corpus::parse(&uort(&tokens), &mask, 8, 4).expect("fixture");
        assert_eq!(corpus.eligible, vec![2, 3, 6, 7]);
        let turns = corpus.turns();
        assert_eq!(turns, vec![0..2, 2..4]);
        assert_eq!(corpus.turn_keys(turns[1].clone()), vec![9]);
        assert_eq!(corpus.window(7), &[0, 9]);
    }

    #[test]
    fn a_masked_bos_is_never_eligible_so_documents_split_turns() {
        // The mask selects the <|bos|> at 2, but it is not eligible: the gap it
        // leaves is what splits the two documents' targets into two turns.
        let tokens = [0u16, 5, 0, 6];
        let mask = [0u8, 1, 1, 1];
        let corpus = Corpus::parse(&uort(&tokens), &mask, 4, 2).expect("fixture");
        assert_eq!(corpus.eligible, vec![1, 3]);
        assert_eq!(corpus.turns(), vec![0..1, 1..2]);
    }

    #[test]
    fn corpus_refuses_wrong_counts_and_headers() {
        let tokens = [0u16, 5, 6];
        let mask = [0u8, 1, 1];
        assert!(Corpus::parse(&uort(&tokens), &mask, 3, 1).is_err());
        assert!(Corpus::parse(&uort(&tokens), &mask, 4, 2).is_err());
        let mut bad = uort(&tokens);
        bad[0] = b'X';
        assert!(Corpus::parse(&bad, &mask, 3, 2).is_err());
        assert!(Corpus::parse(&uort(&[5, 0, 6]), &mask, 3, 2).is_err());
    }

    #[test]
    fn coaccess_counts_each_pair_once_per_group() {
        let groups: Vec<Vec<u16>> = vec![vec![1, 2, 3], vec![1, 3], vec![2]];
        let a = CoAccess::from_groups(4, groups.iter().map(Vec::as_slice));
        assert_eq!(a.entries, vec![(1, 2, 1), (1, 3, 2), (2, 3, 1)]);
        assert_eq!(a.mass(), 4);
        let bytes = a.to_bytes();
        assert_eq!(&bytes[..8], b"UORD5BCA");
        assert_eq!(bytes.len(), 24 + 8 * 3);
    }

    #[test]
    fn distance_is_a_symmetric_metric_with_zero_diagonal() {
        let d = cell_distances();
        for c1 in 0..CELLS {
            assert_eq!(d[c1 * CELLS + c1], 0);
            for c2 in 0..CELLS {
                assert_eq!(d[c1 * CELLS + c2], d[c2 * CELLS + c1]);
                if c1 != c2 {
                    assert!(d[c1 * CELLS + c2] > 0, "distinct roots differ");
                }
            }
        }
    }

    fn fixture() -> (CoAccess, Vec<u8>) {
        let mut rng = SplitMix::new(7);
        let groups: Vec<Vec<u16>> = (0..200)
            .map(|_| {
                let mut g: Vec<u16> = (0..6).map(|_| rng.below(64) as u16).collect();
                g.sort_unstable();
                g.dedup();
                g
            })
            .collect();
        let a = CoAccess::from_groups(64, groups.iter().map(Vec::as_slice));
        let cells: Vec<u8> = (0..64).map(|k| (k % 16 * 17) as u8).collect();
        (a, cells)
    }

    #[test]
    fn swap_delta_equals_the_recomputed_objective() {
        let (a, mut cells) = fixture();
        let d = cell_distances();
        let mut rng = SplitMix::new(11);
        for _ in 0..500 {
            let (x, y) = (rng.below(64), rng.below(64));
            let before = objective(&a, &cells, &d) as i64;
            let delta = swap_delta(&a, &cells, &d, x, y);
            cells.swap(x, y);
            assert_eq!(objective(&a, &cells, &d) as i64 - before, delta);
        }
    }

    #[test]
    fn solver_is_deterministic_keeps_occupancy_and_never_worsens() {
        let (a, cells) = fixture();
        let d = cell_distances();
        let one = solve(&a, &cells, &d, 20_000, 3);
        let two = solve(&a, &cells, &d, 20_000, 3);
        assert_eq!(one.cells, two.cells);
        assert_eq!(occupancy(&one.cells), occupancy(&cells));
        assert!(one.best <= one.start);
        assert_eq!(objective(&a, &one.cells, &d), one.best);
        assert!(one.best < one.start, "the fixture has room to improve");
    }

    #[test]
    fn shuffled_control_keeps_occupancy_and_moves_keys() {
        let (_, cells) = fixture();
        let control = shuffled(&cells, 5);
        assert_eq!(occupancy(&control), occupancy(&cells));
        assert_ne!(control, cells);
        assert_eq!(control, shuffled(&cells, 5));
    }

    #[test]
    fn same_cell_mass_and_milli() {
        let groups: Vec<Vec<u16>> = vec![vec![0, 1], vec![0, 2]];
        let a = CoAccess::from_groups(3, groups.iter().map(Vec::as_slice));
        assert_eq!(same_cell_mass(&a, &[4, 4, 9]), 1);
        assert_eq!(milli(2, 3), 667);
        assert_eq!(milli(1, 0), 0);
    }
}
