use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::Path;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const ORDERS: [usize; 9] = [0, 1, 2, 4, 8, 16, 24, 32, 64];
const CAP: usize = 131072;
const TOKEN_SHA: &str = "ca3d57b6c5b8cc6292acef0fcc3348f28ebbd0b888229a6e7328926839aa9670";
const MASK_SHA: &str = "c90aaea431910dd82ccb277678b99fad3ef7ae78e1c8d6826aeabbc4c0f88292";

#[derive(Deserialize)]
struct Tape {
    stages: Vec<Stage>,
}
#[derive(Deserialize)]
struct Stage {
    stage: usize,
    steps: usize,
    all_non_bos: bool,
    lanes: Vec<Lane>,
    census: Census,
}
#[derive(Deserialize)]
struct Census {
    eligible_by_context_len: BTreeMap<usize, u64>,
}
#[derive(Deserialize)]
struct Lane {
    lane: usize,
    spans: Vec<[usize; 3]>,
}

// Four bytes read directly by codex-4380/shard/shard.cu.
type Row = [u8; 4];
fn require(ok: bool, why: &str) -> Result<()> {
    if !ok {
        return Err(why.into());
    }
    Ok(())
}
fn digest(raw: &[u8]) -> String {
    format!("{:x}", Sha256::digest(raw))
}

fn decode_lane(lane: &Lane, stage: &Stage, ids: &[u8], masks: &[u8]) -> Result<Vec<Row>> {
    let mut rows = Vec::with_capacity(stage.steps * 512 + 1);
    let (begin, end) = [
        (0, 100000000),
        (100000000, 200000000),
        (200000000, 250000000),
    ][stage.stage - 1];
    for &[offset, src, n] in &lane.spans {
        require(
            offset == rows.len() && src >= begin && src < end && n > 0 && n <= end - src,
            "invalid span coordinates",
        )?;
        for i in src..src + n {
            let id = &ids[2 * i..2 * i + 2];
            let bos = id == [0, 0];
            require((src == i) == bos, "span boundary differs from original BOS")?;
            let flag = if stage.all_non_bos {
                u8::from(!bos)
            } else {
                masks[i]
            };
            require(
                flag <= 1 && (!bos || flag == 0),
                "unsupported mask or supervised reset",
            )?;
            rows.push([id[0], id[1], u8::from(bos), flag]);
        }
    }
    require(
        rows.len() == stage.steps * 512 + 1,
        "incomplete lane or missing lookahead",
    )?;
    Ok(rows)
}

// The first owned row after a cut keeps the same 64-token history it had in the
// trainer lane. Copied context contributes no votes, even when its old mask was one.
fn payload(rows: &[Row], first: usize, cap: usize) -> (usize, usize, Vec<Row>) {
    let halo = first.saturating_sub(64);
    let end = (halo + cap).min(rows.len());
    let mut bytes = rows[halo..end].to_vec();
    for r in &mut bytes[..first - halo] {
        r[3] = 0;
    }
    bytes[0][2] = 1;
    (halo, end, bytes)
}

fn masses(rows: &[Row]) -> [u64; 9] {
    let mut depths = [0_u64; 65];
    let mut depth = 0;
    for row in rows {
        if row[2] == 1 {
            depth = 0;
        } else {
            depth = (depth + 1).min(64);
        }
        if row[2] == 0 && row[3] == 1 {
            depths[depth] += 1;
        }
    }
    ORDERS.map(|n| depths[n..].iter().sum())
}

fn run() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [corpus, tape_path, tape_sha, dest] = args.as_slice() else {
        return Err(
            "usage: v4-count-shards CORPUS TAPE_JSON EXPECTED_TAPE_SHA NEW_DIRECTORY".into(),
        );
    };
    let raw = fs::read(tape_path)?;
    require(digest(&raw) == *tape_sha, "tape hash mismatch")?;
    let tape: Tape = serde_json::from_slice(&raw)?;
    let ids = fs::read(Path::new(corpus).join("train.tokens.u16"))?;
    let masks = fs::read(Path::new(corpus).join("train.mask.u8"))?;
    require(
        digest(&ids) == TOKEN_SHA && digest(&masks) == MASK_SHA,
        "full TRAIN inputs changed",
    )?;
    let ids = ids.get(64..).ok_or("truncated UORT header")?;
    require(
        ids.len() == 2 * masks.len() && masks.len() >= 250000000 && tape.stages.len() == 3,
        "invalid corpus shape or stages",
    )?;
    let dir = Path::new(dest);
    fs::create_dir(dir)?;
    let mut idx = BufWriter::new(File::create_new(dir.join("shards.tsv"))?);
    writeln!(idx, "file\tstage\tlane\thalo_start\towned_start\towned_end\tsha256\torder0\torder1\torder2\torder4\torder8\torder16\torder24\torder32\torder64")?;
    let mut total = [0_u64; 9];
    let mut num_shards = 0;
    let mut total_rows = 0;
    for (s, stage) in tape.stages.iter().enumerate() {
        require(
            stage.stage == s + 1
                && stage.steps == [1013, 1013, 505][s]
                && stage.all_non_bos == (s != 2)
                && stage.lanes.len() == 192,
            "invalid stage config",
        )?;
        let mut stage_mass = [0_u64; 9];
        for (l, lane) in stage.lanes.iter().enumerate() {
            require(lane.lane == l, "missing or reordered lane")?;
            let rows = decode_lane(lane, stage, ids, &masks)?;
            let mut first = 0;
            let mut lane_mass = [0_u64; 9];
            while first < rows.len() {
                let (halo, end, chunk) = payload(&rows, first, CAP);
                let name = format!("s{}-lane{l:03}-{first:07}.bin", stage.stage);
                let path = dir.join(&name);
                File::create_new(&path)?.write_all(chunk.as_flattened())?;
                let readback = fs::read(&path)?;
                require(readback == chunk.as_flattened(), "shard readback mismatch")?;
                let h = digest(&readback);
                let counts = masses(&chunk);
                write!(
                    idx,
                    "{name}\t{}\t{l}\t{halo}\t{first}\t{end}\t{h}",
                    stage.stage
                )?;
                for (i, m) in counts.iter().enumerate() {
                    write!(idx, "\t{m}")?;
                    lane_mass[i] += m;
                }
                writeln!(idx)?;
                num_shards += 1;
                total_rows += chunk.len();
                first = end;
            }
            require(
                lane_mass == masses(&rows),
                "sharding changed lane eligibility",
            )?;
            for (m, v) in stage_mass.iter_mut().zip(lane_mass) {
                *m += v;
            }
        }
        for (i, &o) in ORDERS.iter().enumerate() {
            require(
                stage.census.eligible_by_context_len.get(&o) == Some(&stage_mass[i]),
                "stage mass differs from independent exposure census",
            )?;
            total[i] += stage_mass[i];
        }
    }
    idx.flush()?;
    let summary = serde_json::json!({"tape_sha256":tape_sha,"inventory_sha256":digest(&fs::read(dir.join("shards.tsv"))?),"shards":num_shards,"physical_rows_including_masked_prefixes":total_rows,"orders":ORDERS,"eligible":total});
    let mut complete = File::create_new(dir.join("COMPLETE.json"))?;
    writeln!(complete, "{}", serde_json::to_string_pretty(&summary)?)?;
    Ok(())
}

fn main() -> Result<()> {
    run()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    type Votes = BTreeMap<Vec<u16>, u32>;
    fn reference(rows: &[Row], order: usize, votes: &mut Votes) {
        let mut previous = Vec::new();
        for &[lo, hi, reset, mask] in rows {
            let id = u16::from_le_bytes([lo, hi]);
            if reset == 1 {
                previous.clear();
            }
            if reset == 0 && mask != 0 && previous.len() >= order {
                let mut key = previous[previous.len() - order..].to_vec();
                key.push(id);
                *votes.entry(key).or_default() += 1;
            }
            previous.push(id);
        }
    }
    #[test]
    fn cuts_preserve_every_candidate_vote_and_ordered_suffix() {
        let mut rows: Vec<Row> = (0..180)
            .map(|i| [i as u8, 0, 0, u8::from(i % 7 != 0)])
            .collect();
        for start in [0, 68, 69, 137] {
            rows[start] = [0, 0, 1, 0];
        }
        for order in ORDERS {
            let mut want = Votes::new();
            reference(&rows, order, &mut want);
            for cap in [65, 69, 77, 130] {
                let mut got = Votes::new();
                let mut first = 0;
                while first < rows.len() {
                    let (_, end, chunk) = payload(&rows, first, cap);
                    reference(&chunk, order, &mut got);
                    first = end;
                }
                assert_eq!(got, want, "order {order} cap {cap}");
            }
        }
    }
}
