// Finite synthetic fixtures for AOT physical CUDA merge. No TRAIN inputs.
use std::collections::BTreeMap;
use std::env;
use std::fs::{self, File};
use std::io::{self, BufWriter, Write};
use std::path::Path;
use std::process::Command;

type Cells = BTreeMap<(Vec<u16>, u16), u64>;
const TIERS: [usize; 9] = [0, 1, 2, 4, 8, 16, 24, 32, 64];

fn cells_file(path: &str, cells: &Cells) -> io::Result<()> {
    let mut ordered: Vec<_> = cells.iter().collect();
    ordered.sort_by_key(|&((key, id), _)| (key.len(), key, id));
    let mut out = BufWriter::new(File::create(path)?);
    for ((key, id), count) in ordered {
        out.write_all(&[key.len() as u8])?;
        for token in key {
            out.write_all(&token.to_le_bytes())?;
        }
        out.write_all(&id.to_le_bytes())?;
        out.write_all(&count.to_le_bytes())?;
    }
    out.flush()
}

fn same(a: &str, b: &str) -> io::Result<()> {
    assert_eq!(fs::read(a)?, fs::read(b)?, "{a} differs from {b}");
    Ok(())
}

fn run(path: &str, args: &[&str]) -> io::Result<()> {
    let status = Command::new(path).args(args).status()?;
    assert!(status.success(), "{path} {args:?}");
    Ok(())
}

fn refuse(path: &str, list: &str, error: &str) -> io::Result<()> {
    let output = Command::new(path)
        .args(["1000", "refused.bin", list])
        .output()?;
    assert!(!output.status.success());
    assert!(!Path::new("refused.bin").exists());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains(error), "{stderr}");
    eprintln!("correctly refused {list}: {stderr}");
    Ok(())
}

fn main() -> io::Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    let [merge, oracle, replay] = args.as_slice() else {
        return Err(io::Error::other(
            "usage: finite /abs/merge /abs/exact-suffix-count /abs/replay",
        ));
    };
    // On each of two shards, the local 7- or 8-vote target beats target 400.
    // After summation, 400 has 12 votes and beats every other target.
    // The second suffix gives targets 255 and 256 one vote each.
    let mut rows = String::new();
    let mut events = String::new();
    let mut raw = Cells::new();
    let mut shards = vec![Cells::new(); 130];
    let mut line = 0;
    let mut vote = |history: &[u16], id: u16, shard: usize| {
        for (index, token) in history.iter().enumerate() {
            rows.push_str(&format!("{}\t{token}\t0\n", usize::from(index == 0)));
            line += 1;
        }
        rows.push_str(&format!("0\t{id}\t1\n"));
        for order in TIERS.into_iter().filter(|&order| order <= history.len()) {
            events.push_str(&format!("{line}\t{order}\t{id}\n"));
            let key = history[history.len() - order..].to_vec();
            *raw.entry((key.clone(), id)).or_default() += 1;
            *shards[shard].entry((key, id)).or_default() += 1;
        }
        line += 1;
    };
    let first = (300..364).collect::<Vec<u16>>();
    for (shard, rival) in [(0, 7), (129, 8)] {
        for _ in 0..6 {
            vote(&first, 400, shard);
        }
        for _ in 0..7 {
            vote(&first, rival, shard);
        }
    }
    vote(&[65000, 363, 400], 1, 129);
    vote(&[65000, 300], 255, 0);
    vote(&[65000, 300], 256, 129);
    fs::write("oracle.tsv", rows)?;
    fs::write("events.tsv", events)?;
    cells_file("expected.cells", &raw)?;
    let mut split_paths = String::new();
    for (i, shard) in shards.iter().enumerate() {
        let name = format!("shard-{i}.cells");
        cells_file(&name, shard)?;
        split_paths.push_str(&format!("{name}\n"));
    }
    fs::write("split.list", split_paths)?;
    fs::write("short.list", "shard-129.cells\nshard-0.cells\n")?;
    fs::write("joined.list", "expected.cells\n")?;
    for budget in ["90", "400", "2500", "65536"] {
        let expected = format!("expected-{budget}.bin");
        run(
            oracle,
            &["pack", "oracle.tsv", "events.tsv", budget, &expected],
        )?;
        for list in ["split", "short", "joined"] {
            let artifact = format!("{list}-{budget}.bin");
            let candidates = format!("{list}-{budget}.cells");
            run(
                merge,
                &[budget, &artifact, &format!("{list}.list"), &candidates],
            )?;
            same(&expected, &artifact)?;
            same("expected.cells", &candidates)?;
        }
    }

    let prompt = first
        .iter()
        .map(u16::to_string)
        .collect::<Vec<_>>()
        .join(",");
    let expected_trace = b"0\t64\t400\t12\n1\t2\t1\t1\nstop\teos\n";
    for tool in [oracle, replay] {
        let trace = Command::new(tool)
            .args(["read", "split-65536.bin", "3", "1", &prompt])
            .output()?;
        assert!(trace.status.success());
        assert_eq!(trace.stdout, expected_trace);
    }

    let mut boundary = Cells::new();
    boundary.insert((vec![], 1), 1);
    for id in 0..=u16::MAX {
        boundary.insert((vec![255], id), 1);
    }
    boundary.insert((vec![255], u16::MAX), 2);
    boundary.insert((vec![256], 1), 3);
    cells_file("boundary.cells", &boundary)?;
    fs::write("boundary.list", "boundary.cells\n")?;
    run(
        merge,
        &[
            "128",
            "boundary.bin",
            "boundary.list",
            "boundary-merged.cells",
        ],
    )?;
    same("boundary.cells", "boundary-merged.cells")?;
    let dump = Command::new(oracle)
        .args(["dump", "boundary.bin"])
        .output()?;
    assert!(dump.status.success());
    let dump = String::from_utf8_lossy(&dump.stdout);
    assert!(dump.contains("255\t65535\t2\n"), "{dump}");

    fs::write("missing.list", "absent.cells\n")?;
    refuse(merge, "missing.list", "missing or non-regular shard")?;
    fs::hard_link("expected.cells", "alias.cells")?;
    fs::write("duplicate.list", "expected.cells\nalias.cells\n")?;
    refuse(merge, "duplicate.list", "duplicate shard")?;
    fs::write("invalid.cells", [3])?;
    fs::write("invalid.list", "invalid.cells\n")?;
    refuse(merge, "invalid.list", "invalid order")?;
    fs::write("truncated.cells", [64, 0])?;
    fs::write("truncated.list", "truncated.cells\n")?;
    refuse(merge, "truncated.list", "truncated record")?;
    let mut duplicate = fs::read("expected.cells")?;
    duplicate.extend(fs::read("expected.cells")?);
    fs::write("unordered.cells", duplicate)?;
    fs::write("unordered.list", "unordered.cells\n")?;
    refuse(merge, "unordered.list", "non-increasing record")?;
    cells_file("overflow.cells", &Cells::from([((vec![], 1), u64::MAX)]))?;
    cells_file("increment.cells", &Cells::from([((vec![], 1), 1)]))?;
    fs::write("overflow.list", "overflow.cells\nincrement.cells\n")?;
    refuse(merge, "overflow.list", "global u64 count overflow")?;
    println!("PASS synthetic merge raw counts, 4379 budgets, full-u16 suffix, and refusals");
    Ok(())
}
