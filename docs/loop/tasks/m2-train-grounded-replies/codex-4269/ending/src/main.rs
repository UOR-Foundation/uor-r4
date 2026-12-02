//! Verify GPU scores with the same release reader used by D11.
use std::{
    env, fs,
    io::{self, Read},
};

use serde::Deserialize;
use uor_r4_integer::role_action::instruction::{
    ending_locator::{Locator, WIDTH},
    Bank, Feature,
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const ABSENT: u32 = u32::MAX;

struct Row {
    family: u32,
    route: u32,
    witness: u32,
    windows: Vec<Feature>,
}

#[derive(Deserialize)]
struct Fit {
    fold: u32,
    banks: [Bank; 2],
    fit_witnesses: [[usize; 2]; 4],
}

#[derive(Deserialize)]
struct Score {
    row: usize,
    fold: u32,
    unrestricted: Arm,
    start: Arm,
    end: Arm,
}

#[derive(Deserialize, Eq, PartialEq)]
struct Arm {
    range: [u32; 2],
    distance: [u32; 4],
    offset: [u32; 4],
    target: [u32; 2],
}

fn word(input: &mut impl Read) -> io::Result<u32> {
    let mut bytes = [0; 4];
    input.read_exact(&mut bytes)?;
    Ok(u32::from_le_bytes(bytes))
}

fn packet(mut input: &[u8]) -> Result<Vec<Row>> {
    let count = word(&mut input)?;
    if count == 0 || count > 4096 {
        return Err("invalid score row count".into());
    }
    let mut rows = Vec::new();
    for _ in 0..count {
        let family = word(&mut input)?;
        let route = word(&mut input)?;
        let witness = word(&mut input)?;
        let count = word(&mut input)?;
        if count > 126 {
            return Err("invalid width-three window count".into());
        }
        let mut windows = vec![[0; 32]; count as usize];
        for window in &mut windows {
            for coordinate in window {
                let mut bytes = [0; 2];
                input.read_exact(&mut bytes)?;
                *coordinate = i16::from_le_bytes(bytes);
            }
        }
        rows.push(Row {
            family,
            route,
            witness,
            windows,
        });
    }
    if !input.is_empty() {
        return Err("trailing score packet bytes".into());
    }
    Ok(rows)
}

fn verify_fit(fits: &[Fit], rows: &[Row], training: bool) -> Result<()> {
    let full = fits.len().checked_sub(1).ok_or("empty ending fit")? as u32;
    for (i, fit) in fits.iter().enumerate() {
        if fit.fold != i as u32 {
            return Err("ending fold order differs".into());
        }
        for (role, bank) in fit.banks.iter().enumerate() {
            if bank.width != WIDTH || bank.prototypes.len() != 2 {
                return Err("ending bank shape differs".into());
            }
            for (within, point) in bank.prototypes.iter().enumerate() {
                let route = role * 2 + within;
                if point.target != route as u32 || point.votes == 0 {
                    return Err("ending point lacks positive in-fold support".into());
                }
                if !training {
                    continue;
                }
                let [row_index, offset] = fit.fit_witnesses[route];
                let source = rows
                    .get(row_index)
                    .ok_or("ending witness row is out of bounds")?;
                let eligible = |row: &Row| {
                    row.route == route as u32
                        && row.witness == 1
                        && (fit.fold == full || fit.fold != row.family)
                        && row.windows.len() >= 2
                };
                if !eligible(source)
                    || !Locator::End.range(source.windows.len()).contains(&offset)
                    || source.windows.get(offset) != Some(&point.feature)
                    || rows.iter().filter(|row| eligible(row)).count() as u32 != point.votes
                {
                    return Err(format!(
                        "ending fit witness differs in fold {} route {}",
                        fit.fold, route
                    )
                    .into());
                }
            }
        }
    }
    Ok(())
}

fn select(locator: Locator, fit: &Fit, row: &Row) -> Arm {
    let range = locator.range(row.windows.len());
    let mut arm = Arm {
        range: [range.start as u32, range.end as u32],
        distance: [ABSENT; 4],
        offset: [ABSENT; 4],
        target: [ABSENT; 2],
    };
    for (role, bank) in fit.banks.iter().enumerate() {
        if let Some(winner) = locator.select_windows(bank, &row.windows) {
            arm.target[role] = winner.target;
        }
        for route in role * 2..role * 2 + 2 {
            if let Some(witness) = locator.nearest_windows(bank, &row.windows, route as u32) {
                arm.distance[route] = witness.distance;
                arm.offset[route] = witness.offset;
            }
        }
    }
    arm
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    let [mode, input, fit, ranks] = args.as_slice() else {
        return Err("usage: ending-differential {train|score} INPUT FIT.json RANKS.jsonl".into());
    };
    let training = match mode.as_str() {
        "train" => true,
        "score" => false,
        _ => return Err("unknown ending differential mode".into()),
    };
    let rows = packet(&fs::read(input)?)?;
    let fits: Vec<Fit> = serde_json::from_slice(&fs::read(fit)?)?;
    verify_fit(&fits, &rows, training)?;
    let ranks = fs::read_to_string(ranks)?;
    if ranks.lines().count() != rows.len() {
        return Err("ending score row count differs".into());
    }
    for (i, (line, row)) in ranks.lines().zip(&rows).enumerate() {
        let score: Score = serde_json::from_str(line)?;
        let fold = if training {
            row.family
        } else {
            (fits.len() - 1) as u32
        };
        if score.row != i || score.fold != fold {
            return Err(format!("ending score frame differs at row {i}").into());
        }
        let fit = fits.get(fold as usize).ok_or("missing ending fold")?;
        for (locator, device) in [
            (Locator::Unrestricted, score.unrestricted),
            (Locator::End, score.end),
            (Locator::Start, score.start),
        ] {
            if select(locator, fit, row) != device {
                return Err(format!("ending score words differ at row {i} in {locator:?}").into());
            }
        }
    }
    println!("{{\"rows\":{},\"arms\":3,\"bit_exact\":true}}", rows.len());
    Ok(())
}
