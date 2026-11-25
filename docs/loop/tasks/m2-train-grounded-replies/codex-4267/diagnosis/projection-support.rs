// Read saved device projection words and locate the closest windows to a saved
// prototype using the L1 metric from role_action/instruction.rs.
use std::{env, fs};

const WINDOWS: usize = 128;
const COORDINATES: usize = 32;
const FEATURE_BYTES: usize = COORDINATES * 2;
const ROW_BYTES: usize = 4 + (1 + 4 * WINDOWS) * FEATURE_BYTES;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let [path, row, width, prototype]: [String; 4] = env::args()
        .skip(1)
        .collect::<Vec<_>>()
        .try_into()
        .map_err(|_| "usage: projection-support PROJECTION_WORDS ROW WIDTH CSV_PROTOTYPE")?;
    let row: usize = row.parse()?;
    let width: usize = width.parse()?;
    let prototype = prototype
        .split(',')
        .map(str::parse::<i16>)
        .collect::<Result<Vec<_>, _>>()?;
    if width > 4 || prototype.len() != COORDINATES {
        return Err("invalid prototype or width".into());
    }
    let data = fs::read(path)?;
    if data.len() % ROW_BYTES != 0 {
        return Err("unexpected projection row width".into());
    }
    let record = data
        .chunks_exact(ROW_BYTES)
        .nth(row)
        .ok_or("absent projection row")?;
    let len = u32::from_le_bytes(record[..4].try_into()?) as usize;
    if len > WINDOWS {
        return Err("invalid instruction length".into());
    }
    let (start, count) = if width == 0 {
        (0, 1)
    } else {
        (1 + (width - 1) * WINDOWS, (len + 1).saturating_sub(width))
    };
    let mut best = None;
    let mut offsets = Vec::new();
    for slot in 0..count {
        let offset = 4 + (start + slot) * FEATURE_BYTES;
        let distance = record[offset..offset + FEATURE_BYTES]
            .chunks_exact(2)
            .zip(&prototype)
            .map(|(bytes, &wanted)| {
                i16::from_le_bytes([bytes[0], bytes[1]]).abs_diff(wanted) as u32
            })
            .sum::<u32>();
        if best.is_none_or(|old| distance < old) {
            best = Some(distance);
            offsets.clear();
        }
        if best == Some(distance) {
            offsets.push(slot);
        }
    }
    println!("length={len} width={width} distance={best:?} slots={offsets:?}");
    Ok(())
}
