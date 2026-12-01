//! Finite exact original-ID suffix count comparator.
//!
//! The artifact has an eight-byte magic followed by nine little-endian u64 row
//! counts, in order-tier order. Each tier contains strictly sorted records of
//! that tier's u16 key IDs, a u16 winner ID and a positive u64 winner count.
//! No offsets, padding, or auxiliary in-memory index are needed for lookup.
#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::env;
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, BufWriter, Write};

#[path = "../exact_suffix_table.rs"]
mod exact_suffix_table;

#[cfg(test)]
use exact_suffix_table::MAX_ORDER;
use exact_suffix_table::{
    ids, invalid, width, winner, History, Table, Winner, HEADER_BYTES, MAGIC, ORDERS,
};

// The qualified physical emitter uses a bounded finite fixture.
const MAX_INPUT_ROWS: usize = 65_536;
type Result<T> = io::Result<T>;

fn decimal<T: std::str::FromStr>(value: &str) -> Result<T> {
    if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(invalid("expected unsigned decimal integer"));
    }
    value
        .parse()
        .map_err(|_| invalid("decimal integer out of range"))
}

fn fields(line: &str) -> Result<(&str, &str, &str)> {
    let mut fields = line.split('\t');
    match (fields.next(), fields.next(), fields.next(), fields.next()) {
        (Some(first), Some(second), Some(third), None) => Ok((first, second, third)),
        _ => Err(invalid("expected exactly three TSV fields")),
    }
}

fn bit(value: &str) -> Result<bool> {
    match value {
        "0" => Ok(false),
        "1" => Ok(true),
        _ => Err(invalid("expected 0 or 1")),
    }
}

type Candidates = BTreeMap<Vec<u16>, BTreeMap<u16, u64>>;
type Tier = Vec<(Vec<u16>, Winner)>;

fn collect(rows: impl BufRead, events: impl BufRead) -> Result<[Candidates; ORDERS.len()]> {
    let mut counts: [Candidates; ORDERS.len()] = std::array::from_fn(|_| BTreeMap::new());
    let mut events = events.lines();
    let mut history = History::new();
    let mut rows = rows.split(b'\n').peekable();
    if rows.peek().is_none() {
        return Err(invalid("training input must contain at least one row"));
    }
    for (row, line) in rows.enumerate() {
        let line = line?;
        if row == MAX_INPUT_ROWS || !(5..=9).contains(&line.len()) {
            return Err(invalid("invalid or oversized training input"));
        }
        let line = std::str::from_utf8(&line).map_err(|_| invalid("invalid training input"))?;
        let (reset, id, mask) = fields(line)?;
        let id = decimal::<u16>(id)?;
        let reset = bit(reset)?;
        if row == 0 && !reset {
            return Err(invalid("first training row must reset history"));
        }
        if reset {
            history.len = 0;
        }
        if bit(mask)? && history.len != 0 {
            for (tier, order) in counts.iter_mut().zip(ORDERS) {
                if order > history.len {
                    break;
                }
                let line = events
                    .next()
                    .transpose()?
                    .ok_or_else(|| invalid(format!("missing event at row {row} order {order}")))?;
                let (event_row, event_order, event_id) = fields(&line)?;
                if (
                    decimal(event_row)?,
                    decimal(event_order)?,
                    decimal(event_id)?,
                ) != (row, order, id)
                {
                    return Err(invalid(format!(
                        "event does not match expected row {row} order {order} target {id}"
                    )));
                }
                let count = tier
                    .entry(history.suffix(order).to_vec())
                    .or_default()
                    .entry(id)
                    .or_default();
                *count = count
                    .checked_add(1)
                    .ok_or_else(|| invalid("count overflow"))?;
            }
        }
        history.push(id);
    }
    if events.next().transpose()?.is_some() {
        return Err(invalid("unexpected extra event"));
    }
    Ok(counts)
}

fn freeze(counts: [Candidates; ORDERS.len()], budget: usize) -> Result<Vec<u8>> {
    let mut remaining = budget
        .checked_sub(HEADER_BYTES)
        .ok_or_else(|| invalid("budget smaller than artifact header"))?;
    let mut retained: [Tier; ORDERS.len()] = std::array::from_fn(|_| Vec::new());
    for (candidates, rows) in counts.into_iter().zip(&mut retained) {
        for (key, targets) in candidates {
            // For equal support max_by_key chooses the smallest original target ID.
            let winner = targets
                .into_iter()
                .max_by_key(|&(id, count)| (count, std::cmp::Reverse(id)))
                .ok_or_else(|| invalid("observed key has no targets"))?;
            rows.push((key, winner));
        }
        // A tier's ranking uses only TRAIN winner support and its exact keys.
        rows.sort_unstable_by(|(key_a, (_, count_a)), (key_b, (_, count_b))| {
            count_b.cmp(count_a).then_with(|| key_a.cmp(key_b))
        });
    }
    let mut kept = [0; ORDERS.len()];
    kept[0] = retained[0].len();
    remaining = remaining
        .checked_sub(kept[0] * width(0))
        .ok_or_else(|| invalid("budget too small for observed unconditional winner"))?;

    // Reserve equal byte shares for every nonzero tier. Pool unspent bytes
    // and fill with whole rows longest tier first, using the same rankings.
    let share = remaining / (ORDERS.len() - 1);
    for index in 1..ORDERS.len() {
        let width = width(ORDERS[index]);
        kept[index] = retained[index].len().min(share / width);
        remaining -= kept[index] * width;
    }
    for index in (1..ORDERS.len()).rev() {
        let width = width(ORDERS[index]);
        let added = (retained[index].len() - kept[index]).min(remaining / width);
        kept[index] += added;
        remaining -= added * width;
    }
    for (rows, count) in retained.iter_mut().zip(kept) {
        rows.truncate(count);
        rows.sort_unstable_by(|a, b| a.0.cmp(&b.0));
    }

    let mut bytes = Vec::with_capacity(budget - remaining);
    bytes.extend_from_slice(MAGIC);
    for rows in &retained {
        bytes.extend_from_slice(&(rows.len() as u64).to_le_bytes());
    }
    for rows in retained {
        for (key, (id, count)) in rows {
            for token in key {
                bytes.extend_from_slice(&token.to_le_bytes());
            }
            bytes.extend_from_slice(&id.to_le_bytes());
            bytes.extend_from_slice(&count.to_le_bytes());
        }
    }
    Ok(bytes)
}

impl Table<'_> {
    fn read(&self, mut history: History, cap: usize, eos: u16, mut out: impl Write) -> Result<()> {
        for step in 0..cap {
            let Some((order, (id, count))) = self.lookup(&history) else {
                return writeln!(out, "stop\tmiss");
            };
            writeln!(out, "{step}\t{order}\t{id}\t{count}")?;
            history.push(id);
            if id == eos {
                return writeln!(out, "stop\teos");
            }
        }
        writeln!(out, "stop\tcap")
    }

    fn dump(&self, mut out: impl Write) -> Result<()> {
        for (&order, tier) in ORDERS.iter().zip(self.tiers) {
            for record in tier.chunks_exact(width(order)) {
                for (index, id) in ids(&record[..2 * order]).enumerate() {
                    if index != 0 {
                        write!(out, ",")?;
                    }
                    write!(out, "{id}")?;
                }
                let (id, count) = winner(record, order);
                writeln!(out, "\t{id}\t{count}")?;
            }
        }
        Ok(())
    }
}

fn prompt_history(prompt: &str) -> Result<History> {
    let mut history = History::new();
    if !prompt.is_empty() {
        for id in prompt.split(',') {
            history.push(decimal(id)?);
        }
    }
    Ok(history)
}

fn run(args: &[String]) -> Result<()> {
    match args {
        [command, rows, events, budget, output] if command == "pack" => {
            let budget = decimal(budget)?;
            let counts = collect(
                BufReader::new(File::open(rows)?),
                BufReader::new(File::open(events)?),
            )?;
            let bytes = freeze(counts, budget)?;
            File::create_new(output)?.write_all(&bytes)
        }
        [command, artifact, cap, eos, prompt] if command == "read" => {
            let history = prompt_history(prompt)?;
            let bytes = fs::read(artifact)?;
            let mut out = BufWriter::new(io::stdout().lock());
            Table::open(&bytes, None)?.read(history, decimal(cap)?, decimal(eos)?, &mut out)?;
            out.flush()
        }
        [command, artifact] if command == "dump" => {
            let bytes = fs::read(artifact)?;
            let mut out = BufWriter::new(io::stdout().lock());
            Table::open(&bytes, None)?.dump(&mut out)?;
            out.flush()
        }
        _ => Err(invalid(
            "usage: exact-suffix-count pack INPUT.tsv EVENTS.tsv MAX_TABLE_BYTES OUTPUT.bin\n\
                    exact-suffix-count read TABLE.bin CAP EOS_ID PROMPT_IDS_CSV\n\
                    exact-suffix-count dump TABLE.bin",
        )),
    }
}

fn main() -> io::Result<()> {
    run(&env::args().skip(1).collect::<Vec<_>>())
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROWS: &[u8] =
        b"1\t300\t1\n0\t400\t0\n0\t65535\t1\n1\t300\t1\n0\t400\t0\n0\t511\t1\n0\t12\t1\n";
    const EVENTS: &[u8] = b"2\t0\t65535\n2\t1\t65535\n2\t2\t65535\n5\t0\t511\n5\t1\t511\n5\t2\t511\n6\t0\t12\n6\t1\t12\n6\t2\t12\n";

    #[test]
    fn mask_reset_tie_and_self_fed_eos() -> Result<()> {
        let bytes = freeze(collect(ROWS, EVENTS)?, 1024)?;
        let table = Table::open(&bytes, None)?;
        let mut output = Vec::new();
        table.read(prompt_history("300,400")?, 2, 12, &mut output)?;
        assert_eq!(output, b"0\t2\t511\t1\n1\t2\t12\t1\nstop\teos\n");
        output.clear();
        table.read(prompt_history("")?, 1, 65000, &mut output)?;
        assert_eq!(output, b"0\t0\t12\t1\nstop\tcap\n");
        Ok(())
    }

    #[test]
    fn invalid_or_incomplete_coordinates_are_rejected() {
        for events in [
            &EVENTS[..EVENTS.len() - 8],
            b"2\t0\t511\n",
            b"1\t0\t400\n",
            b"3\t1\t300\n",
            b"2\t0\t65535\n2\t0\t65535\n",
            b"2\t0\t65535\n2\t1\t",
        ] {
            assert!(collect(ROWS, events).is_err());
        }
        assert!(collect(ROWS, [EVENTS, b"7\t0\t3\n"].concat().as_slice()).is_err());
        assert!(collect(&b""[..], &b""[..]).is_err());
        assert!(collect(&b"0\t1\t1\n"[..], &b""[..]).is_err());
        assert!(collect(&b"1\t1\t1\r\n"[..], &b""[..]).is_err());
        assert!(collect(&b"1\t000001\t1\n"[..], &b""[..]).is_err());
        let oversized = b"1\t1\t1\n".repeat(MAX_INPUT_ROWS + 1);
        assert!(collect(oversized.as_slice(), &b""[..]).is_err());
    }

    #[test]
    fn lookup_distinguishes_full_order_64_keys_after_history_rollover() -> Result<()> {
        let mut counts: [Candidates; ORDERS.len()] = std::array::from_fn(|_| BTreeMap::new());
        counts[0].insert(vec![], BTreeMap::from([(1, 3)]));
        let mut first = vec![62000; MAX_ORDER];
        let mut second = first.clone();
        first[0] = 256;
        second[0] = 512;
        counts[8].insert(first.clone(), BTreeMap::from([(300, 2)]));
        counts[8].insert(second.clone(), BTreeMap::from([(400, 1)]));
        let bytes = freeze(counts, 366)?;
        let table = Table::open(&bytes, None)?;
        assert_eq!(bytes.len(), 366);
        for (key, expected) in [(first, (300, 2)), (second, (400, 1))] {
            let mut history = History::new();
            history.push(64000);
            for id in key {
                history.push(id);
            }
            assert_eq!(table.lookup(&history), Some((64, expected)));
        }
        Ok(())
    }

    #[test]
    fn budget_charges_header_and_pools_subrow_shares() -> Result<()> {
        let pack = |budget| freeze(collect(ROWS, EVENTS)?, budget);
        assert!(pack(79).is_err());
        assert!(pack(89).is_err());
        assert_eq!(pack(90)?.len(), 90);
        let bytes = pack(104)?;
        assert_eq!(bytes.len(), 104);
        let mut output = Vec::new();
        Table::open(&bytes, None)?.dump(&mut output)?;
        assert_eq!(output, b"\t12\t1\n300,400\t511\t1\n");
        Ok(())
    }

    #[test]
    fn malformed_artifacts_fail_before_reading_and_empty_table_misses() -> Result<()> {
        let packed = freeze(collect(ROWS, EVENTS)?, 1024)?;
        for length in 0..packed.len() {
            assert!(Table::open(&packed[..length], None).is_err());
        }
        let mut malformed = packed.clone();
        malformed[0] = 0;
        assert!(Table::open(&malformed, None).is_err());
        let mut malformed = packed.clone();
        malformed[82..90].fill(0);
        assert!(Table::open(&malformed, None).is_err());
        let mut malformed = packed.clone();
        malformed[102..104].copy_from_slice(&packed[90..92]);
        assert!(Table::open(&malformed, None).is_err());
        let mut malformed = packed;
        malformed.push(0);
        assert!(Table::open(&malformed, None).is_err());

        let empty = freeze(collect(&b"1\t1\t1\n"[..], &b""[..])?, 80)?;
        let table = Table::open(&empty, None)?;
        let mut output = Vec::new();
        table.read(prompt_history("")?, 1, 0, &mut output)?;
        assert_eq!(output, b"stop\tmiss\n");
        output.clear();
        table.read(prompt_history("")?, 0, 0, &mut output)?;
        assert_eq!(output, b"stop\tcap\n");
        Ok(())
    }

    #[test]
    fn byte_shares_keep_short_and_long_keys_under_competing_demand() -> Result<()> {
        let mut counts: [Candidates; ORDERS.len()] = std::array::from_fn(|_| BTreeMap::new());
        counts[0].insert(vec![], BTreeMap::from([(500, 200)]));
        for key in 0..100 {
            counts[1].insert(vec![key], BTreeMap::from([(500, 1)]));
            counts[8].insert(vec![key; MAX_ORDER], BTreeMap::from([(500, 1)]));
        }
        counts[1].insert(vec![99], BTreeMap::from([(500, 2)]));
        counts[8].insert(vec![99; MAX_ORDER], BTreeMap::from([(500, 2)]));

        let budget = HEADER_BYTES + width(0) + 8 * width(MAX_ORDER);
        let bytes = freeze(counts, budget)?;
        let table = Table::open(&bytes, None)?;
        assert_eq!(table.tiers[1].len() / width(1), 11);
        assert_eq!(table.tiers[8].len() / width(MAX_ORDER), 7);
        assert!(bytes.len() <= budget);
        assert!(budget - bytes.len() < width(1));
        let mut short = History::new();
        short.push(99);
        assert_eq!(table.lookup(&short), Some((1, (500, 2))));
        assert_eq!(table.lookup(&History::new()), Some((0, (500, 200))));
        Ok(())
    }
}
