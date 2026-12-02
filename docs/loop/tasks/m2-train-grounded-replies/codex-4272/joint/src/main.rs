//! Exact readback against the existing served Rust operators.
mod audit;

use serde::Deserialize;
use std::{
    collections::BTreeSet,
    fs::{self, File, OpenOptions},
    io::{self, BufWriter, Read, Write},
    path::Path,
};
use uor_r4_integer::role_action::{
    instruction::{ending_locator::Locator, Bank, Feature},
    window_pair::{self, Mode},
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const MISSING: u32 = u32::MAX;
const FAMILIES: usize = 8;
const HEADS: usize = 4;
const TARGETS: [[u32; 2]; HEADS] = [[0, 1], [0, 2], [0, 1], [2, 3]];

struct Row {
    family: usize,
    labels: [u32; 3],
    witnessed: bool,
    first: Vec<Feature>,
    third: Vec<Feature>,
}
#[derive(Deserialize)]
struct Entry {
    admission: window_pair::Bank,
    role: window_pair::Bank,
}
#[derive(Deserialize)]
struct Ending {
    fold: usize,
    banks: [Bank; 2],
    fit_witnesses: [[usize; 2]; 4],
}
struct Fold {
    entry: Entry,
    ending: Ending,
}
struct Contrast {
    head: usize,
    ordinals: [usize; 2],
    available: [bool; 2],
}

impl Row {
    fn available(&self, head: usize) -> bool {
        if head < 2 {
            window_pair::candidates(&self.first).next().is_some()
        } else {
            self.witnessed && !self.third.is_empty()
        }
    }
}

fn word(r: &mut &[u8]) -> Result<u32> {
    let mut word = [0; 4];
    r.read_exact(&mut word)?;
    Ok(u32::from_le_bytes(word))
}

fn features(r: &mut &[u8], limit: usize, bound: u16) -> Result<Vec<Feature>> {
    let count = word(r)? as usize;
    if count > limit {
        return Err("projection exceeds served bound".into());
    }
    let mut points = vec![[0; 32]; count];
    for point in &mut points {
        for x in point {
            let mut bytes = [0; 2];
            r.read_exact(&mut bytes)?;
            *x = i16::from_le_bytes(bytes);
            if x.unsigned_abs() > bound {
                return Err("out-of-range projected coordinate".into());
            }
        }
    }
    Ok(points)
}

fn rows(entry: &[u8], ending: &[u8]) -> Result<Vec<Row>> {
    let mut entry = entry;
    let mut ending = ending;
    let n = word(&mut entry)?;
    if !(1..=8192).contains(&n) || word(&mut ending)? != n {
        return Err("projection row counts differ".into());
    }
    let mut output = Vec::new();
    for _ in 0..n {
        let family = word(&mut entry)? as usize;
        let admission = word(&mut entry)?;
        let role = word(&mut entry)?;
        let first = features(&mut entry, 128, 2)?;
        if word(&mut ending)? as usize != family || family >= FAMILIES {
            return Err("projection family differs".into());
        }
        let route = word(&mut ending)?;
        let witness = word(&mut ending)?;
        let third = features(&mut ending, 126, 6)?;
        if witness > 1 {
            return Err("invalid release witness".into());
        }
        output.push(Row {
            family,
            labels: [admission, role, route],
            witnessed: witness == 1,
            first,
            third,
        });
    }
    if !entry.is_empty() || !ending.is_empty() {
        return Err("trailing projection bytes".into());
    }
    Ok(output)
}

fn fields<const N: usize>(line: &str) -> Result<[u32; N]> {
    let mut words = [0; N];
    let mut fields = line.split('\t');
    for w in &mut words {
        *w = fields.next().ok_or("missing TSV word")?.parse()?;
    }
    if fields.next().is_some() {
        return Err("unexpected trailing TSV word".into());
    }
    Ok(words)
}

fn contrasts(data: &str, rows: &[Row]) -> Result<Vec<Contrast>> {
    let mut seen = BTreeSet::new();
    let mut contrasts = Vec::new();
    for line in data.lines() {
        let [h, a, b] = fields::<3>(line)?.map(|x| x as usize);
        let targets = TARGETS.get(h).ok_or("invalid contrast head")?;
        let first = rows.get(a).ok_or("invalid class 0 ordinal")?;
        let second = rows.get(b).ok_or("invalid class 1 ordinal")?;
        if first.family != second.family
            || !seen.insert((h, a))
            || !seen.insert((h, b))
            || first.labels[h.min(2)] != targets[0]
            || second.labels[h.min(2)] != targets[1]
            || (h > 0 && (first.labels[0] != 1 || second.labels[0] != 1))
        {
            return Err("invalid paired labels, family or repeated ordinals".into());
        }
        contrasts.push(Contrast {
            head: h,
            ordinals: [a, b],
            available: [first.available(h), second.available(h)],
        });
    }
    Ok(contrasts)
}

fn load_folds(path: &Path, rows: &[Row], contrasts: &[Contrast]) -> Result<Vec<Fold>> {
    let endings: Vec<Ending> = serde_json::from_slice(&fs::read(path.join("ending.json"))?)?;
    if endings.len() != FAMILIES + 1 {
        return Err("missing excluded family or full ending bank".into());
    }
    let raw = fs::read(path.join("ending.json.words"))?;
    let mut words = raw.as_slice();
    if word(&mut words)? as usize != endings.len() {
        return Err("ending words and JSON fold census differ".into());
    }
    let mut origins = [[[None; 2]; HEADS]; FAMILIES + 1];
    for line in fs::read_to_string(path.join("origins.tsv"))?.lines() {
        let [fold, head, class, row, offset] = fields::<5>(line)?.map(|x| x as usize);
        if fold > FAMILIES
            || head >= HEADS
            || class >= 2
            || origins[fold][head][class].replace([row, offset]).is_some()
        {
            return Err("invalid or duplicate prototype origin".into());
        }
    }
    let mut result = Vec::new();
    for (fold, ending) in endings.into_iter().enumerate() {
        if fold != ending.fold {
            return Err("ending bank order differs".into());
        }
        let entry_file = if fold == FAMILIES {
            "banks.json".into()
        } else {
            format!("fold-{fold}-banks.json")
        };
        let entry: Entry = serde_json::from_slice(&fs::read(path.join(entry_file))?)?;
        for (head, targets) in TARGETS.iter().enumerate() {
            let support: Vec<_> = contrasts
                .iter()
                .filter(|p| {
                    p.head == head && p.available == [true; 2] && rows[p.ordinals[0]].family != fold
                })
                .collect();
            for (class, &target) in targets.iter().enumerate() {
                let [row, slot] = origins[fold][head][class].ok_or("missing fit origin")?;
                if !support.iter().any(|p| p.ordinals[class] == row) {
                    return Err(format!(
                        "fold {fold} head {head} origin outside its eligible class"
                    )
                    .into());
                }
                let data = &rows[row];
                if head < 2 {
                    let bank = if head == 0 {
                        &entry.admission
                    } else {
                        &entry.role
                    };
                    let p = &bank.points[class];
                    let witness = window_pair::candidates(&data.first).find(|(s, _)| *s == slot);
                    if !bank.validate(*targets)
                        || p.votes as usize != support.len()
                        || witness.is_none_or(|(_, exact)| p.pair != exact)
                    {
                        return Err(
                            format!("fold {fold} head {head} entry provenance differs").into()
                        );
                    }
                } else {
                    let bank = &ending.banks[head - 2];
                    if bank.width != 3 || bank.prototypes.len() != 2 {
                        return Err("invalid release bank shape".into());
                    }
                    let p = &bank.prototypes[class];
                    let index = (head - 2) * 2 + class;
                    if p.target != target
                        || p.votes as usize != support.len()
                        || data.third.get(slot) != Some(&p.feature)
                        || ending.fit_witnesses[index] != [row, slot]
                    {
                        return Err(
                            format!("fold {fold} head {head} release provenance differs").into(),
                        );
                    }
                    for &coord in &p.feature {
                        let mut bytes = [0; 2];
                        words.read_exact(&mut bytes)?;
                        if i16::from_le_bytes(bytes) != coord {
                            return Err("ending binary coordinate differs".into());
                        }
                    }
                    if [word(&mut words)?, word(&mut words)?, word(&mut words)?]
                        != [p.votes, row as u32, slot as u32]
                    {
                        return Err("ending binary provenance differs".into());
                    }
                }
            }
        }
        result.push(Fold { entry, ending });
    }
    if !words.is_empty() {
        return Err("trailing ending fit words".into());
    }
    Ok(result)
}

fn served(fold: &Fold, row: &Row, head: usize) -> [u32; 5] {
    if head < 2 {
        let bank = if head == 0 {
            &fold.entry.admission
        } else {
            &fold.entry.role
        };
        let s = bank.score(&row.first, Mode::Ordered);
        return [
            s.selected.map_or(MISSING, |m| m.target),
            s.distances[0],
            s.slots[0],
            s.distances[1],
            s.slots[1],
        ];
    }
    let bank = &fold.ending.banks[head - 2];
    let locate = Locator::Unrestricted;
    let [a, b] = TARGETS[head].map(|target| {
        locate
            .nearest_windows(bank, &row.third, target)
            .map_or([MISSING; 2], |w| [w.distance, w.offset])
    });
    [
        locate
            .select_windows(bank, &row.third)
            .map_or(MISSING, |m| m.target),
        a[0],
        a[1],
        b[0],
        b[1],
    ]
}

type Scores = Vec<[[u32; 5]; HEADS]>;
fn verify_scores(folds: &[Fold], rows: &[Row], data: &str, full: bool) -> Result<Scores> {
    let mut scores = vec![[[MISSING; 5]; HEADS]; rows.len()];
    let mut lines = data.lines();
    for (i, row) in rows.iter().enumerate() {
        let fold = if full { FAMILIES } else { row.family };
        for head in 0..HEADS {
            let [r, f, h, target, da, sa, db, sb] =
                fields::<8>(lines.next().ok_or("missing CUDA row score")?)?;
            let exact = [target, da, sa, db, sb];
            if [r, f, h] != [i as u32, fold as u32, head as u32]
                || served(&folds[fold], row, head) != exact
            {
                return Err(format!(
                    "exact served score differs at row {i} fold {fold} head {head}"
                )
                .into());
            }
            scores[i][head] = exact;
        }
    }
    if lines.next().is_some() {
        return Err("trailing score rows".into());
    }
    Ok(scores)
}

fn create(path: &Path) -> Result<BufWriter<File>> {
    Ok(BufWriter::new(
        OpenOptions::new().write(true).create_new(true).open(path)?,
    ))
}

fn verify_pairs(
    out: &Path,
    rows: &[Row],
    pairs: &[Contrast],
    scores: &Scores,
    full: bool,
) -> Result<()> {
    let mut output = create(out)?;
    writeln!(output, "pair\thead\tfamily\tfold\trow0\trow1\twitness0\twitness1\tavailable0\tavailable1\ttarget0\ttarget1\tmargin0\tmargin1\tstatus\trow0_class0_distance\trow0_class0_slot\trow0_class1_distance\trow0_class1_slot\trow1_class0_distance\trow1_class0_slot\trow1_class1_distance\trow1_class1_slot")?;
    for (i, p) in pairs.iter().enumerate() {
        let [a, b] = p.ordinals;
        let family = rows[a].family;
        let fold = if full { FAMILIES } else { family };
        let [s0, s1] = [scores[a][p.head], scores[b][p.head]];
        let [x, y] = TARGETS[p.head];
        let margin = |score: [u32; 5], side: usize| -> String {
            let [d0, d1] = [score[1], score[3]];
            if d0 == MISSING || d1 == MISSING {
                return "NA".into();
            }
            let delta = i64::from(d1) - i64::from(d0);
            (if side == 0 { delta } else { -delta }).to_string()
        };
        let status = if p.available != [true; 2] {
            "unobserved"
        } else if s0[0] == x && s1[0] == y {
            "double_win"
        } else if s0[0] == MISSING || s1[0] == MISSING {
            "abstains"
        } else if s0[0] == x || s1[0] == y {
            "one_win"
        } else {
            "both_wrong"
        };
        let head = p.head;
        let w0 = u8::from(rows[a].witnessed);
        let w1 = u8::from(rows[b].witnessed);
        let u0 = u8::from(p.available[0]);
        let u1 = u8::from(p.available[1]);
        writeln!(
            output,
            "{i}\t{head}\t{family}\t{fold}\t{a}\t{b}\t{w0}\t{w1}\t{u0}\t{u1}\t{}\t{}\t{}\t{}\t{status}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
            s0[0], s1[0], margin(s0, 0), margin(s1, 1),
            s0[1], s0[2], s0[3], s0[4], s1[1], s1[2], s1[3], s1[4],
        )?;
    }
    output.flush()?;
    Ok(())
}

fn verify_objectives(out: &Path, rows: &[Row], pairs: &[Contrast]) -> Result<()> {
    let raw = fs::read_to_string(out.join("objectives.tsv"))?;
    let mut lines = raw.lines();
    for fold in 0..=FAMILIES {
        for head in 0..HEADS {
            let line = lines.next().ok_or("missing objective")?;
            let words: Vec<i64> = line
                .split('\t')
                .map(str::parse)
                .collect::<std::result::Result<_, _>>()?;
            let mut available = [0; FAMILIES];
            let mut total = [0; FAMILIES];
            for p in pairs.iter().filter(|p| p.head == head) {
                let family = rows[p.ordinals[0]].family;
                if family != fold {
                    total[family] += 1;
                    available[family] += i64::from(p.available == [true; 2]);
                }
            }
            let n = available.iter().sum::<i64>();
            if words.len() != 32
                || words[..4] != [fold as i64, head as i64, n, total.iter().sum::<i64>() - n]
                || words[16..24] != available
                || words[24..32] != total
                || words[4..6].iter().any(|&count| !(1..=128).contains(&count))
                || words[6] < 0
                || words[6] >= words[4]
                || words[7] < 0
                || words[7] >= words[5]
                || words[10] < 0
                || words[10] >= words[4]
                || words[11] < 0
                || words[11] >= words[5]
                || !(0..=n).contains(&words[8])
                || !(0..=n).contains(&words[12])
                || words[9].abs() > 64 * n
                || words[13].abs() > 64 * n
                || (words[8], words[9]) < (words[12], words[13])
            {
                return Err(format!("objective receipt differs at fold {fold} head {head}").into());
            }
        }
    }
    if lines.next().is_some() {
        return Err("trailing objective rows".into());
    }
    Ok(())
}

fn verify(entry: &Path, ending: &Path, pairs: &Path, output: &Path) -> Result<()> {
    let rows = rows(&fs::read(entry)?, &fs::read(ending)?)?;
    let pairs = contrasts(&fs::read_to_string(pairs)?, &rows)?;
    verify_objectives(output, &rows, &pairs)?;
    for arm in ["joint", "independent"] {
        let path = output.join(arm);
        let folds = load_folds(&path, &rows, &pairs)?;
        for (full, raw, summary) in [
            (false, "scores.tsv", "pairs-oof.tsv"),
            (true, "train-full-scores.tsv", "pairs-train-full.tsv"),
        ] {
            let scores = verify_scores(&folds, &rows, &fs::read_to_string(path.join(raw))?, full)?;
            verify_pairs(&path.join(summary), &rows, &pairs, &scores, full)?;
        }
    }
    println!(
        "Verified all banks, objective census, and {} OOF and full scores per arm",
        rows.len() * HEADS
    );
    Ok(())
}

fn put(out: &mut impl Write, words: &[u32]) -> io::Result<()> {
    for x in words {
        out.write_all(&x.to_le_bytes())?;
    }
    Ok(())
}

fn fixture(path: &Path) -> Result<()> {
    fs::create_dir(path)?;
    let mut first = create(&path.join("pair.bin"))?;
    let mut third = create(&path.join("ending.bin"))?;
    let mut pairs = create(&path.join("pairs.tsv"))?;
    let n = (FAMILIES * 8) as u32;
    put(&mut first, &[n])?;
    put(&mut third, &[n])?;
    for family in 0..FAMILIES as u32 {
        for i in 0..8 {
            let take = i < 4;
            let role = if take { i & !1 } else { MISSING };
            let route = if take { i } else { MISSING };
            put(&mut first, &[family, u32::from(take), role, 5])?;
            put(&mut third, &[family, route, u32::from(take), 1])?;
            for slot in 0..5 {
                let mut point = [0i16; 32];
                if slot == 0 {
                    point[0] = if take { 2 } else { -2 };
                    if take && i >= 2 {
                        point[1] = 2;
                    }
                }
                for value in point {
                    first.write_all(&value.to_le_bytes())?;
                }
            }
            let mut point = [0i16; 32];
            point[0] = if i & 1 == 0 { -6 } else { 6 };
            for value in point {
                third.write_all(&value.to_le_bytes())?;
            }
        }
        let base = 8 * family;
        for (head, a, b) in [
            (0, 4, 0),
            (0, 5, 1),
            (0, 6, 2),
            (0, 7, 3),
            (1, 0, 2),
            (1, 1, 3),
            (2, 0, 1),
            (3, 2, 3),
        ] {
            writeln!(pairs, "{head}\t{}\t{}", base + a, base + b)?;
        }
    }
    first.flush()?;
    third.flush()?;
    pairs.flush()?;
    Ok(())
}

fn check_fixture(path: &Path) -> Result<()> {
    // The joint head 0 can fit at least half the contrasts, and the other
    // heads have exact separating pairs. Independent must also fit those heads.
    let raw = fs::read_to_string(path.join("objectives.tsv"))?;
    for (i, line) in raw.lines().enumerate() {
        let fields: Vec<i64> = line
            .split('\t')
            .map(str::parse)
            .collect::<std::result::Result<_, _>>()?;
        let support = fields[2];
        if fields[8] * 2 < support
            || (i % HEADS != 0 && (fields[8] != support || fields[12] != support))
        {
            return Err(
                format!("finite fixture missed expected exact contrast objective on {i}").into(),
            );
        }
    }
    println!("finite separated all first-role and release contrasts");
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [mode, a, b, contrasts, out] if mode == "verify" => verify(
            Path::new(a),
            Path::new(b),
            Path::new(contrasts),
            Path::new(out),
        ),
        [mode, out] if mode == "fixture" => fixture(Path::new(out)),
        [mode, out] if mode == "check-fixture" => check_fixture(Path::new(out)),
        [mode, entry, ending, pairs, fit, out] if mode == "audit-selected" => audit::run(
            Path::new(entry),
            Path::new(ending),
            Path::new(pairs),
            Path::new(fit),
            Path::new(out),
        ),
        _ => Err(
            "use verify PAIR.bin ENDING.bin PAIRS.tsv OUT, fixture OUT, check-fixture OUT, or audit-selected PAIR.bin ENDING.bin PAIRS.tsv FIT OUT"
                .into(),
        ),
    }
}
