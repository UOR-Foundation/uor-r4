// Static codebook extraction. Input is the verified 524288-byte D11 table section.
include!("orbit.rs");

use std::{
    env, fs,
    io::{BufWriter, Write},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    assert_eq!(args.len(), 2);
    let table = fs::read(&args[0])?;
    assert_eq!(table.len(), 4096 * 4 * 8 * 4);
    let mut packed = BufWriter::new(fs::File::create_new(&args[1])?);
    for token in table.chunks_exact(128) {
        let mut word = 0u32;
        for (bank, block) in token.chunks_exact(32).enumerate() {
            let mut coords = [0i32; 8];
            for (axis, bytes) in block.chunks_exact(4).enumerate() {
                coords[axis] = i32::from_le_bytes(bytes.try_into()?);
            }
            let root = ROOTS
                .iter()
                .position(|root| root.map(i32::from) == coords)
                .expect("artifact coordinates outside the native orbit");
            word |= (root as u32) << (4 * bank);
        }
        packed.write_all(&word.to_le_bytes())?;
    }
    packed.flush()?;
    Ok(())
}
