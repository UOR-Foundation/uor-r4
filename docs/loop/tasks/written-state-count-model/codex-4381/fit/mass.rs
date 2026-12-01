//! Stream the merged count tape independently of CUDA's merge and pack.
#![forbid(unsafe_code)]

use std::{
    error::Error,
    fs::File,
    io::{BufRead, BufReader, Read},
};

const ORDERS: [usize; 9] = [0, 1, 2, 4, 8, 16, 24, 32, 64];

fn main() -> Result<(), Box<dyn Error>> {
    let path = std::env::args_os().nth(1).ok_or("expected global.cells")?;
    let mut file = BufReader::with_capacity(1 << 20, File::open(path)?);
    let mut previous = None;
    let mut mass = [0_u64; 9];
    let mut cells = [0_u64; 9];
    while let Some(&order) = file.fill_buf()?.first() {
        file.consume(1);
        let order = usize::from(order);
        let tier = ORDERS.binary_search(&order).map_err(|_| "invalid order")?;
        let mut record = [0_u8; 138];
        file.read_exact(&mut record[..2 * order + 10])?;
        // Decode as LE words before comparing so the audit uses numeric key order.
        let mut key = [0_u16; 65];
        for (word, bytes) in key.iter_mut().zip(record[..2 * order + 2].chunks_exact(2)) {
            *word = u16::from_le_bytes([bytes[0], bytes[1]]);
        }
        let identity = (order, key);
        let count = u64::from_le_bytes(record[2 * order + 2..2 * order + 10].try_into()?);
        if count == 0 || previous.is_some_and(|prior| prior >= identity) {
            return Err("zero count, duplicate, or descending cell".into());
        }
        previous = Some(identity);
        mass[tier] = mass[tier].checked_add(count).ok_or("tier mass overflow")?;
        cells[tier] += 1;
    }
    for (tier, order) in ORDERS.into_iter().enumerate() {
        println!("{order}\t{}\t{}", mass[tier], cells[tier]);
    }
    Ok(())
}
