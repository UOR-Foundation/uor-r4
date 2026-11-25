use std::{
    error::Error,
    fs::{self, OpenOptions},
    io::{Cursor, Read, Write},
    path::Path,
    process::{Command, ExitCode},
};

use serde::{Deserialize, Serialize};
use uor_r4_integer::role_action::{
    instruction::Feature,
    window_pair::{self, Bank, Mode, Pair, Prototype, Score},
    ABSENT,
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const TARGETS: [[u32; 2]; 2] = [[0, 1], [0, 2]];
const MODES: [Mode; 3] = [Mode::Ordered, Mode::Permuted, Mode::Swapped];
const LIMIT: usize = 128;
const MAX_ROWS: usize = 4096;
const MAX_FAMILIES: u32 = 32;

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Banks {
    admission: Bank,
    role: Bank,
}

impl Banks {
    fn for_score(&self) -> [&Bank; 2] {
        [&self.admission, &self.role]
    }

    fn validate(&self) -> Result<()> {
        if !self
            .for_score()
            .into_iter()
            .zip(TARGETS)
            .all(|(b, t)| b.validate(t))
        {
            return Err("invalid frozen pair banks".into());
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Serialize)]
struct Origin {
    point: Prototype,
    row: u32,
    slot: u32,
}

struct Row {
    family: u32,
    labels: [u32; 2],
    windows: Vec<Feature>,
}

fn word(reader: &mut impl Read) -> Result<u32> {
    let mut bytes = [0; 4];
    reader.read_exact(&mut bytes)?;
    Ok(u32::from_le_bytes(bytes))
}

fn feature(reader: &mut impl Read) -> Result<Feature> {
    let mut feature = [0; 32];
    for value in &mut feature {
        let mut bytes = [0; 2];
        reader.read_exact(&mut bytes)?;
        *value = i16::from_le_bytes(bytes);
    }
    Ok(feature)
}

fn ensure_finished(reader: &mut impl Read) -> Result<()> {
    let mut extra = [0];
    if reader.read(&mut extra)? != 0 {
        return Err("trailing pair packet words".into());
    }
    Ok(())
}

fn read_rows(packet: &[u8], fit: bool) -> Result<(Vec<Row>, usize)> {
    let mut input = Cursor::new(packet);
    let count = word(&mut input)? as usize;
    if count == 0 || count > MAX_ROWS {
        return Err("invalid pair row count".into());
    }
    let mut rows = Vec::with_capacity(count);
    let mut families = [false; MAX_FAMILIES as usize];
    for _ in 0..count {
        let family = word(&mut input)?;
        let labels = [word(&mut input)?, word(&mut input)?];
        let length = word(&mut input)? as usize;
        if length > LIMIT {
            return Err("pair instruction exceeds window limit".into());
        }
        if fit {
            if family >= MAX_FAMILIES
                || labels[0] > 1
                || (labels[1] != ABSENT && (labels[0] != 1 || !TARGETS[1].contains(&labels[1])))
            {
                return Err("invalid pair training label or family".into());
            }
            families[family as usize] = true;
        } else if family != ABSENT || labels != [ABSENT; 2] {
            return Err("ordinary pair packet requires unlabelled rows".into());
        }
        let windows = (0..length)
            .map(|_| feature(&mut input))
            .collect::<Result<Vec<_>>>()?;
        if windows
            .iter()
            .flatten()
            .any(|coord| coord.unsigned_abs() > 2)
        {
            return Err("invalid width-one projection coordinate".into());
        }
        rows.push(Row {
            family,
            labels,
            windows,
        });
    }
    ensure_finished(&mut input)?;
    let present = families.into_iter().take_while(|&present| present).count();
    if fit && (present < 2 || families[present..].iter().any(|&family| family)) {
        return Err("pair training requires two or more contiguous wording families".into());
    }
    Ok((rows, if fit { 1 + present } else { 1 }))
}

fn point(reader: &mut impl Read) -> Result<Origin> {
    let pair = Pair {
        first: feature(reader)?,
        second: feature(reader)?,
    };
    let target = word(reader)?;
    let votes = word(reader)?;
    Ok(Origin {
        point: Prototype {
            pair,
            target,
            votes,
        },
        row: word(reader)?,
        slot: word(reader)?,
    })
}

fn read_fitted(
    fitted: &[u8],
    rows: &[Row],
    folds: usize,
) -> Result<(Vec<Banks>, Vec<[Origin; 4]>)> {
    let mut input = Cursor::new(fitted);
    let mut banks = Vec::with_capacity(folds);
    let mut origins = Vec::with_capacity(folds);
    for fold in 0..folds {
        let excluded = fold.checked_sub(1).map_or(ABSENT, |family| family as u32);
        let points = [
            point(&mut input)?,
            point(&mut input)?,
            point(&mut input)?,
            point(&mut input)?,
        ];
        for (i, origin) in points.iter().enumerate() {
            let source = rows
                .get(origin.row as usize)
                .ok_or("invalid pair origin row")?;
            let support = rows
                .iter()
                .filter(|row| {
                    row.family != excluded
                        && row.labels[i / 2] == TARGETS[i / 2][i % 2]
                        && window_pair::candidates(&row.windows).next().is_some()
                })
                .count();
            if source.family == excluded
                || source.labels[i / 2] != TARGETS[i / 2][i % 2]
                || origin.point.votes as usize != support
                || !window_pair::candidates(&source.windows)
                    .any(|(slot, pair)| slot == origin.slot as usize && pair == origin.point.pair)
            {
                return Err(
                    format!("invalid pair prototype origin in fold {fold}, point {i}").into(),
                );
            }
        }
        let bank = Banks {
            admission: Bank {
                points: [points[0].point, points[1].point],
            },
            role: Bank {
                points: [points[2].point, points[3].point],
            },
        };
        bank.validate()?;
        banks.push(bank);
        origins.push(points);
    }
    ensure_finished(&mut input)?;
    Ok((banks, origins))
}

fn write_frozen_words(path: &Path, banks: &Banks) -> Result<()> {
    let mut bytes = Vec::new();
    for bank in banks.for_score() {
        for point in &bank.points {
            for coordinate in point.pair.first.into_iter().chain(point.pair.second) {
                bytes.extend(coordinate.to_le_bytes());
            }
            for value in [point.target, point.votes, ABSENT, ABSENT] {
                bytes.extend(value.to_le_bytes());
            }
        }
    }
    write_new(path, &bytes)
}

fn write_new(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut output = OpenOptions::new().write(true).create_new(true).open(path)?;
    output.write_all(bytes)?;
    output.sync_all()?;
    Ok(())
}

fn matched_words(score: Score) -> [u32; 8] {
    let m = score.selected;
    [
        m.map_or(ABSENT, |m| m.target),
        m.map_or(ABSENT, |m| m.distance),
        m.map_or(ABSENT, |m| m.slot),
        m.map_or(0, |m| m.votes),
        score.distances[0],
        score.distances[1],
        score.slots[0],
        score.slots[1],
    ]
}

fn verify_scores(
    device: &[u8],
    rows: &[Row],
    banks: &[Banks],
    excluded: bool,
) -> Result<Vec<[[Score; 3]; 2]>> {
    let mut input = Cursor::new(device);
    let mut result = Vec::with_capacity(rows.len());
    for (index, row) in rows.iter().enumerate() {
        let fold = if excluded { 1 + row.family as usize } else { 0 };
        let scores = banks[fold]
            .for_score()
            .map(|bank| MODES.map(|mode| bank.score(&row.windows, mode)));
        for (bank, scores) in scores.iter().enumerate() {
            for (mode, &score) in scores.iter().enumerate() {
                for (offset, expected) in matched_words(score).into_iter().enumerate() {
                    let observed = word(&mut input)?;
                    if observed != expected {
                        return Err(format!(
                            "pair replay row {index} bank {bank} mode {mode} word {offset}: device {observed}, Rust {expected}",
                        ).into());
                    }
                }
            }
        }
        result.push(scores);
    }
    ensure_finished(&mut input)?;
    Ok(result)
}

fn finite(device: &Path, output: &Path) -> Result<()> {
    fs::create_dir(output)?;
    let make = |targets: [u32; 2]| Bank {
        points: [
            Prototype {
                pair: Pair {
                    first: [-1; 32],
                    second: [1; 32],
                },
                target: targets[0],
                votes: 1,
            },
            Prototype {
                pair: Pair {
                    first: [1; 32],
                    second: [-1; 32],
                },
                target: targets[1],
                votes: 1,
            },
        ],
    };
    let banks = Banks {
        admission: make(TARGETS[0]),
        role: make(TARGETS[1]),
    };
    let mut forward = vec![[0i16; 32]; window_pair::GAP + 1];
    forward[0] = [-1; 32];
    forward[window_pair::GAP] = [1; 32];
    let reverse = forward.iter().rev().copied().collect::<Vec<_>>();
    let mut packet = Vec::from(3u32.to_le_bytes());
    for windows in [&forward[..], &reverse[..], &forward[..window_pair::GAP]] {
        for word in [ABSENT, ABSENT, ABSENT, windows.len() as u32] {
            packet.extend(word.to_le_bytes());
        }
        for coordinate in windows.iter().flatten() {
            packet.extend(coordinate.to_le_bytes());
        }
    }
    let input = output.join("finite.words");
    let model = output.join("model.words");
    let scores = output.join("scores.words");
    write_new(&input, &packet)?;
    write_frozen_words(&model, &banks)?;
    execute_device(device, false, &input, &model, &scores)?;
    let (rows, _) = read_rows(&packet, false)?;
    let verified = verify_scores(&fs::read(&scores)?, &rows, &[banks], false)?;
    for (bank, targets) in TARGETS.into_iter().enumerate() {
        for row in 0..2 {
            let scores = verified[row][bank];
            if scores[0].selected.map(|score| score.target) != Some(targets[row])
                || scores[1].selected.is_some()
                || scores[1].distances != [0, 0]
                || scores[2].selected.map(|score| score.target) != Some(targets[1 - row])
            {
                return Err("pair orientation witness failed".into());
            }
        }
        if verified[2][bank]
            .iter()
            .any(|score| score.selected.is_some() || score.distances != [ABSENT; 2])
        {
            return Err("missing-pair witness failed".into());
        }
    }
    write_new(&output.join("scores.json"), &serde_json::to_vec(&verified)?)?;
    Ok(())
}

fn execute_device(
    device: &Path,
    fit: bool,
    packet: &Path,
    model: &Path,
    scores: &Path,
) -> Result<()> {
    let status = Command::new(device)
        .arg(if fit { "fit" } else { "score" })
        .arg(packet)
        .arg(model)
        .arg(scores)
        .status()?;
    if !status.success() {
        return Err(format!("CUDA window-pair operation failed with {status}").into());
    }
    Ok(())
}

fn run() -> Result<()> {
    let args = std::env::args_os().skip(1).collect::<Vec<_>>();
    if let [cmd, device, output] = args.as_slice() {
        if cmd == "finite" {
            return finite(Path::new(device), Path::new(output));
        }
    }
    let (fit, device, packet, weights, output) = match args.as_slice() {
        [cmd, device, packet, output] if cmd == "fit" =>
            (true, device, packet, None, output),
        [cmd, device, packet, weights, output] if cmd == "score" =>
            (false, device, packet, Some(weights), output),
        _ => return Err("usage: window-pair finite DEVICE OUTPUT_DIR | fit DEVICE INPUT OUTPUT_DIR | score DEVICE INPUT BANKS_JSON OUTPUT_DIR".into()),
    };
    let (rows, folds) = read_rows(&fs::read(packet)?, fit)?;
    let frozen: Option<Banks> = weights
        .map(|weights| {
            let banks: Banks = serde_json::from_slice(&fs::read(weights)?)?;
            banks.validate()?;
            Ok::<_, Box<dyn Error>>(banks)
        })
        .transpose()?;
    let output = Path::new(output);
    fs::create_dir(output)?;
    let model = output.join("model.words");
    let scores = output.join("scores.words");
    if let Some(banks) = &frozen {
        write_frozen_words(&model, banks)?;
    }
    execute_device(Path::new(device), fit, Path::new(packet), &model, &scores)?;
    let (banks, origins) = if let Some(banks) = frozen {
        (vec![banks], None)
    } else {
        let (banks, origins) = read_fitted(&fs::read(&model)?, &rows, folds)?;
        (banks, Some(origins))
    };
    let verified = verify_scores(&fs::read(&scores)?, &rows, &banks, fit)?;
    if let Some(origins) = origins {
        write_new(
            &output.join("origins.json"),
            &serde_json::to_vec_pretty(&origins)?,
        )?;
        write_new(
            &output.join("banks.json"),
            &serde_json::to_vec_pretty(&banks[0])?,
        )?;
    }
    write_new(&output.join("scores.json"), &serde_json::to_vec(&verified)?)?;
    println!(
        "Matched all {} CUDA/Rust pair scoring words across {} rows",
        rows.len() * 48,
        rows.len()
    );
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
