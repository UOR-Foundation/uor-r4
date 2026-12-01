//! Split the finite 4380 fixture at its second owned order-64 vote.
#![forbid(unsafe_code)]

use std::{
    env,
    error::Error,
    fs::{self, File},
    io::Write,
};

const ROW_BYTES: usize = 4;
const HISTORY: usize = 64;

fn main() -> Result<(), Box<dyn Error>> {
    let arguments: Vec<_> = env::args_os().skip(1).collect();
    let [source, left, right] = arguments.as_slice() else {
        return Err("usage: continuation JOINED.bin LEFT.bin RIGHT.bin".into());
    };
    let source = fs::read(source)?;
    let rows = source.as_chunks::<ROW_BYTES>();
    if !rows.1.is_empty() {
        return Err("invalid fixture row width".into());
    }
    let rows = rows.0;
    let cut = (HISTORY..rows.len())
        .filter(|&i| {
            rows[i][2..] == [0, 1] && rows[i - HISTORY + 1..i].iter().all(|row| row[2] == 0)
        })
        .nth(1)
        .ok_or("fixture needs two order-64 owned votes")?;
    let mut left = File::create_new(left)?;
    left.write_all(&source[..cut * ROW_BYTES])?;
    let mut right = File::create_new(right)?;
    for (index, mut row) in rows[cut - HISTORY..cut].iter().copied().enumerate() {
        row[2] |= u8::from(index == 0);
        row[3] = 0;
        right.write_all(&row)?;
    }
    right.write_all(&source[cut * ROW_BYTES..])?;
    Ok(())
}
