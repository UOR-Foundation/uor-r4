// Decode saved TRAIN replay words using the ABI in learner/src/packet.rs,
// Trajectory::read, and the step offsets consumed by fit.rs::released_prefix.
use std::{env, fs, io};

const MAX_CAP: usize = 64;
const STEP_WORDS: usize = 13;
const SCORE_WORDS: usize = 7;
const TRAJECTORY_WORDS: usize = 2 + MAX_CAP * STEP_WORDS + 3 * SCORE_WORDS + 11 + 16 * MAX_CAP;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let [path, row]: [String; 2] = env::args()
        .skip(1)
        .collect::<Vec<_>>()
        .try_into()
        .map_err(|_| "usage: trajectory DEVICE_WORDS REPLAY_INDEX")?;
    let row: usize = row.parse()?;
    let data = fs::read(path)?;
    let record_bytes = 4 * TRAJECTORY_WORDS;
    if data.len() % record_bytes != 0 {
        return Err("unexpected trajectory record width".into());
    }
    let bytes = data
        .chunks_exact(record_bytes)
        .nth(row)
        .ok_or("absent trajectory")?;
    let words = bytes
        .chunks_exact(4)
        .map(|chunk| chunk.try_into().map(u32::from_le_bytes))
        .collect::<Result<Vec<_>, _>>()?;
    let count = words[1] as usize;
    if !(1..=3).contains(&words[0]) || count > 48 {
        return Err("unexpected trajectory header".into());
    }
    let physical_start = 2 + MAX_CAP * STEP_WORDS + 3 * SCORE_WORDS + 5;
    let physical = &words[physical_start..physical_start + 6];
    let output = io::stdout().lock();
    use io::Write;
    let mut output = io::BufWriter::new(output);
    writeln!(
        output,
        "outcome={} steps={count} verified_first={physical:?}",
        words[0]
    )?;
    writeln!(
        output,
        "offset action token source period completed cursor cursor_period"
    )?;
    for (offset, step) in words[2..2 + count * STEP_WORDS]
        .chunks_exact(STEP_WORDS)
        .enumerate()
    {
        writeln!(
            output,
            "{offset} {} {} {} {} {} {} {}",
            step[0], step[3], step[4], step[5], step[6], step[9], step[10]
        )?;
    }
    output.flush()?;
    Ok(())
}
