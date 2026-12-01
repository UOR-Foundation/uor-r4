use crate::{authentic, new_writer, require, sha, write_json, Result, ORDERS};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, fs, io::Write, path::Path};

pub const SCHEMA: &str = "uor-r4.4411-count-delta-input/1";

#[derive(Deserialize)]
struct Prefix {
    id: usize,
    prefix: Vec<u16>,
}

#[derive(Deserialize)]
struct Label {
    id: usize,
    target: u16,
}

#[derive(Deserialize)]
struct Join {
    request: usize,
    id: usize,
    offset: usize,
    target: u16,
}

#[derive(Deserialize)]
struct Coordinate {
    row: usize,
    first_request: usize,
}

#[derive(Deserialize)]
struct Block {
    answer_ordinal: usize,
    token_start: usize,
    target_id_count: usize,
    crossed: Coordinate,
}

#[derive(Deserialize)]
struct Order {
    schedule: Vec<Block>,
}

#[derive(Deserialize)]
struct Group {
    group_id: String,
    lanes: Vec<MaskedHistory>,
}

#[derive(Deserialize)]
struct MaskedHistory {
    id: usize,
    input_ids: Vec<u16>,
    response_mask: Vec<u8>,
}

#[derive(Serialize, Deserialize)]
pub struct Receipt {
    pub schema: String,
    pub arm: String,
    pub rows: usize,
    pub histories: usize,
    pub supervised_targets_per_sweep: u64,
    pub supervised_eos_per_sweep: usize,
    pub sweeps: u64,
    pub votes_per_sweep: [u64; 9],
    pub shard_sha256: String,
    pub boundaries_sha256: String,
}

pub fn registered(arm: &str) -> Result<(usize, u64, usize, u64)> {
    match arm {
        "crossed" => Ok((24, 108, 24, 256)),
        "aligned" | "exchanged" => Ok((96, 654, 96, 32)),
        _ => Err("unknown delta arm".into()),
    }
}

pub fn tape_pins(arm: &str) -> Result<(&'static str, &'static str)> {
    match arm {
        "crossed" => Ok((
            "00262f5e8cb8b9696e8a10fdb4759827aeed4426bc2e2c2e02a8c9eca53f78e3",
            "bf6d21d9b28799536946130c856bb2d5aff147ebf946d7dc3f4b23474e28a1cf",
        )),
        "aligned" => Ok((
            "ee5554ad0fca61c067f15c2d6fffb7b46a4610b66f50810305daee69b134434a",
            "b90326ba9f146d21c2fe3e9819d3774f0b5afd56f0e438e589e5ebaa23237af9",
        )),
        "exchanged" => Ok((
            "3d54cd4cbeb4454ae5560eef76051b58158ff4fed71ed812caf7cefa905ede36",
            "c7d232aaae079571b84befb7abc52665bb07ed930a3170eebb47cfd29c38c2c5",
        )),
        _ => Err("unknown delta arm".into()),
    }
}

fn lines<T: serde::de::DeserializeOwned>(bytes: &[u8]) -> Result<Vec<T>> {
    std::str::from_utf8(bytes)?
        .lines()
        .map(|line| Ok(serde_json::from_str(line)?))
        .collect()
}

fn check_history(ids: &[u16], start: usize) -> Result<()> {
    require(
        (2..=2048).contains(&ids.len())
            && (1..ids.len()).contains(&start)
            && ids[0] == 0
            && ids.last() == Some(&1)
            && ids[1..ids.len() - 1]
                .iter()
                .all(|&id| (2..4096).contains(&id)),
        "invalid original IDs, BOS, EOS, or first supervised boundary",
    )
}

fn prior(stage: &Path) -> Result<Vec<MaskedHistory>> {
    let prefixes: Vec<Prefix> = lines(&authentic(
        &stage.join("blind.jsonl"),
        "e247cf8077ddfe4ecb3745a6bec984d8ad4a701118e810fd20a367faff7e21cd",
    )?)?;
    let labels: Vec<Label> = lines(&authentic(
        &stage.join("crossed.jsonl"),
        "3d51280152203bd5a0c711ef754e804cdf2ae152da33e6a6dfab6429f56d06a6",
    )?)?;
    let joins: Vec<Join> = lines(&authentic(
        &stage.join("joins.jsonl"),
        "bafcd774ddf58c2b7052836129a1b19b80db5bb87c2cade55baf39bfd261205d",
    )?)?;
    let order: Order = serde_json::from_slice(&authentic(
        &stage.join("order.json"),
        "fc02eaab9fcf32d5a6959511129be85a07789a4cae551760d40c324c72b191b9",
    )?)?;
    require(
        prefixes.len() == 108
            && labels.len() == 108
            && joins.len() == 108
            && order.schedule.len() == 24,
        "wrong 4408 roster",
    )?;
    let mut histories = Vec::new();
    let mut position = 0;
    let mut seen_rows = BTreeSet::new();
    let mut seen_requests = BTreeSet::new();
    for (ordinal, block) in order.schedule.iter().enumerate() {
        require(
            block.answer_ordinal == ordinal
                && block.token_start == position
                && (2..=32).contains(&block.target_id_count)
                && seen_rows.insert(block.crossed.row),
            "bad 4408 crossed answer-block schedule",
        )?;
        let mut ids = prefixes
            .get(block.crossed.first_request)
            .ok_or("missing block opening")?
            .prefix
            .clone();
        let start = ids.len();
        for offset in 0..block.target_id_count {
            let request = block
                .crossed
                .first_request
                .checked_add(offset)
                .ok_or("request overflow")?;
            let prefix = prefixes.get(request).ok_or("missing 4408 request")?;
            let join = joins.get(request).ok_or("missing 4408 request join")?;
            let label = labels.get(position).ok_or("missing 4408 ordered label")?;
            require(
                seen_requests.insert(request)
                    && prefix.id == request
                    && join.request == request
                    && join.id == block.crossed.row
                    && join.offset == offset
                    && join.target == label.target
                    && label.id == request
                    && prefix.prefix == ids,
                "4408 target is not joined at the original election history",
            )?;
            ids.push(label.target);
            position += 1;
        }
        check_history(&ids, start)?;
        let mask = (0..ids.len()).map(|i| u8::from(i >= start)).collect();
        histories.push(MaskedHistory {
            id: block.crossed.row,
            input_ids: ids,
            response_mask: mask,
        });
    }
    require(
        seen_rows.len() == 24 && position == 108,
        "wrong 4408 coverage",
    )?;
    Ok(histories)
}

fn start(lane: &MaskedHistory) -> Result<usize> {
    let start = lane
        .response_mask
        .iter()
        .position(|&mask| mask == 1)
        .ok_or("no response")?;
    check_history(&lane.input_ids, start)?;
    require(
        lane.response_mask.len() == lane.input_ids.len()
            && lane.response_mask[..start].iter().all(|&mask| mask == 0)
            && lane.response_mask[start..].iter().all(|&mask| mask == 1),
        "noncontiguous or mismatched assistant mask",
    )?;
    Ok(start)
}

fn current(stage: &Path) -> Result<[Vec<MaskedHistory>; 2]> {
    let read = |name, pin| lines::<Group>(&authentic(&stage.join(name), pin)?);
    let aligned = read(
        "aligned.jsonl",
        "6a30dd373a16340e809ee2fd2da3a47d7b09474b5d51a2ed358085e315317e37",
    )?;
    let exchanged = read(
        "exchanged.jsonl",
        "9591f9124a15aa0548b5be9d2353bbc338e69fcbd3fa9eead7d4fe0162a5c1d1",
    )?;
    require(
        aligned.len() == 24 && exchanged.len() == 24,
        "wrong 4411 group count",
    )?;
    let mut groups = BTreeSet::new();
    for (group_index, (a, b)) in aligned.iter().zip(&exchanged).enumerate() {
        require(
            a.group_id == b.group_id
                && groups.insert(&a.group_id)
                && a.lanes.len() == 4
                && b.lanes.len() == 4,
            "wrong 4411 group join",
        )?;
        for (i, (ordinary, swap)) in a.lanes.iter().zip(&b.lanes).enumerate() {
            let boundary = start(ordinary)?;
            let swapped_boundary = start(swap)?;
            let other = &a.lanes[i ^ 1];
            require(
                ordinary.id == group_index * 4 + i
                    && swap.id == ordinary.id
                    && boundary == swapped_boundary
                    && ordinary.input_ids[..boundary] == swap.input_ids[..swapped_boundary]
                    && swap.input_ids[swapped_boundary..] == other.input_ids[start(other)?..],
                "4411 does not exchange whole answers at the same ordinary prompts",
            )?;
        }
    }
    Ok([aligned, exchanged].map(|groups| groups.into_iter().flat_map(|g| g.lanes).collect()))
}

#[derive(Serialize)]
struct Boundary<'a> {
    row: usize,
    response_offset: usize,
    prefix: &'a [u16],
    target: u16,
}

fn write_tape(arm: &str, histories: &[MaskedHistory], out: &Path, sweeps: u64) -> Result<Receipt> {
    let shard_path = out.join(format!("{arm}.rows"));
    let boundary_path = out.join(format!("{arm}.boundaries.jsonl"));
    let mut rows = new_writer(&shard_path)?;
    let mut boundaries = new_writer(&boundary_path)?;
    let mut votes = [0_u64; 9];
    let mut eos = 0;
    let mut nrows = 0;
    for history in histories {
        let boundary = start(history)?;
        for (i, (&id, &mask)) in history
            .input_ids
            .iter()
            .zip(&history.response_mask)
            .enumerate()
        {
            rows.write_all(&id.to_le_bytes())?;
            rows.write_all(&[u8::from(i == 0), mask])?;
            nrows += 1;
            if mask == 1 {
                for (depth, mass) in ORDERS.into_iter().zip(&mut votes) {
                    *mass += u64::from(i >= depth);
                }
                eos += usize::from(id == 1);
                serde_json::to_writer(
                    &mut boundaries,
                    &Boundary {
                        row: history.id,
                        response_offset: i - boundary,
                        prefix: &history.input_ids[..i],
                        target: id,
                    },
                )?;
                boundaries.write_all(b"\n")?;
            }
        }
    }
    rows.flush()?;
    boundaries.flush()?;
    require(
        nrows <= 131072,
        "one-sweep row tape exceeds one stock shard",
    )?;
    Ok(Receipt {
        schema: SCHEMA.into(),
        arm: arm.into(),
        rows: nrows,
        histories: histories.len(),
        supervised_targets_per_sweep: votes[0],
        supervised_eos_per_sweep: eos,
        sweeps,
        votes_per_sweep: votes,
        shard_sha256: sha(&shard_path)?,
        boundaries_sha256: sha(&boundary_path)?,
    })
}

pub fn prepare(previous: &Path, present: &Path, out: &Path) -> Result<()> {
    let crossed = prior(previous)?;
    let [aligned, exchanged] = current(present)?;
    fs::create_dir(out)?;
    for (arm, histories) in [
        ("crossed", crossed),
        ("aligned", aligned),
        ("exchanged", exchanged),
    ] {
        let (groups, labels, eos, sweeps) = registered(arm)?;
        let receipt = write_tape(arm, &histories, out, sweeps)?;
        let (shard_pin, boundary_pin) = tape_pins(arm)?;
        require(
            receipt.histories == groups
                && receipt.supervised_targets_per_sweep == labels
                && receipt.supervised_eos_per_sweep == eos
                && receipt.shard_sha256 == shard_pin
                && receipt.boundaries_sha256 == boundary_pin,
            "target, EOS or tape exposure differs from register",
        )?;
        write_json(&out.join(format!("{arm}.json")), &receipt)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_prompt_and_pad_supervision_or_non_native_eos() {
        let mut lane = MaskedHistory {
            id: 0,
            input_ids: vec![0, 48, 12, 1],
            response_mask: vec![0, 0, 1, 1],
        };
        assert_eq!(start(&lane).unwrap(), 2);
        lane.response_mask = vec![1, 0, 1, 1];
        assert!(start(&lane).is_err());
        lane.response_mask = vec![0, 0, 1, 0];
        assert!(start(&lane).is_err());
        lane.response_mask = vec![0, 0, 1, 1];
        lane.input_ids[3] = 2;
        assert!(start(&lane).is_err());
    }
}
