//! Independent finite arithmetic and streaming count-mass witnesses.
#![forbid(unsafe_code)]
use std::{
    collections::BTreeMap,
    env,
    error::Error,
    fs,
    io::{BufRead, BufReader, BufWriter, Write},
    path::Path,
};

type Res<T> = Result<T, Box<dyn Error>>;
const ORDERS: [usize; 9] = [0, 1, 2, 4, 8, 16, 24, 32, 64];
type Cell = (usize, Vec<u16>, u16);

fn rows(path: &Path) -> Res<Vec<(u16, bool, bool)>> {
    let b = fs::read(path)?;
    if b.is_empty() || b.len() % 4 != 0 {
        return Err("invalid input extent".into());
    }
    let mut out = Vec::new();
    for r in b.chunks_exact(4) {
        if r[2] > 1 || r[3] > 1 || (out.is_empty() && r[2] != 1) {
            return Err("invalid row".into());
        }
        out.push((u16::from_le_bytes([r[0], r[1]]), r[2] == 1, r[3] == 1));
    }
    Ok(out)
}

fn read_cell(r: &mut impl BufRead) -> Res<Option<(Cell, u64)>> {
    let Some(&order) = r.fill_buf()?.first() else {
        return Ok(None);
    };
    r.consume(1);
    let k = usize::from(order);
    if !ORDERS.contains(&k) {
        return Err("unknown order".into());
    }
    let mut key = Vec::with_capacity(k);
    let mut word = [0; 2];
    for _ in 0..k {
        r.read_exact(&mut word)?;
        key.push(u16::from_le_bytes(word));
    }
    r.read_exact(&mut word)?;
    let mut count = [0; 8];
    r.read_exact(&mut count)?;
    Ok(Some((
        (k, key, u16::from_le_bytes(word)),
        u64::from_le_bytes(count),
    )))
}

fn audit(input: &Path, cells: &Path, exact: bool) -> Res<()> {
    let rows = rows(input)?;
    let mut expected = BTreeMap::<Cell, u64>::new();
    let mut mass = [0u64; 9];
    let mut start = 0;
    for (i, &(id, reset, mask)) in rows.iter().enumerate() {
        if reset {
            start = i;
        }
        if reset || !mask {
            continue;
        }
        for (tier, &k) in ORDERS.iter().enumerate().filter(|(_, k)| **k <= i - start) {
            mass[tier] += 1;
            if exact {
                let key = rows[i - k..i].iter().map(|v| v.0).collect();
                *expected.entry((k, key, id)).or_default() += 1;
            }
        }
    }
    let mut actual = [0u64; 9];
    let mut distinct = [0u64; 9];
    let mut previous = None;
    let mut reader = BufReader::new(fs::File::open(cells)?);
    while let Some((key, count)) = read_cell(&mut reader)? {
        if count == 0 || previous.as_ref().is_some_and(|p| p >= &key) {
            return Err("unsorted, duplicate or zero cell".into());
        }
        let tier = ORDERS.binary_search(&key.0).map_err(|_| "invalid order")?;
        if exact && expected.remove(&key) != Some(count) {
            return Err("original key, successor or count mismatch".into());
        }
        actual[tier] = actual[tier].checked_add(count).ok_or("count overflow")?;
        distinct[tier] += 1;
        previous = Some(key);
    }
    if actual != mass || !expected.is_empty() {
        return Err("missing key or lost per-tier votes".into());
    }
    for (tier, k) in ORDERS.iter().enumerate() {
        println!("{k}\t{}\t{}", mass[tier], distinct[tier]);
    }
    Ok(())
}

fn fixture(tsv: &Path, dir: &Path) -> Res<()> {
    fs::create_dir(dir)?;
    let mut shards = [Vec::new(), Vec::new()];
    let mut n = 0;
    for line in BufReader::new(fs::File::open(tsv)?).lines() {
        let line = line?;
        let parts = line.split('\t').collect::<Vec<_>>();
        if parts.len() != 3 {
            return Err("bad fixture".into());
        }
        let reset = parts[0].parse::<u8>()?;
        n += usize::from(reset);
        let id = parts[1].parse::<u16>()?;
        let mask = parts[2].parse::<u8>()?;
        shards[n % 2].extend_from_slice(&[id as u8, (id >> 8) as u8, reset, mask]);
    }
    // Each local winner has four votes; the globally strongest rival has 3+3.
    for (shard, buf) in shards.iter_mut().enumerate() {
        for id in [50000u16 + shard as u16; 4]
            .into_iter()
            .chain([60000u16; 3])
        {
            for (token, reset, mask) in [(1540u16, 1, 0), (id, 0, 1), (1, 0, 1)] {
                buf.extend_from_slice(&[token as u8, (token >> 8) as u8, reset, mask]);
            }
        }
        fs::write(dir.join(format!("shard-{shard}.bin")), buf)?;
    }
    fs::write(dir.join("joined.bin"), shards.concat())?;
    Ok(())
}

fn tsv(input: &Path, output: &Path) -> Res<()> {
    let mut writer = BufWriter::new(fs::File::create_new(output)?);
    for (id, reset, mask) in rows(input)? {
        writeln!(writer, "{}\t{id}\t{}", u8::from(reset), u8::from(mask))?;
    }
    writer.flush()?;
    Ok(())
}

fn main() -> Res<()> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    match args.as_slice() {
        [mode, src, out] if mode == "fixture" => fixture(src.as_ref(), out.as_ref()),
        [mode, src, out] if mode == "tsv" => tsv(src.as_ref(), out.as_ref()),
        [mode, src, out] if mode == "exact" || mode == "mass" => {
            audit(src.as_ref(), out.as_ref(), mode == "exact")
        }
        _ => Err(
            "fixture source.tsv dir | tsv input.bin output.tsv | exact|mass input.bin output.cells"
                .into(),
        ),
    }
}
