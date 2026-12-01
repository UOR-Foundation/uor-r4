use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const ORDERS: [usize; 9] = [0, 1, 2, 4, 8, 16, 24, 32, 64];
const PARENT_IDS: usize = 100_472_502;
const ADAPT_HISTORIES: usize = 178;
const PARENT_HISTORIES: usize = 426_590;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn require(ok: bool, failure: &str) -> Result<()> {
    if !ok {
        return Err(failure.to_owned().into());
    }
    Ok(())
}

fn id_at(bytes: &[u8], position: usize) -> u16 {
    let offset = 2 * position;
    u16::from_le_bytes([bytes[offset], bytes[offset + 1]])
}

fn sha256(bytes: &[u8]) -> Result<String> {
    let mut child = Command::new("sha256sum")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    child
        .stdin
        .take()
        .ok_or("missing SHA stdin")?
        .write_all(bytes)?;
    let result = child.wait_with_output()?;
    require(result.status.success(), "SHA computation failed")?;
    Ok(String::from_utf8(result.stdout)?
        .split_whitespace()
        .next()
        .ok_or("missing SHA result")?
        .to_owned())
}

struct History<'a> {
    ids: &'a [u8],
    mask: Option<&'a [u8]>,
}

impl History<'_> {
    fn len(&self) -> usize {
        self.ids.len() / 2
    }

    fn mask(&self, position: usize) -> u8 {
        match self.mask {
            Some(mask) => mask[position],
            None => u8::from(id_at(self.ids, position) != 0),
        }
    }
}

fn splitmix64(mut word: u64) -> u64 {
    word = word.wrapping_add(0x9E37_79B9_7F4A_7C15);
    word = (word ^ (word >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    word = (word ^ (word >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    word ^ (word >> 31)
}

fn verify_parent<'a>(corpus: &'a [u8], exposure: &Path) -> Result<Vec<History<'a>>> {
    require(
        corpus.len() == 64 + 2 * PARENT_IDS
            && &corpus[..4] == b"UORT"
            && u64::from_le_bytes(corpus[8..16].try_into()?) == PARENT_IDS as u64,
        "invalid parent UORT header or length",
    )?;
    let ids = &corpus[64..];
    require(id_at(ids, 0) == 0, "parent lacks initial BOS")?;

    let mut expected = Vec::with_capacity(PARENT_HISTORIES);
    let mut bos = 0;
    let mut docs = (0..PARENT_IDS).filter(|&i| id_at(ids, i) == 0);
    let mut previous = docs.next().ok_or("parent lacks documents")?;
    for boundary in docs.chain([PARENT_IDS]) {
        bos += 1;
        for start in (previous..boundary).step_by(257) {
            let length = 257.min(boundary - start);
            if length >= 2 {
                expected.push((start, length));
            }
        }
        previous = boundary;
    }
    require(
        bos == 71_876 && expected.len() == PARENT_HISTORIES,
        "parent boundary census mismatch",
    )?;
    // Rebuild the parent trainer's first-epoch ordering from those extents.
    let mut rng = splitmix64(20261128 ^ 0x517C_C1B7_2722_0A95);
    for i in (1..expected.len()).rev() {
        rng = splitmix64(rng);
        expected.swap(i, (rng % (i as u64 + 1)) as usize);
    }

    let schedule = fs::read(exposure.join("ledger/schedule.u64le"))?;
    let targets = fs::read(exposure.join("ledger/ordered-targets.u16le"))?;
    require(
        schedule.len() == 32 * PARENT_HISTORIES && targets.len() == 2 * 100_045_687,
        "parent schedule or target ledger length mismatch",
    )?;
    let mut offset = 0;
    let mut histories = Vec::with_capacity(PARENT_HISTORIES);
    for (ordinal, entry) in schedule.chunks_exact(32).enumerate() {
        let word = |i: usize| -> Result<usize> {
            Ok(usize::try_from(u64::from_le_bytes(
                entry[8 * i..8 * i + 8].try_into()?,
            ))?)
        };
        let (batch, row, start, length) = (word(0)?, word(1)?, word(2)?, word(3)?);
        require(
            batch == ordinal / 128 && row == ordinal % 128 && expected[ordinal] == (start, length),
            "parent shuffled schedule identity or extent mismatch",
        )?;
        let bytes = &ids[2 * start..2 * (start + length)];
        let next = offset + (length - 1) * 2;
        require(
            targets.get(offset..next) == Some(&bytes[2..]),
            "parent ordered target mismatch",
        )?;
        histories.push(History {
            ids: bytes,
            mask: None,
        });
        offset = next;
    }
    require(
        offset == targets.len(),
        "parent schedule omits a history or target",
    )?;
    Ok(histories)
}

fn verify_adaptation<'a>(
    tokens: &'a [u8],
    mask: &'a [u8],
    targets: &[u8],
    extents: &str,
) -> Result<Vec<History<'a>>> {
    require(
        tokens.len() == 2 * mask.len() && mask.len() == 177_895 && targets.len() == 11_800,
        "adaptation token, mask or target file length mismatch",
    )?;
    let mut histories = Vec::new();
    let mut raw_offset = 0;
    let mut target_offset = 0;
    for line in extents.lines() {
        let fields: Vec<_> = line.split('\t').collect();
        let [index, start, length, opening, prefix, labels, first_id, prefix_hash, target_hash, prior_eos] =
            fields.as_slice()
        else {
            return Err("invalid adaptation receipt fields".into());
        };
        let (start, length, opening) = (
            start.parse::<usize>()?,
            length.parse::<usize>()?,
            opening.parse::<usize>()?,
        );
        let end = start
            .checked_add(length)
            .ok_or("adaptation extent overflow")?;
        require(
            index.parse::<usize>()? == histories.len() + 1
                && start == raw_offset
                && end <= mask.len()
                && opening > 0
                && opening + 1 < length
                && opening == prefix.parse::<usize>()?
                && length - opening == labels.parse::<usize>()?,
            "adaptation receipt order, opening or extent mismatch",
        )?;
        let ids = &tokens[2 * start..2 * end];
        let flags = &mask[start..end];
        let observed_eos = (1..opening)
            .filter(|&i| id_at(ids, i) == 1)
            .map(|i| i.to_string())
            .collect::<Vec<_>>()
            .join(",");
        require(
            id_at(ids, 0) == 0
                && id_at(ids, length - 1) == 1
                && id_at(ids, opening) == first_id.parse::<u16>()?
                && (1..opening).all(|i| (1..4096).contains(&id_at(ids, i)))
                && (opening..length - 1).all(|i| (2..4096).contains(&id_at(ids, i)))
                && observed_eos == *prior_eos
                && flags[..opening].iter().all(|&m| m == 0)
                && flags[opening..].iter().all(|&m| m == 1),
            "adaptation history, mask, original IDs or EOS mismatch",
        )?;
        let (prefix_bytes, label_bytes) = ids.split_at(2 * opening);
        let next = target_offset + label_bytes.len();
        require(
            sha256(prefix_bytes)? == *prefix_hash
                && sha256(label_bytes)? == *target_hash
                && targets.get(target_offset..next) == Some(label_bytes),
            "adaptation prefix hash, target hash or ordered target mismatch",
        )?;
        histories.push(History {
            ids,
            mask: Some(flags),
        });
        raw_offset = end;
        target_offset = next;
    }
    require(
        histories.len() == ADAPT_HISTORIES
            && raw_offset == mask.len()
            && target_offset == targets.len(),
        "adaptation omitted a history or target",
    )?;
    Ok(histories)
}

fn write_stratum(
    dir: &Path,
    stratum: &str,
    histories: &[History<'_>],
    cap: usize,
    inventory: &mut impl Write,
    orders: &mut impl Write,
) -> Result<()> {
    let mut first = 0;
    let mut shard = 0;
    while first < histories.len() {
        let mut end = first;
        let mut rows = 0;
        while end < histories.len() && histories[end].len() <= cap - rows {
            rows += histories[end].len();
            end += 1;
        }
        require(end > first, "history exceeds shard row capacity")?;
        let name = format!("{stratum}-{shard:06}.bin");
        let shard_path = dir.join(&name);
        let mut payload = Vec::with_capacity(4 * rows);
        let mut eligible = [0_usize; ORDERS.len()];
        for history in &histories[first..end] {
            for (position, id) in history.ids.chunks_exact(2).enumerate() {
                let reset = position == 0;
                let mask = history.mask(position);
                payload.extend_from_slice(&[id[0], id[1], u8::from(reset), mask]);
                if !reset && mask == 1 {
                    for (i, _) in ORDERS
                        .iter()
                        .enumerate()
                        .take_while(|(_, order)| **order <= position)
                    {
                        eligible[i] += 1;
                    }
                }
            }
        }
        File::create_new(&shard_path)?.write_all(&payload)?;
        let readback = fs::read(shard_path)?;
        require(
            payload == readback && readback.len() == 4 * rows,
            "shard write/read mismatch",
        )?;
        let mut actual = [0_usize; ORDERS.len()];
        let mut position = 0;
        let mut resets = 0;
        for row in readback.chunks_exact(4) {
            match row[2] {
                0 => position += 1,
                1 => {
                    position = 0;
                    resets += 1;
                }
                _ => return Err("invalid reset flag".into()),
            }
            require(row[3] <= 1, "invalid mask flag")?;
            if position > 0 && row[3] == 1 {
                for (count, order) in actual.iter_mut().zip(ORDERS) {
                    *count += usize::from(order <= position);
                }
            }
        }
        require(
            actual == eligible && resets == end - first,
            "shard count or reset readback mismatch",
        )?;
        writeln!(
            inventory,
            "{name}\t{stratum}\t{first}\t{end}\t{rows}\t{}",
            eligible[0]
        )?;
        for (order, count) in ORDERS.into_iter().zip(eligible) {
            writeln!(orders, "{name}\t{order}\t{count}")?;
        }
        first = end;
        shard += 1;
    }
    Ok(())
}

fn write_set(name: &str, parent: &[History<'_>], adapt: &[History<'_>], cap: usize) -> Result<()> {
    let path = PathBuf::from(name);
    fs::create_dir(&path)?;
    let mut inventory = BufWriter::new(File::create_new(path.join("shards.tsv"))?);
    let mut orders = BufWriter::new(File::create_new(path.join("orders.tsv"))?);
    writeln!(
        inventory,
        "name\tstratum\thistory_start\thistory_end\toriginal_rows\ttarget_rows"
    )?;
    writeln!(orders, "name\torder\teligible_updates")?;
    write_stratum(&path, "parent", parent, cap, &mut inventory, &mut orders)?;
    write_stratum(&path, "adapt", adapt, cap, &mut inventory, &mut orders)?;
    inventory.flush()?;
    orders.flush()?;
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [corpus, exposure, adapt, extents, prefix, cap] = args.as_slice() else {
        return Err("expected CORPUS EXPOSURE ADAPT EXTENTS PARENT_PREFIX CAP".into());
    };
    let (prefix, cap) = (prefix.parse::<usize>()?, cap.parse::<usize>()?);
    require(
        (2..=PARENT_HISTORIES).contains(&prefix) && (1..=32768).contains(&cap),
        "invalid parent prefix or shard size",
    )?;
    let exposure = Path::new(exposure);
    let adapt = Path::new(adapt);
    let corpus = fs::read(corpus)?;
    let parent = verify_parent(&corpus, exposure)?;
    let tokens = fs::read(adapt.join("tokens.u16le"))?;
    let mask = fs::read(adapt.join("mask.u8"))?;
    let adaptation = verify_adaptation(
        &tokens,
        &mask,
        &fs::read(exposure.join("current-targets.u16le"))?,
        &fs::read_to_string(extents)?,
    )?;
    write_set("pilot", &parent[..prefix], &adaptation, cap)?;
    write_set("small", &parent[..2], &adaptation[..2], cap)?;
    println!(
        "Complete parent source and ordered ledger verified: 426590 histories, 100045687 targets"
    );
    println!("Complete adaptation prefix, mask, and target ledgers verified: 178 histories, 5900 targets");
    println!("Pilot parent histories={prefix}, adaptation histories=178, shard cap={cap}; small histories=2+2");
    Ok(())
}
