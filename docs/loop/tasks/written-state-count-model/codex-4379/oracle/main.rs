#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::error::Error;
use std::fmt::Write as _;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
type Winner = (u16, usize);
type Winners = BTreeMap<Vec<u16>, Winner>;
const ORDERS: [usize; 9] = [0, 1, 2, 4, 8, 16, 24, 32, 64];
const EOS: u16 = 65535;
const LARGE_BUDGET: u64 = 1_000_000;
const BOUNDED_BUDGET: usize = 400;
const HEADER_BYTES: usize = 80;

struct Row {
    reset: bool,
    id: u16,
    mask: bool,
}

fn sequence(rows: &mut Vec<Row>, context: &[u16], targets: &[u16]) {
    rows.extend(
        context
            .iter()
            .chain(targets)
            .enumerate()
            .map(|(i, &id)| Row {
                reset: i == 0,
                id,
                // An intentionally marked reset row must still remain context-only.
                mask: i == 0 || i >= context.len(),
            }),
    );
}

fn long(first: u16) -> Vec<u16> {
    let mut prompt = vec![first];
    prompt.extend([300; 63]);
    prompt
}

fn fixture_rows() -> Vec<Row> {
    let mut rows = Vec::new();
    sequence(&mut rows, &long(501), &[610, EOS]);
    sequence(&mut rows, &long(502), &[611]);
    sequence(&mut rows, &long(502), &[611]);
    sequence(&mut rows, &[320; 32], &[620]);
    sequence(&mut rows, &[324; 24], &[624]);
    sequence(&mut rows, &[316; 16], &[615]);
    sequence(&mut rows, &[316; 16], &[614]);
    for _ in 0..5 {
        sequence(&mut rows, &[400], &[777]);
    }
    rows
}

fn derive(rows: &[Row]) -> Result<(String, Winners)> {
    let mut events = String::new();
    let mut frequencies = BTreeMap::<Vec<u16>, BTreeMap<u16, usize>>::new();
    for (position, row) in rows.iter().enumerate() {
        if row.reset || !row.mask {
            continue;
        }
        // Walk the input backwards from each target independently. Include the
        // reset token as context, then stop. Context masks are irrelevant.
        let mut prior = Vec::new();
        for context in rows[..position].iter().rev().take(64) {
            prior.push(context.id);
            if context.reset {
                break;
            }
        }
        for order in ORDERS.into_iter().take_while(|&order| order <= prior.len()) {
            writeln!(events, "{position}\t{order}\t{}", row.id)?;
            let key = prior[..order].iter().rev().copied().collect();
            *frequencies
                .entry(key)
                .or_default()
                .entry(row.id)
                .or_default() += 1;
        }
    }

    let mut winners = Winners::new();
    for (key, histogram) in frequencies {
        // Visit IDs in ascending order and replace only on a strict increase.
        let mut winner = (0, 0);
        for (id, count) in histogram {
            if count > winner.1 {
                winner = (id, count);
            }
        }
        winners.insert(key, winner);
    }
    Ok((events, winners))
}

struct Trace<'a> {
    name: &'a str,
    prompt: Vec<u16>,
    cap: usize,
    expected: &'a str,
}

fn traces() -> Vec<Trace<'static>> {
    vec![
        Trace {
            name: "order64-eos",
            prompt: long(501),
            cap: 2,
            expected: "0\t64\t610\t1\n1\t64\t65535\t1\nstop\teos\n",
        },
        Trace {
            name: "order64-contrast-cap",
            prompt: long(502),
            cap: 1,
            expected: "0\t64\t611\t2\nstop\tcap\n",
        },
        Trace {
            name: "order32-same-63-suffix",
            prompt: long(599),
            cap: 1,
            expected: "0\t32\t611\t2\nstop\tcap\n",
        },
        Trace {
            name: "order32",
            prompt: vec![320; 40],
            cap: 1,
            expected: "0\t32\t620\t1\nstop\tcap\n",
        },
        Trace {
            name: "order24",
            prompt: vec![324; 32],
            cap: 1,
            expected: "0\t24\t624\t1\nstop\tcap\n",
        },
        Trace {
            name: "order16-tie",
            prompt: vec![316; 24],
            cap: 1,
            expected: "0\t16\t614\t1\nstop\tcap\n",
        },
        Trace {
            name: "unseen-id-falls-to-zero",
            prompt: vec![65534],
            cap: 2,
            expected: "0\t0\t777\t5\n1\t0\t777\t5\nstop\tcap\n",
        },
        Trace {
            name: "zero-cap",
            prompt: long(501),
            cap: 0,
            expected: "stop\tcap\n",
        },
    ]
}

fn bounded_traces() -> [Trace<'static>; 2] {
    [
        Trace {
            name: "budget-retains-most-supported-order64",
            prompt: long(502),
            cap: 1,
            expected: "0\t64\t611\t2\nstop\tcap\n",
        },
        Trace {
            name: "budget-prunes-exact-only-fallback",
            prompt: long(501),
            cap: 1,
            expected: "0\t16\t611\t2\nstop\tcap\n",
        },
    ]
}

fn miss_trace() -> Trace<'static> {
    Trace {
        name: "unseen-id-miss-without-unigram",
        prompt: vec![65534],
        cap: 1,
        expected: "stop\tmiss\n",
    }
}

fn csv(ids: &[u16]) -> String {
    ids.iter().map(u16::to_string).collect::<Vec<_>>().join(",")
}

fn invalid(message: impl Into<String>) -> Box<dyn Error> {
    io::Error::new(io::ErrorKind::InvalidData, message.into()).into()
}

fn compare(label: &str, actual: &str, expected: &str) -> Result<()> {
    if actual == expected {
        return Ok(());
    }
    let mismatch = actual
        .lines()
        .zip(expected.lines())
        .position(|(a, b)| a != b)
        .unwrap_or_else(|| actual.lines().count().min(expected.lines().count()));
    Err(invalid(format!(
        "{label} differs at line {}: actual {:?}, expected {:?}",
        mismatch + 1,
        actual.lines().nth(mismatch),
        expected.lines().nth(mismatch)
    )))
}

fn command(tool: &Path, args: &[&str]) -> Result<Output> {
    Ok(Command::new(tool).args(args).output()?)
}

fn success(tool: &Path, args: &[&str]) -> Result<String> {
    let output = command(tool, args)?;
    if !output.status.success() {
        return Err(invalid(format!(
            "{args:?} failed: {}",
            String::from_utf8_lossy(&output.stderr)
        )));
    }
    Ok(String::from_utf8(output.stdout)?)
}

fn reject(tool: &Path, args: &[&str]) -> Result<()> {
    if command(tool, args)?.status.success() {
        return Err(invalid(format!("{args:?} unexpectedly succeeded")));
    }
    Ok(())
}

fn path_string(path: &Path) -> Result<&str> {
    path.to_str()
        .ok_or_else(|| invalid(format!("non-UTF-8 path: {}", path.display())))
}

fn dump(text: &str) -> Result<Winners> {
    let mut winners = Winners::new();
    for line in text.lines() {
        let fields: Vec<_> = line.split('\t').collect();
        let [key, id, count] = fields.as_slice() else {
            return Err(invalid(format!("invalid dump row: {line}")));
        };
        let key = if key.is_empty() {
            Vec::new()
        } else {
            key.split(',')
                .map(str::parse)
                .collect::<std::result::Result<_, _>>()?
        };
        if winners.insert(key, (id.parse()?, count.parse()?)).is_some() {
            return Err(invalid(format!("duplicate dump key: {line}")));
        }
    }
    Ok(winners)
}

fn compare_winners(actual: &Winners, expected: &Winners) -> Result<()> {
    for key in actual.keys().chain(expected.keys()) {
        if actual.get(key) != expected.get(key) {
            return Err(invalid(format!(
                "winner mismatch at {:?}: actual {:?}, expected {:?}",
                key,
                actual.get(key),
                expected.get(key)
            )));
        }
    }
    Ok(())
}

fn emit_fixture(directory: &Path) -> Result<()> {
    fs::create_dir(directory)?;
    let rows = fixture_rows();
    let (events, winners) = derive(&rows)?;
    let mut input = String::new();
    for row in rows {
        writeln!(
            input,
            "{}\t{}\t{}",
            u8::from(row.reset),
            row.id,
            u8::from(row.mask)
        )?;
    }
    fs::write(directory.join("input.tsv"), input)?;
    fs::write(directory.join("events.tsv"), events)?;
    let mut table = String::new();
    for (key, (id, count)) in winners {
        writeln!(table, "{}\t{id}\t{count}", csv(&key))?;
    }
    fs::write(directory.join("winners.tsv"), table)?;
    fs::write(directory.join("empty-input.tsv"), "1\t501\t1\n0\t610\t0\n")?;
    fs::write(directory.join("empty-events.tsv"), "")?;
    let mut manifest = String::new();
    let cases = traces()
        .into_iter()
        .map(|trace| ("unpruned.bin", trace))
        .chain(
            bounded_traces()
                .into_iter()
                .map(|trace| ("bounded.bin", trace)),
        )
        .chain([("empty.bin", miss_trace())]);
    for (table, trace) in cases {
        let expected_name = format!("{}.expected.tsv", trace.name);
        fs::write(directory.join(&expected_name), trace.expected)?;
        writeln!(
            manifest,
            "{table}\t{}\t{EOS}\t{}\t{expected_name}",
            trace.cap,
            csv(&trace.prompt)
        )?;
    }
    fs::write(directory.join("traces.tsv"), manifest)?;
    Ok(())
}

fn read_trace(tool: &Path, table: &Path, trace: &Trace<'_>) -> Result<()> {
    let actual = success(
        tool,
        &[
            "read",
            path_string(table)?,
            &trace.cap.to_string(),
            &EOS.to_string(),
            &csv(&trace.prompt),
        ],
    )?;
    compare(trace.name, &actual, trace.expected)
}

fn pack(tool: &Path, input: &Path, events: &Path, budget: u64, output: &Path) -> Result<()> {
    success(
        tool,
        &[
            "pack",
            path_string(input)?,
            path_string(events)?,
            &budget.to_string(),
            path_string(output)?,
        ],
    )?;
    Ok(())
}

fn corruptions(tool: &Path, directory: &Path, bytes: &[u8]) -> Result<()> {
    let mut wrong_magic = bytes.to_vec();
    wrong_magic[0] ^= 1;
    let mut appended = bytes.to_vec();
    appended.push(0);
    let mut wrong_payload = bytes.to_vec();
    let last = bytes.len() - 1;
    wrong_payload[bytes.len() - 8..].fill(0);
    for (name, corrupt) in [
        ("wrong-magic", wrong_magic.as_slice()),
        ("truncated", &bytes[..last]),
        ("trailing-byte", appended.as_slice()),
        ("zero-count", wrong_payload.as_slice()),
    ] {
        let path = directory.join(format!("{name}.bin"));
        fs::write(&path, corrupt)?;
        reject(tool, &["dump", path_string(&path)?])?;
        reject(
            tool,
            &["read", path_string(&path)?, "1", &EOS.to_string(), "501"],
        )?;
    }
    Ok(())
}

fn event_corruptions(tool: &Path, directory: &Path, input: &Path, events: &str) -> Result<()> {
    let (first, rest) = events
        .split_once('\n')
        .ok_or_else(|| invalid("empty fixture events"))?;
    let output = directory.join("invalid-events.bin");
    for (name, contents) in [
        ("missing-event", rest.to_owned()),
        ("duplicate-event", format!("{first}\n{events}")),
        ("mask-hole-event", format!("1\t0\t300\n{events}")),
        ("wrong-id-event", format!("64\t0\t611\n{rest}")),
    ] {
        let file = directory.join(format!("{name}.tsv"));
        fs::write(&file, contents)?;
        reject(
            tool,
            &[
                "pack",
                path_string(input)?,
                path_string(&file)?,
                &LARGE_BUDGET.to_string(),
                path_string(&output)?,
            ],
        )?;
    }
    Ok(())
}

fn row_bytes(order: usize) -> usize {
    10 + 2 * order
}

fn serialized_bytes(winners: &Winners) -> usize {
    HEADER_BYTES
        + winners
            .keys()
            .map(|key| row_bytes(key.len()))
            .sum::<usize>()
}

fn bounded_expected(full: &Winners) -> Result<Winners> {
    let zero = full
        .get(&[][..])
        .ok_or_else(|| invalid("no order-zero fixture row"))?;
    let mut bounded = Winners::from([(Vec::new(), *zero)]);
    let available = BOUNDED_BUDGET - serialized_bytes(&bounded);
    let share = available / (ORDERS.len() - 1);
    let rank = |order: usize| {
        let mut tier: Vec<_> = full.iter().filter(|(key, _)| key.len() == order).collect();
        tier.sort_by_key(|(key, (_, count))| (std::cmp::Reverse(*count), *key));
        tier
    };
    for order in ORDERS.into_iter().skip(1) {
        bounded.extend(
            rank(order)
                .into_iter()
                .take(share / row_bytes(order))
                .map(|(key, winner)| (key.clone(), *winner)),
        );
    }
    for order in ORDERS.into_iter().skip(1).rev() {
        let extra_rows = (BOUNDED_BUDGET - serialized_bytes(&bounded)) / row_bytes(order);
        let extras: Vec<_> = rank(order)
            .into_iter()
            .filter(|(key, _)| !bounded.contains_key(*key))
            .take(extra_rows)
            .map(|(key, winner)| (key.clone(), *winner))
            .collect();
        bounded.extend(extras);
    }
    Ok(bounded)
}

fn verify_bounds(
    tool: &Path,
    directory: &Path,
    input: &Path,
    events: &Path,
    full: &Winners,
) -> Result<(usize, usize)> {
    let bounded = directory.join("bounded.bin");
    let bounded_again = directory.join("bounded-again.bin");
    for path in [&bounded, &bounded_again] {
        pack(tool, input, events, BOUNDED_BUDGET as u64, path)?;
    }
    let bytes = fs::read(&bounded)?;
    if bytes != fs::read(&bounded_again)? {
        return Err(invalid("budgeted packing produced different bytes"));
    }
    let expected = bounded_expected(full)?;
    let actual = dump(&success(tool, &["dump", path_string(&bounded)?])?)?;
    compare_winners(&actual, &expected)?;
    if bytes.len() != serialized_bytes(&expected)
        || bytes.len() > BOUNDED_BUDGET
        || actual.len() >= full.len()
    {
        return Err(invalid(
            "budgeted pack did not produce the expected pruned byte size",
        ));
    }
    for trace in bounded_traces() {
        read_trace(tool, &bounded, &trace)?;
    }
    reject(
        tool,
        &[
            "pack",
            path_string(input)?,
            path_string(events)?,
            "89",
            path_string(&directory.join("below-required.bin"))?,
        ],
    )?;
    Ok((actual.len(), bytes.len()))
}

fn verify(directory: &Path, physical: &Path, tool: &Path) -> Result<()> {
    let (expected_events, expected_winners) = derive(&fixture_rows())?;
    compare(
        "event stream",
        &fs::read_to_string(physical)?,
        &expected_events,
    )?;
    let input = directory.join("input.tsv");
    let table = directory.join("unpruned.bin");
    pack(tool, &input, physical, LARGE_BUDGET, &table)?;
    let actual = dump(&success(tool, &["dump", path_string(&table)?])?)?;
    compare_winners(&actual, &expected_winners)?;
    for trace in traces() {
        read_trace(tool, &table, &trace)?;
    }
    let bytes = fs::read(&table)?;
    let expected_bytes = serialized_bytes(&expected_winners);
    if bytes.len() != expected_bytes {
        return Err(invalid(format!(
            "serialized bytes: {} != {expected_bytes}",
            bytes.len()
        )));
    }
    corruptions(tool, directory, &bytes)?;
    event_corruptions(tool, directory, &input, &expected_events)?;
    let (bounded_rows, bounded_bytes) =
        verify_bounds(tool, directory, &input, physical, &expected_winners)?;
    let empty = directory.join("empty.bin");
    pack(
        tool,
        &directory.join("empty-input.tsv"),
        &directory.join("empty-events.tsv"),
        HEADER_BYTES as u64,
        &empty,
    )?;
    if fs::metadata(&empty)?.len() != HEADER_BYTES as u64 {
        return Err(invalid("empty table has bytes beyond its header"));
    }
    read_trace(tool, &empty, &miss_trace())?;
    println!(
        "PASS events={} winners={} unpruned_bytes={} cold_traces={} bounded_rows={bounded_rows} bounded_bytes={bounded_bytes} table_corruptions=4 event_corruptions=4",
        expected_events.lines().count(),
        expected_winners.len(),
        bytes.len(),
        traces().len() + bounded_traces().len() + 1
    );
    Ok(())
}

fn main() -> Result<()> {
    let arguments: Vec<_> = std::env::args_os().skip(1).collect();
    match arguments.as_slice() {
        [mode, directory] if mode == "fixture" => emit_fixture(Path::new(directory)),
        [mode, directory, events, tool] if mode == "verify" => verify(
            Path::new(directory),
            Path::new(events),
            &PathBuf::from(tool),
        ),
        _ => Err(invalid(
            "usage: oracle fixture DIR | oracle verify DIR PHYSICAL_EVENTS TABLE_TOOL",
        )),
    }
}
