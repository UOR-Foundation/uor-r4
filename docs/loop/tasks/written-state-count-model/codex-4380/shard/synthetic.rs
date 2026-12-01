//! Generate bounded synthetic rows and independent expected wire bytes.
#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::Path;

const ORDERS: [usize; 9] = [0, 1, 2, 4, 8, 16, 24, 32, 64];

fn fixture(root: &Path, name: &str, rows: &[(u16, bool, bool)]) -> std::io::Result<()> {
    let mut input = BufWriter::new(File::create(root.join(format!("{name}.input")))?);
    let mut expected = BTreeMap::new();
    let mut context = Vec::new();
    for &(id, reset, mask) in rows {
        input.write_all(&id.to_le_bytes())?;
        input.write_all(&[u8::from(reset), u8::from(mask)])?;
        if reset {
            context.clear();
        } else if mask {
            for order in ORDERS.into_iter().filter(|&order| order <= context.len()) {
                let key = context[context.len() - order..].to_vec();
                *expected.entry((order as u8, key, id)).or_insert(0_u64) += 1;
            }
        }
        context.push(id);
    }
    input.flush()?;
    let mut cells = BufWriter::new(File::create(root.join(format!("{name}.expected")))?);
    for ((order, key, id), count) in expected {
        cells.write_all(&[order])?;
        for token in key.into_iter().chain([id]) {
            cells.write_all(&token.to_le_bytes())?;
        }
        cells.write_all(&count.to_le_bytes())?;
    }
    cells.flush()
}

fn main() -> std::io::Result<()> {
    let root = std::env::args_os().nth(1).ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "missing fixture directory",
        )
    })?;
    let root = Path::new(&root);
    fs::create_dir(root)?;
    fixture(root, "empty-cells", &[(65535, true, true)])?;
    let mut rows = Vec::new();
    for family in [256, 1, 65535, 256, 1] {
        rows.push((family, true, true));
        rows.extend((0..63).map(|i| ((i * 257 + 300) as u16, false, i % 11 != 0)));
        rows.extend([(65535, false, true), (0, false, false)]);
    }
    fixture(root, "partial-merge", &rows)?;
    let repeated: Vec<_> = (0..131072).map(|i| (65535, i == 0, true)).collect();
    fixture(root, "capacity", &repeated)?;
    let mut mixed = Vec::new();
    let mut seed = 113_u32;
    for i in 0..16613 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        mixed.push(((seed >> 16) as u16, i % 173 == 0, seed & 7 != 0));
    }
    fixture(root, "mixed", &mixed)?;
    for (name, bytes) in [
        ("empty-input", &[][..]),
        ("partial-row", &[0, 0, 1]),
        ("bad-reset", &[0, 0, 2, 1]),
        ("bad-mask", &[0, 0, 1, 2]),
        ("missing-reset", &[0, 0, 0, 1]),
    ] {
        fs::write(root.join(format!("{name}.input")), bytes)?;
    }
    let mut oversized = fs::read(root.join("capacity.input"))?;
    oversized.extend([0, 0, 0, 1]);
    fs::write(root.join("oversized.input"), oversized)
}
