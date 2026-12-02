// Finite verifier for the physical native scope fitter and unchanged SM89 rank reader.
use std::{env, error::Error, fs, io, path::Path};

const FAMILIES: u32 = 8;
const HEADS: usize = 7;
const WORDS_PER_TRIAL: usize = 116;
const SOURCE: [[u32; 2]; 4] = [[10, 11], [20, 21], [30, 31], [40, 41]];
const TUPLES: [[u32; 3]; 4] = [[0, 1, 2], [0, 1, 3], [1, 0, 2], [1, 0, 3]];
const BASE: [i16; HEADS] = [-6, 6, 0, 0, 0, 0, 0];
const MOVED: [i16; HEADS] = [-6, 6, 8, 0, 0, 0, 0];

type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn require(value: bool, reason: &str) -> Result<()> {
    if value {
        Ok(())
    } else {
        Err(io::Error::other(reason).into())
    }
}

fn words(bytes: &mut Vec<u8>, values: &[u32]) {
    for value in values {
        bytes.extend(value.to_le_bytes());
    }
}

fn point(bytes: &mut Vec<u8>, initial: i16) {
    bytes.extend(initial.to_le_bytes());
    bytes.extend([0; 95 * 2]);
}

fn banks(values: [i16; HEADS]) -> Vec<u8> {
    let mut bytes = Vec::new();
    words(&mut bytes, &[1]);
    for family in 0..=FAMILIES {
        for (head, coordinate) in values.into_iter().enumerate() {
            words(&mut bytes, &[1, 10 * family + head as u32]);
            point(&mut bytes, coordinate);
        }
    }
    bytes
}

fn side(bytes: &mut Vec<u8>, roles_reversed: bool, reference: [i16; 2], duplicate: bool) {
    let role = if roles_reversed { [6, -6] } else { [-6, 6] };
    words(bytes, &[4]);
    for (address, coordinate) in
        SOURCE
            .into_iter()
            .zip([role[0], role[1], reference[0], reference[1]])
    {
        words(bytes, &address);
        point(bytes, coordinate);
    }
    words(bytes, &[4]);
    for (index, tuple) in TUPLES.into_iter().enumerate() {
        let row = if duplicate && index == 1 {
            TUPLES[0]
        } else {
            tuple
        };
        words(bytes, &row);
    }
}

fn fit_packet(duplicate: bool) -> Vec<u8> {
    let mut bytes = Vec::new();
    words(&mut bytes, &[2, 2 * FAMILIES]);
    for family in 0..FAMILIES {
        // The same-admission rival has the same first two addresses and a
        // different referenced address. In the alias case its point is equal.
        for reference in [[8, 0], [8, 8]] {
            words(&mut bytes, &[family]);
            side(&mut bytes, false, reference, duplicate);
            words(&mut bytes, &[0]);
            side(&mut bytes, true, reference, false);
            words(&mut bytes, &[2]);
        }
    }
    bytes
}

fn rank_packet() -> Vec<u8> {
    let mut bytes = Vec::new();
    words(&mut bytes, &[1, 5]);
    for (fold, reversed, reference) in [
        (0, false, [8, 0]),
        (1, true, [8, 0]),
        (8, false, [8, 8]),
        (8, true, [8, 8]),
        (8, false, [0, 8]),
    ] {
        words(&mut bytes, &[fold]);
        side(&mut bytes, reversed, reference, false);
        words(&mut bytes, &[0; 5]);
    }
    bytes
}

fn write_new(path: &Path, bytes: &[u8]) -> Result<()> {
    use std::io::Write;
    fs::File::create_new(path)?.write_all(bytes)?;
    Ok(())
}

fn create(root: &Path) -> Result<()> {
    fs::create_dir(root)?;
    write_new(&root.join("baseline.words"), &banks(BASE))?;
    write_new(&root.join("train.bin"), &fit_packet(false))?;
    write_new(&root.join("malformed.bin"), &fit_packet(true))?;
    write_new(&root.join("queries.bin"), &rank_packet())?;
    Ok(())
}

fn rank_words(path: &Path) -> Result<Vec<u32>> {
    let bytes = fs::read(path)?;
    require(
        bytes.len() == 5 * WORDS_PER_TRIAL * 4,
        "readback byte count changed",
    )?;
    Ok(bytes
        .chunks_exact(4)
        .map(|w| u32::from_le_bytes([w[0], w[1], w[2], w[3]]))
        .collect())
}

fn selected(a: usize, e: usize, r: usize) -> [u32; 9] {
    [
        1,
        0,
        8,
        SOURCE[a][0],
        SOURCE[a][1],
        SOURCE[e][0],
        SOURCE[e][1],
        SOURCE[r][0],
        SOURCE[r][1],
    ]
}

fn tied(distance: u32) -> [u32; 9] {
    [
        2,
        distance,
        distance,
        u32::MAX,
        u32::MAX,
        u32::MAX,
        u32::MAX,
        u32::MAX,
        u32::MAX,
    ]
}

fn check_scope(words: &[u32], expected: [[u32; 9]; 5]) -> Result<()> {
    for (row, expectation) in words.chunks_exact(WORDS_PER_TRIAL).zip(expected) {
        require(
            row[0..9] == expectation,
            "full physical scope changed unexpectedly",
        )?;
        require(
            row[29..38] == expectation,
            "physical isolated scope did not match address oracle",
        )?;
        require(
            row[38] == 0 && row[47] == 0,
            "scope-only action control changed",
        )?;
    }
    Ok(())
}

fn verify(root: &Path) -> Result<()> {
    require(
        fs::read(root.join("fit.words"))? == banks(MOVED),
        "unanticipated bank count, origin, action byte or learned coordinate",
    )?;
    require(
        fs::read(root.join("repeat.words"))? == banks(MOVED),
        "repeat finite fit did not reproduce byte-exact bank state",
    )?;
    require(
        !root.join("malformed.words").exists(),
        "a malformed packet produced fitted state",
    )?;
    check_scope(
        &rank_words(&root.join("baseline-rank.words"))?,
        [
            selected(0, 1, 3),
            selected(1, 0, 3),
            tied(8),
            tied(8),
            selected(0, 1, 2),
        ],
    )?;
    check_scope(
        &rank_words(&root.join("fit-rank.words"))?,
        [
            selected(0, 1, 2),
            selected(1, 0, 2),
            tied(0),
            tied(0),
            selected(0, 1, 3),
        ],
    )?;
    println!("finite scope control passed for distinct-address separation, same-feature alias ties and reversed reference");
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args_os().collect();
    let [_, mode, path] = args.as_slice() else {
        return Err("usage: scope-margin-fixture create|verify DIRECTORY".into());
    };
    match mode.to_str() {
        Some("create") => create(Path::new(path)),
        Some("verify") => verify(Path::new(path)),
        _ => Err("usage: scope-margin-fixture create|verify DIRECTORY".into()),
    }
}
