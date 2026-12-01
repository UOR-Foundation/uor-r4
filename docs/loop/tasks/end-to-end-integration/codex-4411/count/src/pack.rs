use crate::{authentic, new_writer, require, sha, tape, write_json, Result, ORDERS};
use serde::{Deserialize, Serialize};
use std::{
    cmp::Ordering,
    collections::{BTreeMap, BinaryHeap},
    fs::{self, File},
    io::{BufReader, Read, Write},
    path::Path,
};

const TIER_ROWS: [usize; 9] = [1, 4068, 182110, 141634, 98056, 60700, 43956, 34451, 46296];
const TABLE: usize = 21_734_384;
const TABLE_MANIFEST: usize = 358;
const TOKENIZER: usize = 265_393;
const DEPLOY: usize = 22_000_135;
const TOKENIZER_SHA: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const BASE_SHA: &str = "5ea5a3de2b1edc49edbc2a36c3b64db62ba210bba5e136bcb98405d1d1f7dca7";
const BASE_BYTES: u64 = 60_072_266_299;
const BASE_MASS: [u64; 9] = [
    231237104, 231237104, 231095563, 230812481, 230246317, 229113945, 227977328, 226830208,
    222163222,
];
const MERGE_SCHEMA: &str = "uor-r4.4411-count-merge/1";
const DELTA_SCHEMA: &str = "uor-r4.4411-count-scaled-delta/1";

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
struct Key {
    tier: usize,
    suffix: [u16; 64],
    id: u16,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Cell {
    key: Key,
    count: u64,
}

impl Cell {
    fn same_suffix(self, other: Self) -> bool {
        self.key.tier == other.key.tier && self.key.suffix == other.key.suffix
    }

    fn read(input: &mut impl Read, tier: usize) -> Result<Self> {
        let depth = ORDERS[tier];
        let end = depth * 2;
        let mut bytes = [0_u8; 138];
        input.read_exact(&mut bytes[..end + 10])?;
        let mut suffix = [0_u16; 64];
        for (id, bytes) in suffix.iter_mut().zip(bytes[..end].chunks_exact(2)) {
            *id = u16::from_le_bytes(bytes.try_into()?);
        }
        let id = u16::from_le_bytes(bytes[end..end + 2].try_into()?);
        let count = u64::from_le_bytes(bytes[end + 2..end + 10].try_into()?);
        require(
            count > 0 && (1..4096).contains(&id) && suffix.iter().all(|&id| id < 4096),
            "invalid candidate count or original ID",
        )?;
        Ok(Self {
            key: Key { tier, suffix, id },
            count,
        })
    }

    fn write(self, out: &mut impl Write, include_order: bool) -> Result<()> {
        let depth = ORDERS[self.key.tier];
        let mut bytes = [0_u8; 139];
        bytes[0] = depth as u8;
        let end = 1 + depth * 2;
        for (bytes, id) in bytes[1..end].chunks_exact_mut(2).zip(self.key.suffix) {
            bytes.copy_from_slice(&id.to_le_bytes());
        }
        bytes[end..end + 2].copy_from_slice(&self.key.id.to_le_bytes());
        bytes[end + 2..end + 10].copy_from_slice(&self.count.to_le_bytes());
        out.write_all(&bytes[usize::from(!include_order)..end + 10])?;
        Ok(())
    }
}

struct Candidates {
    input: BufReader<File>,
    previous: Option<Key>,
}

impl Candidates {
    fn open(path: &Path) -> Result<Self> {
        Ok(Self {
            input: BufReader::with_capacity(1024 * 1024, File::open(path)?),
            previous: None,
        })
    }
    fn next(&mut self) -> Result<Option<Cell>> {
        let mut tag = [0_u8];
        if self.input.read(&mut tag)? == 0 {
            return Ok(None);
        }
        let tier = ORDERS
            .binary_search(&usize::from(tag[0]))
            .map_err(|_| "invalid candidate order")?;
        let cell = Cell::read(&mut self.input, tier)?;
        require(
            self.previous.is_none_or(|previous| previous < cell.key),
            "duplicate or unsorted candidate",
        )?;
        self.previous = Some(cell.key);
        Ok(Some(cell))
    }
}

#[derive(Serialize, Deserialize)]
struct Delta {
    schema: String,
    arm: String,
    source_rows_sha256: String,
    source_boundary_sha256: String,
    stock_one_sweep_sha256: String,
    delta_sha256: String,
    sweeps: u64,
    votes: [u64; 9],
}

fn add_to(mass: &mut u64, additional: u64) -> Result<()> {
    *mass = mass.checked_add(additional).ok_or("vote count overflow")?;
    Ok(())
}

#[derive(Deserialize)]
struct Boundary {
    prefix: Vec<u16>,
    target: u16,
}

fn expected_delta(boundaries: &[u8]) -> Result<BTreeMap<Key, u64>> {
    let mut expected = BTreeMap::new();
    for line in std::str::from_utf8(boundaries)?.lines() {
        let Boundary { prefix, target } = serde_json::from_str(line)?;
        require(
            prefix.first() == Some(&0)
                && prefix[1..].iter().all(|id| (2..4096).contains(id))
                && (1..4096).contains(&target),
            "invalid signed next-ID boundary",
        )?;
        for (tier, depth) in ORDERS
            .into_iter()
            .enumerate()
            .take_while(|&(_, d)| d <= prefix.len())
        {
            let mut suffix = [0; 64];
            suffix[..depth].copy_from_slice(&prefix[prefix.len() - depth..]);
            add_to(
                expected
                    .entry(Key {
                        tier,
                        suffix,
                        id: target,
                    })
                    .or_insert(0),
                1,
            )?;
        }
    }
    Ok(expected)
}

pub fn scale(arm: &str, receipt: &Path, cells: &Path, out: &Path) -> Result<()> {
    let (histories, targets, eos, sweeps) = tape::registered(arm)?;
    let (rows_pin, boundaries_pin) = tape::tape_pins(arm)?;
    let source: tape::Receipt = serde_json::from_reader(File::open(receipt)?)?;
    let directory = receipt.parent().ok_or("missing source tape directory")?;
    require(
        source.schema == tape::SCHEMA
            && source.arm == arm
            && source.histories == histories
            && source.supervised_targets_per_sweep == targets
            && source.supervised_eos_per_sweep == eos
            && source.sweeps == sweeps
            && source.votes_per_sweep[0] == targets
            && source.shard_sha256 == rows_pin
            && source.boundaries_sha256 == boundaries_pin
            && sha(&directory.join(format!("{arm}.rows")))? == rows_pin,
        "one-sweep receipt failed registered tape checks",
    )?;
    let boundaries = authentic(
        &directory.join(format!("{arm}.boundaries.jsonl")),
        boundaries_pin,
    )?;
    let mut expected = expected_delta(&boundaries)?.into_iter();
    let mut candidates = Candidates::open(cells)?;
    let mut output = new_writer(out)?;
    let mut one_sweep = [0; 9];
    let mut scaled = [0; 9];
    let mut eos_votes = 0;
    while let Some(mut cell) = candidates.next()? {
        require(
            expected.next() == Some((cell.key, cell.count)),
            "stock shard cell differs from the original next-ID boundaries",
        )?;
        add_to(&mut one_sweep[cell.key.tier], cell.count)?;
        if cell.key.tier == 0 && cell.key.id == 1 {
            add_to(&mut eos_votes, cell.count)?;
        }
        cell.count = cell
            .count
            .checked_mul(sweeps)
            .ok_or("scaled vote overflow")?;
        add_to(&mut scaled[cell.key.tier], cell.count)?;
        cell.write(&mut output, true)?;
    }
    output.flush()?;
    require(
        expected.next().is_none() && one_sweep == source.votes_per_sweep && eos_votes == eos as u64,
        "stock shard lost votes or EOS",
    )?;
    write_json(
        &out.with_extension("json"),
        &Delta {
            schema: DELTA_SCHEMA.into(),
            arm: arm.into(),
            source_rows_sha256: source.shard_sha256,
            source_boundary_sha256: source.boundaries_sha256,
            stock_one_sweep_sha256: sha(cells)?,
            delta_sha256: sha(out)?,
            sweeps,
            votes: scaled,
        },
    )?;
    Ok(())
}

#[derive(Serialize, Deserialize)]
struct MergeReceipt {
    schema: String,
    arm: String,
    base_sha256: String,
    deltas: Vec<Delta>,
    merged_sha256: String,
    cells: u64,
    votes: [u64; 9],
}

fn check_sum(paths: &[&Path], merged: &Path) -> Result<(u64, [u64; 9])> {
    let mut input = paths
        .iter()
        .map(|path| Candidates::open(path))
        .collect::<Result<Vec<_>>>()?;
    let mut front = input
        .iter_mut()
        .map(Candidates::next)
        .collect::<Result<Vec<_>>>()?;
    let mut merged = Candidates::open(merged)?;
    let mut cells = 0;
    let mut mass = [0; 9];
    while let Some(key) = front.iter().flatten().map(|cell| cell.key).min() {
        let mut count = 0;
        for (head, reader) in front.iter_mut().zip(&mut input) {
            if let Some(cell) = head.filter(|cell| cell.key == key) {
                add_to(&mut count, cell.count)?;
                *head = reader.next()?;
            }
        }
        require(
            merged.next()? == Some(Cell { key, count }),
            "global CUDA stream differs from the exact sorted input sum",
        )?;
        add_to(&mut mass[key.tier], count)?;
        cells += 1;
    }
    require(merged.next()?.is_none(), "unexpected trailing merged cell")?;
    Ok((cells, mass))
}

pub fn check_merge(base: &Path, shards: &Path, combined: &Path, out: &Path) -> Result<()> {
    require(
        base.metadata()?.len() == BASE_BYTES && sha(base)? == BASE_SHA,
        "wrong 4388 full candidate tape",
    )?;
    let list = fs::read_to_string(shards)?
        .lines()
        .map(std::path::PathBuf::from)
        .collect::<Vec<_>>();
    let deltas = list
        .iter()
        .map(|path| {
            let delta: Delta = serde_json::from_reader(File::open(path.with_extension("json"))?)?;
            let (_, targets, _, sweeps) = tape::registered(&delta.arm)?;
            require(
                delta.schema == DELTA_SCHEMA
                    && delta.sweeps == sweeps
                    && delta.votes[0] == targets * sweeps
                    && delta.delta_sha256 == sha(path)?,
                "invalid scaled delta identity",
            )?;
            Ok(delta)
        })
        .collect::<Result<Vec<_>>>()?;
    let roles = deltas
        .iter()
        .map(|delta| delta.arm.as_str())
        .collect::<Vec<_>>();
    let arm = match roles.as_slice() {
        ["crossed"] => "frozen",
        ["crossed", "aligned"] => "aligned",
        ["crossed", "exchanged"] => "exchanged",
        _ => return Err("expected exactly the crossed delta then the selected 4411 delta".into()),
    };
    let paths = std::iter::once(base)
        .chain(list.iter().map(|path| path.as_path()))
        .collect::<Vec<_>>();
    let (cells, votes) = check_sum(&paths, combined)?;
    let mut expected = BASE_MASS;
    for delta in &deltas {
        for (total, added) in expected.iter_mut().zip(delta.votes) {
            add_to(total, added)?;
        }
    }
    require(votes == expected, "merged output has wrong per-order mass")?;
    write_json(
        out,
        &MergeReceipt {
            schema: MERGE_SCHEMA.into(),
            arm: arm.into(),
            base_sha256: BASE_SHA.into(),
            deltas,
            merged_sha256: sha(combined)?,
            cells,
            votes,
        },
    )?;
    Ok(())
}

// The stream orders successors numerically, so an equal-support successor never
// displaces the current winner. The first winner with a suffix is always seen.
fn winners(path: &Path, mut visit: impl FnMut(Cell) -> Result<()>) -> Result<()> {
    let mut input = Candidates::open(path)?;
    let mut best: Option<Cell> = None;
    while let Some(cell) = input.next()? {
        if let Some(previous) = best {
            if previous.same_suffix(cell) {
                if cell.count > previous.count {
                    best = Some(cell);
                }
                continue;
            }
            visit(previous)?;
        }
        best = Some(cell);
    }
    if let Some(last) = best {
        visit(last)?;
    }
    Ok(())
}

// Keep the weakest retained winner at the heap root.
#[derive(Clone, Copy, Eq, PartialEq)]
struct Ranked(Cell);

impl Ord for Ranked {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .0
            .count
            .cmp(&self.0.count)
            .then(self.0.key.cmp(&other.0.key))
    }
}
impl PartialOrd for Ranked {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn layout_bytes(tiers: [usize; 9]) -> usize {
    80 + ORDERS
        .into_iter()
        .zip(tiers)
        .map(|(order, count)| count * (10 + 2 * order))
        .sum::<usize>()
}

fn produce(merged: &Path, table: &Path, sizes: [usize; 9]) -> Result<()> {
    let mut tiers: [BinaryHeap<Ranked>; 9] = std::array::from_fn(|_| BinaryHeap::new());
    winners(merged, |winner| {
        let limit = sizes[winner.key.tier];
        let heap = &mut tiers[winner.key.tier];
        let candidate = Ranked(winner);
        if heap.len() < limit {
            heap.push(candidate);
        } else if let Some(mut weakest) = heap.peek_mut() {
            if candidate < *weakest {
                *weakest = candidate;
            }
        }
        Ok(())
    })?;
    let mut out = new_writer(table)?;
    out.write_all(b"UORESC01")?;
    for (heap, size) in tiers.iter().zip(sizes) {
        require(heap.len() == size, "insufficient observed winners for tier")?;
        out.write_all(&(size as u64).to_le_bytes())?;
    }
    for heap in tiers {
        let mut rows = heap.into_iter().map(|ranked| ranked.0).collect::<Vec<_>>();
        rows.sort_unstable_by_key(|cell| cell.key);
        for cell in rows {
            cell.write(&mut out, false)?;
        }
    }
    out.flush()?;
    Ok(())
}

struct Tier {
    rows: Vec<Cell>,
    weakest: Option<Cell>,
    matched: usize,
}

fn outranks(candidate: Cell, boundary: Cell) -> bool {
    candidate.count > boundary.count
        || (candidate.count == boundary.count && candidate.key.suffix < boundary.key.suffix)
}

fn audit(merged: &Path, path: &Path, sizes: [usize; 9]) -> Result<()> {
    let mut table = BufReader::new(File::open(path)?);
    require(
        table.get_ref().metadata()?.len() == layout_bytes(sizes) as u64,
        "wrong packed size",
    )?;
    let mut bytes = [0_u8; 8];
    table.read_exact(&mut bytes)?;
    require(&bytes == b"UORESC01", "bad packed magic")?;
    for size in sizes {
        table.read_exact(&mut bytes)?;
        require(
            u64::from_le_bytes(bytes) == size as u64,
            "wrong packed tier length",
        )?;
    }
    let mut tiers = Vec::new();
    for (tier, size) in sizes.into_iter().enumerate() {
        let rows = (0..size)
            .map(|_| Cell::read(&mut table, tier))
            .collect::<Result<Vec<_>>>()?;
        require(
            rows.windows(2)
                .all(|pair| pair[0].key.suffix < pair[1].key.suffix),
            "packed keys are duplicated or disordered",
        )?;
        let weakest = rows
            .iter()
            .copied()
            .reduce(|a, b| if outranks(a, b) { b } else { a });
        tiers.push(Tier {
            rows,
            weakest,
            matched: 0,
        });
    }
    // Independent readback computes election by support and explicit lower-ID tie
    // rather than relying on the producer's streaming first-candidate rule.
    let mut finish = |winner: Cell| -> Result<()> {
        let tier = &mut tiers[winner.key.tier];
        if tier.weakest.is_some_and(|weakest| {
            outranks(winner, weakest) || winner.key.suffix == weakest.key.suffix
        }) {
            let i = tier
                .rows
                .binary_search_by_key(&winner.key.suffix, |row| row.key.suffix)
                .map_err(|_| "packed tier omitted a global winner above its cutoff")?;
            require(
                tier.rows[i] == winner,
                "packed successor or support differs from global election",
            )?;
            tier.matched += 1;
        }
        Ok(())
    };
    let mut input = Candidates::open(merged)?;
    let mut best: Option<Cell> = None;
    while let Some(candidate) = input.next()? {
        if let Some(previous) = best {
            if previous.same_suffix(candidate) {
                if (candidate.count, std::cmp::Reverse(candidate.key.id))
                    > (previous.count, std::cmp::Reverse(previous.key.id))
                {
                    best = Some(candidate);
                }
                continue;
            }
            finish(previous)?;
        }
        best = Some(candidate);
    }
    if let Some(last) = best {
        finish(last)?;
    }
    require(
        tiers.iter().all(|tier| tier.matched == tier.rows.len()),
        "packed tier has unsupported winner",
    )
}

fn verify_receipt(receipt: &Path, merged: &Path) -> Result<()> {
    let receipt: MergeReceipt = serde_json::from_reader(File::open(receipt)?)?;
    require(
        receipt.schema == MERGE_SCHEMA
            && receipt.base_sha256 == BASE_SHA
            && matches!(receipt.arm.as_str(), "frozen" | "aligned" | "exchanged")
            && receipt.merged_sha256 == sha(merged)?,
        "merged stream differs from its readback receipt",
    )
}

#[derive(Serialize)]
struct Manifest<'a> {
    format: &'a str,
    table: &'a str,
    table_sha256: String,
    tokenizer: &'a str,
    tokenizer_sha256: &'a str,
    train_manifest_sha256: String,
    eos_id: usize,
    order_limit: usize,
}

fn manifest(directory: &Path, release: &Path) -> Result<Vec<u8>> {
    let tokenizer = directory.join("tokenizer.json");
    require(
        tokenizer.metadata()?.len() == TOKENIZER as u64 && sha(&tokenizer)? == TOKENIZER_SHA,
        "wrong tokenizer bytes",
    )?;
    let mut bytes = serde_json::to_vec(&Manifest {
        format: "UORESC01",
        table: "table.bin",
        table_sha256: sha(&directory.join("table.bin"))?,
        tokenizer: "tokenizer.json",
        tokenizer_sha256: TOKENIZER_SHA,
        train_manifest_sha256: sha(release)?,
        eos_id: 1,
        order_limit: 64,
    })?;
    bytes.push(b'\n');
    require(
        bytes.len() == TABLE_MANIFEST && TABLE + TOKENIZER + TABLE_MANIFEST == DEPLOY,
        "wrong deployable manifest size",
    )?;
    Ok(bytes)
}

pub fn deploy(
    receipt: &Path,
    merged: &Path,
    stock_table: &Path,
    tokenizer: &Path,
    release: &Path,
    out: &Path,
) -> Result<()> {
    verify_receipt(receipt, merged)?;
    require(
        layout_bytes(TIER_ROWS) == TABLE && sha(tokenizer)? == TOKENIZER_SHA,
        "wrong registered byte layout",
    )?;
    audit(merged, stock_table, TIER_ROWS)?;
    fs::create_dir(out)?;
    fs::copy(stock_table, out.join("table.bin"))?;
    fs::copy(tokenizer, out.join("tokenizer.json"))?;
    let mut manifest_file = new_writer(&out.join("manifest.json"))?;
    manifest_file.write_all(&manifest(out, release)?)?;
    manifest_file.flush()?;
    Ok(())
}

pub fn verify(receipt: &Path, merged: &Path, release: &Path, out: &Path) -> Result<()> {
    verify_receipt(receipt, merged)?;
    require(
        fs::read(out.join("manifest.json"))? == manifest(out, release)?,
        "deployment manifest differs from the actual assets or release identity",
    )?;
    require(
        fs::read_dir(out)?.count() == 3,
        "unexpected extra deployment asset",
    )?;
    audit(merged, &out.join("table.bin"), TIER_ROWS)
}

pub fn finite(out: &Path) -> Result<()> {
    fs::create_dir(out)?;
    let rows = out.join("fixture.rows");
    let mut raw = new_writer(&rows)?;
    let histories: [Vec<u16>; 4] = [
        vec![0, 24, 30, 1],
        vec![0, 24, 29, 1],
        vec![0, 25, 30, 1],
        (0..=68)
            .map(|i| {
                if i == 68 {
                    1
                } else if i == 0 {
                    0
                } else {
                    40 + i
                }
            })
            .collect(),
    ];
    let mut counts = BTreeMap::new();
    for (n, history) in histories.iter().enumerate() {
        for (position, &id) in history.iter().enumerate() {
            let mask = position >= if n == 3 { 66 } else { 2 };
            raw.write_all(&id.to_le_bytes())?;
            raw.write_all(&[u8::from(position == 0), u8::from(mask)])?;
            if mask {
                for (tier, depth) in ORDERS
                    .into_iter()
                    .enumerate()
                    .take_while(|&(_, d)| d <= position)
                {
                    let mut suffix = [0; 64];
                    suffix[..depth].copy_from_slice(&history[position - depth..position]);
                    *counts.entry(Key { tier, suffix, id }).or_insert(0_u64) += 1;
                }
            }
        }
    }
    raw.flush()?;
    let path = out.join("expected.cells");
    let mut stream = new_writer(&path)?;
    for (&key, &count) in &counts {
        Cell { key, count }.write(&mut stream, true)?;
    }
    stream.flush()?;
    let table = out.join("expected.bin");
    let sizes = [1, 1, 1, 1, 1, 1, 1, 1, 1];
    produce(&path, &table, sizes)?;
    audit(&path, &table, sizes)?;
    check_sum(&[&path], &path)?;
    let mut damaged = fs::read(&table)?;
    damaged[80] = 88;
    let wrong = out.join("wrong-winner.bin");
    new_writer(&wrong)?.write_all(&damaged)?;
    require(
        audit(&path, &wrong, sizes).is_err(),
        "wrong-winner mutation passed",
    )?;
    let span = out.join("unmerged.cells");
    let mut omitted = new_writer(&span)?;
    for (&key, &count) in counts.iter().skip(1) {
        Cell { key, count }.write(&mut omitted, true)?;
    }
    omitted.flush()?;
    require(
        check_sum(&[&path], &span).is_err(),
        "candidate removal was accepted",
    )?;
    let mut promoted = None;
    winners(&path, |winner| {
        if winner.key.tier == 1 && winner.key.suffix[0] == 24 {
            promoted = Some(winner.key.id);
        }
        Ok(())
    })?;
    require(
        promoted == Some(29) && layout_bytes(TIER_ROWS) == TABLE,
        "tie or byte-budget fixture failed",
    )?;
    Ok(())
}

pub fn verify_finite_pack(merged: &Path, packed: &Path) -> Result<()> {
    require(
        layout_bytes(TIER_ROWS) == TABLE,
        "wrong exact finite capacity",
    )?;
    audit(merged, packed, TIER_ROWS)
}

pub fn verify_finite_double(single: &Path, combined: &Path) -> Result<()> {
    check_sum(&[single, single], combined)?;
    Ok(())
}

fn write_cells(path: &Path, counts: &BTreeMap<Key, u64>) -> Result<()> {
    let mut out = new_writer(path)?;
    for (&key, &count) in counts {
        Cell { key, count }.write(&mut out, true)?;
    }
    out.flush()?;
    Ok(())
}

fn promotion_shard(
    out: &Path,
    name: &str,
    history: &[(u16, u16, usize)],
) -> Result<BTreeMap<Key, u64>> {
    let mut output = new_writer(&out.join(format!("{name}.rows")))?;
    let mut labels = Vec::new();
    for &(context, answer, times) in history {
        let ids = [0_u16, context, answer, 1];
        for _ in 0..times {
            for (position, &id) in ids.iter().enumerate() {
                output.write_all(&id.to_le_bytes())?;
                output.write_all(&[u8::from(position == 0), u8::from(position >= 2)])?;
                if position >= 2 {
                    serde_json::to_writer(
                        &mut labels,
                        &serde_json::json!({
                            "prefix":&ids[..position],"target":id
                        }),
                    )?;
                    labels.push(b'\n');
                }
            }
        }
    }
    output.flush()?;
    let counts = expected_delta(&labels)?;
    write_cells(&out.join(format!("{name}.cells")), &counts)?;
    Ok(counts)
}

fn fixture_table(global: &Path, table: &Path) -> Result<()> {
    let mut winners_per_tier = [0_usize; 9];
    winners(global, |cell| {
        winners_per_tier[cell.key.tier] += 1;
        Ok(())
    })?;
    produce(global, table, winners_per_tier)?;
    audit(global, table, winners_per_tier)
}

pub fn finite_update(out: &Path) -> Result<()> {
    fs::create_dir(out)?;
    let base = promotion_shard(
        out,
        "base",
        &[(70, 31, 3), (70, 32, 2), (71, 40, 1), (71, 41, 1)],
    )?;
    let delta = promotion_shard(out, "delta", &[(70, 32, 2), (72, 42, 2)])?;
    let wrong = promotion_shard(out, "wrong-delta", &[(70, 33, 2), (72, 42, 2)])?;
    let mass = |counts: &BTreeMap<Key, u64>| {
        let mut by_order = [0_u64; 9];
        for (key, votes) in counts {
            by_order[key.tier] += votes;
        }
        by_order
    };
    require(
        delta != wrong && mass(&delta) == mass(&wrong),
        "negative delta must have the same mass but change candidates",
    )?;
    let mut combined = base;
    for (key, count) in delta {
        add_to(combined.entry(key).or_insert(0), count)?;
    }
    let merged = out.join("combined.cells");
    write_cells(&merged, &combined)?;
    let base = out.join("base.cells");
    verify_finite_update(&base, &out.join("delta.cells"), &merged)?;
    require(
        verify_finite_update(&base, &out.join("wrong-delta.cells"), &merged).is_err(),
        "same-mass wrong candidate accepted",
    )?;
    fixture_table(&base, &out.join("base.bin"))?;
    fixture_table(&merged, &out.join("combined.bin"))?;
    // Independent known witnesses. A served reply includes the natural EOS row.
    for (name, trace) in [
        ("base.promote", "0\t2\t31\t3\n1\t2\t1\t3\nstop\teos\n"),
        ("combined.promote", "0\t2\t32\t4\n1\t2\t1\t4\nstop\teos\n"),
        ("base.tie", "0\t2\t40\t1\n1\t2\t1\t1\nstop\teos\n"),
        ("combined.tie", "0\t2\t40\t1\n1\t2\t1\t1\nstop\teos\n"),
        ("base.new", "0\t0\t1\t7\nstop\teos\n"),
        ("combined.new", "0\t2\t42\t2\n1\t2\t1\t2\nstop\teos\n"),
    ] {
        let mut output = new_writer(&out.join(format!("{name}.tsv")))?;
        output.write_all(trace.as_bytes())?;
        output.flush()?;
    }
    Ok(())
}

pub fn verify_finite_update(base: &Path, delta: &Path, combined: &Path) -> Result<()> {
    check_sum(&[base, delta], combined)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_layout_and_manifest_match_deployable_budget() {
        let manifest = Manifest {
            format: "UORESC01",
            table: "table.bin",
            table_sha256: "a".repeat(64),
            tokenizer: "tokenizer.json",
            tokenizer_sha256: TOKENIZER_SHA,
            train_manifest_sha256: "c".repeat(64),
            eos_id: 1,
            order_limit: 64,
        };
        assert_eq!(layout_bytes(TIER_ROWS), TABLE);
        assert_eq!(
            serde_json::to_vec(&manifest).unwrap().len() + 1,
            TABLE_MANIFEST
        );
        assert_eq!(TABLE + TABLE_MANIFEST + TOKENIZER, DEPLOY);
    }

    #[test]
    fn boundary_readback_counts_only_the_next_id_after_each_prefix() {
        let counts = expected_delta(
            br#"{"prefix":[0,20],"target":8}
{"prefix":[0,20,8],"target":1}
{"prefix":[0,20],"target":8}
"#,
        )
        .unwrap();
        let cell = |tier, values: &[u16], id| {
            let mut suffix = [0; 64];
            suffix[..values.len()].copy_from_slice(values);
            counts.get(&Key { tier, suffix, id }).copied()
        };
        assert_eq!(cell(2, &[0, 20], 8), Some(2));
        assert_eq!(cell(2, &[20, 8], 1), Some(1));
        assert_eq!(cell(2, &[0, 20], 1), None);
        assert_eq!(cell(3, &[0, 20, 8, 1], 1), None);
    }
}
