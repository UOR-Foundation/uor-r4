//! Count eligible suffix events from lengths and masks, without reading any target IDs.
use std::{env, error::Error, fs};

const ORDERS: [usize; 9] = [0, 1, 2, 4, 8, 16, 24, 32, 64];

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let [schedule, extents, mask] = args.as_slice() else {
        return Err("usage: exposure-shape SCHEDULE.u64le ADAPT_EXTENTS.tsv MASK.u8".into());
    };
    let schedule = fs::read(schedule)?;
    let mut rows = schedule.chunks_exact(32);
    if !rows.remainder().is_empty() || rows.len() != 426_590 {
        return Err("invalid historical schedule length".into());
    }
    let mut parent = [0u64; 9];
    for (ordinal, row) in rows.by_ref().enumerate() {
        let word = |i: usize| -> Result<u64, std::array::TryFromSliceError> {
            Ok(u64::from_le_bytes(row[8 * i..8 * i + 8].try_into()?))
        };
        let len = usize::try_from(word(3)?)?;
        if (word(0)?, word(1)?) != ((ordinal / 128) as u64, (ordinal % 128) as u64)
            || !(2..=257).contains(&len)
        {
            return Err("invalid historical reset extent".into());
        }
        for (count, k) in parent.iter_mut().zip(ORDERS) {
            *count += len.saturating_sub(k.max(1)) as u64;
        }
    }
    let mask = fs::read(mask)?;
    let extents = fs::read_to_string(extents)?;
    let mut adapt = [0u64; 9];
    let mut end = 0;
    for line in extents.lines() {
        let (start, len) = line.split_once('\t').ok_or("missing extent columns")?;
        let (start, len) = (start.parse::<usize>()?, len.parse::<usize>()?);
        if start != end || len < 2 {
            return Err("adaptation history boundary mismatch".into());
        }
        end = start.checked_add(len).ok_or("extent overflow")?;
        let segment = mask.get(start..end).ok_or("extent outside mask")?;
        if segment[0] != 0 || segment.iter().any(|m| *m > 1) {
            return Err("invalid target mask".into());
        }
        for (count, k) in adapt.iter_mut().zip(ORDERS) {
            *count += segment.iter().skip(k.max(1)).filter(|&&m| m == 1).count() as u64;
        }
    }
    if extents.lines().count() != 178
        || end != mask.len()
        || parent[0] != 100_045_687
        || adapt[0] != 5_900
    {
        return Err("matched exposure totals differ".into());
    }
    println!("order\tparent_events\tadaptation_events\ttotal_events");
    for ((k, p), a) in ORDERS.into_iter().zip(parent).zip(adapt) {
        println!("{k}\t{p}\t{a}\t{}", p + a);
    }
    Ok(())
}
