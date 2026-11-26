use crate::{ensure, Result};
use serde_json::json;
use std::{fs, path::Path};

pub const VERSION: usize = 2;
const FEATURE_BYTES: usize = 32 * 2;
const POINT_BYTES: usize = 3 * FEATURE_BYTES;

pub fn word(out: &mut Vec<u8>, value: usize) -> Result<()> {
    out.extend_from_slice(&u32::try_from(value)?.to_le_bytes());
    Ok(())
}

struct Packet<'a>(&'a [u8]);

impl<'a> Packet<'a> {
    fn take(&mut self, count: usize) -> Result<&'a [u8]> {
        if count > self.0.len() {
            return Err("truncated scope packet".into());
        }
        let (head, tail) = self.0.split_at(count);
        self.0 = tail;
        Ok(head)
    }

    fn word(&mut self) -> Result<usize> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into()?) as usize)
    }
}

fn same_word(legacy: &mut Packet<'_>, alternate: &mut Packet<'_>) -> Result<usize> {
    let value = legacy.word()?;
    ensure(value == alternate.word()?, "packet structure changed")?;
    Ok(value)
}

pub fn compare(legacy: &Path, alternate: &Path) -> Result<()> {
    let legacy_bytes = fs::read(legacy)?;
    let alternate_bytes = fs::read(alternate)?;
    let mut legacy = Packet(&legacy_bytes);
    let mut alternate = Packet(&alternate_bytes);
    ensure(
        same_word(&mut legacy, &mut alternate)? == VERSION,
        "wrong packet version",
    )?;
    let pairs = same_word(&mut legacy, &mut alternate)?;
    let mut points_checked = 0;
    let mut tuples_checked = 0;
    let mut changed_third = 0;
    for _ in 0..pairs {
        same_word(&mut legacy, &mut alternate)?;
        for _ in 0..2 {
            let points = same_word(&mut legacy, &mut alternate)?;
            points_checked += points;
            for _ in 0..points {
                same_word(&mut legacy, &mut alternate)?;
                same_word(&mut legacy, &mut alternate)?;
                let a = legacy.take(POINT_BYTES)?;
                let b = alternate.take(POINT_BYTES)?;
                let third = 2 * FEATURE_BYTES;
                ensure(a[..third] == b[..third], "legacy near block changed")?;
                changed_third += usize::from(a[third..] != b[third..]);
            }
            let triples = same_word(&mut legacy, &mut alternate)?;
            tuples_checked += triples;
            let tuple_bytes = triples.checked_mul(12).ok_or("tuple size overflow")?;
            let (a, b) = (legacy.take(tuple_bytes)?, alternate.take(tuple_bytes)?);
            ensure(a == b, "original tuple order or address changed")?;
            same_word(&mut legacy, &mut alternate)?;
        }
    }
    ensure(
        legacy.0.is_empty() && alternate.0.is_empty(),
        "trailing packet bytes",
    )?;
    ensure(
        changed_third > 0,
        "alternate block has no observable intervention",
    )?;
    println!(
        "{}",
        json!({
            "pairs": pairs, "points_checked": points_checked, "tuples_checked": tuples_checked,
            "changed_third": changed_third, "legacy_near_blocks_equal": true,
            "byte_addresses_and_tuple_order_equal": true
        })
    );
    Ok(())
}
