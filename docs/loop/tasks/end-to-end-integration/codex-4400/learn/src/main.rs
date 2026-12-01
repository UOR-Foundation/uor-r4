use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, BufWriter, Write};
use std::path::Path;

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const RADIUS: i32 = 64;
const WIDTH: usize = (2 * RADIUS + 1) as usize;
const FLOOR: i32 = -32768;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
struct Site {
    token_index: i32,
    token_id: u32,
    byte_start: usize,
    byte_end: usize,
    segment: usize,
}

#[derive(Deserialize)]
struct Blind {
    id: usize,
    sites: Vec<Site>,
    passage_tokens: Vec<Site>,
    question_tokens: Vec<Site>,
}

#[derive(Deserialize)]
struct Range {
    token_start: i32,
    token_end: i32,
    byte_start: usize,
    byte_end: usize,
}

#[derive(Deserialize)]
struct Label {
    id: usize,
    split: String,
    gold: Range,
    partner: Range,
}

#[derive(Debug, Default, PartialEq, Eq, Serialize)]
struct Anchors {
    length: usize,
    multiplicity: usize,
    ends: Vec<i32>,
}

fn lines<T: serde::de::DeserializeOwned>(path: &str) -> Result<Vec<T>> {
    BufReader::new(File::open(path)?)
        .lines()
        .map(|line| Ok(serde_json::from_str(&line?)?))
        .collect()
}

fn validate_tokens(tokens: &[Site], max: usize) -> Result<()> {
    if tokens.len() > max
        || tokens
            .iter()
            .any(|s| !(0..=16384).contains(&s.token_index) || s.byte_start >= s.byte_end)
        || tokens
            .windows(2)
            .any(|s| s[0].token_index >= s[1].token_index)
    {
        return Err("invalid original token walk".into());
    }
    Ok(())
}

fn follows(left: Site, right: Site) -> bool {
    left.segment == right.segment && left.token_index + 1 == right.token_index
}

fn anchors(passage: &[Site], query: &[Site]) -> Result<Anchors> {
    let mut best = Anchors::default();
    let mut origins = BTreeSet::new();
    for q in 0..query.len() {
        let mut matches = Vec::new();
        for p in 0..passage.len() {
            if passage[p].token_id != query[q].token_id {
                continue;
            }
            let mut length = 1;
            while let (Some(&pt), Some(&qt)) = (passage.get(p + length), query.get(q + length)) {
                if pt.token_id != qt.token_id
                    || !follows(passage[p + length - 1], pt)
                    || !follows(query[q + length - 1], qt)
                {
                    break;
                }
                length += 1;
            }
            let extends_left = p > 0
                && q > 0
                && follows(passage[p - 1], passage[p])
                && follows(query[q - 1], query[q])
                && passage[p - 1].token_id == query[q - 1].token_id;
            matches.push((p, length, extends_left));
        }
        let mut lengths = matches
            .iter()
            .map(|&(_, length, _)| length)
            .collect::<Vec<_>>();
        lengths.sort_unstable();
        for (p, length, extends_left) in matches {
            if extends_left || length < best.length {
                continue;
            }
            let multiplicity = lengths.len() - lengths.partition_point(|&other| other < length);
            if length > best.length || multiplicity < best.multiplicity {
                best.length = length;
                best.multiplicity = multiplicity;
                origins.clear();
            }
            if multiplicity == best.multiplicity {
                origins.insert(passage[p + length - 1].token_index);
            }
        }
    }
    if origins.len() > 64 {
        return Err("more than 64 retained exact-match origins".into());
    }
    best.ends = origins.into_iter().collect();
    Ok(best)
}

fn label_site(row: &Blind, span: &Range) -> Result<usize> {
    let index = row
        .sites
        .iter()
        .position(|s| s.token_index == span.token_start)
        .ok_or("label has no eligible original start token")?;
    let end = row
        .passage_tokens
        .iter()
        .find(|s| s.token_index == span.token_end - 1)
        .ok_or("label has no original terminal token")?;
    if span.token_start >= span.token_end
        || span.byte_start >= span.byte_end
        || !(row.sites[index].byte_start <= span.byte_start
            && span.byte_start < row.sites[index].byte_end)
        || !(end.byte_start < span.byte_end && span.byte_end <= end.byte_end)
    {
        return Err("label bytes do not agree with its original token span".into());
    }
    Ok(index)
}

fn prepare(blind: &str, grade: Option<&str>, packet: &str, diagnostics: &str) -> Result<()> {
    let rows: Vec<Blind> = lines(blind)?;
    if rows.is_empty() || rows.len() > 4096 {
        return Err("empty panel or panel above 4096 rows".into());
    }
    let mut labels = BTreeMap::new();
    if let Some(path) = grade {
        for label in lines::<Label>(path)? {
            if label.split != "fit" {
                return Err(format!("{}: label is outside the fit split", label.id).into());
            }
            if labels.insert(label.id, label).is_some() {
                return Err("duplicate grade id".into());
            }
        }
    }
    let mut row_words = Vec::new();
    let mut site_words = Vec::new();
    let mut anchor_words = Vec::new();
    let mut diagnostic_rows = Vec::new();
    let mut seen = BTreeSet::new();
    for row in &rows {
        if !seen.insert(&row.id) || row.sites.is_empty() {
            return Err("duplicate panel id or empty candidate walk".into());
        }
        validate_tokens(&row.sites, 4096)?;
        validate_tokens(&row.passage_tokens, 4096)?;
        validate_tokens(&row.question_tokens, 256)?;
        for site in &row.sites {
            let i = row
                .passage_tokens
                .binary_search_by_key(&site.token_index, |p| p.token_index)
                .map_err(|_| "candidate missing from original passage")?;
            if row.passage_tokens[i] != *site {
                return Err(format!("{} contains a non-original candidate", row.id).into());
            }
        }
        let anchor = anchors(&row.passage_tokens, &row.question_tokens)
            .map_err(|error| format!("{}: {error}", row.id))?;
        let (mut gold, mut partner) = (-1, -1);
        if grade.is_some() {
            let label = labels.remove(&row.id).ok_or("missing TRAIN label")?;
            gold = (site_words.len()
                + label_site(row, &label.gold)
                    .map_err(|error| format!("{}: gold: {error}", row.id))?)
                as i32;
            partner = (site_words.len()
                + label_site(row, &label.partner)
                    .map_err(|error| format!("{}: partner: {error}", row.id))?)
                as i32;
            if gold == partner || row.sites.len() < 3 {
                return Err(format!("{} lacks partner and third site", row.id).into());
            }
        }
        row_words.push([
            site_words.len() as i32,
            (site_words.len() + row.sites.len()) as i32,
            anchor_words.len() as i32,
            (anchor_words.len() + anchor.ends.len()) as i32,
            gold,
            partner,
        ]);
        site_words.extend(row.sites.iter().map(|s| s.token_index));
        anchor_words.extend(&anchor.ends);
        diagnostic_rows.push(json!({"id": row.id, "sites": row.sites.len(), "anchors": anchor}));
    }
    if !labels.is_empty() {
        return Err("unmatched TRAIN labels".into());
    }
    let mut out = BufWriter::new(File::create_new(packet)?);
    writeln!(
        out,
        "{} {} {}",
        rows.len(),
        site_words.len(),
        anchor_words.len()
    )?;
    for [s0, s1, a0, a1, g, p] in row_words {
        writeln!(out, "{s0} {s1} {a0} {a1} {g} {p}")?;
    }
    for value in site_words.into_iter().chain(anchor_words) {
        writeln!(out, "{value}")?;
    }
    out.flush()?;
    let mut report = BufWriter::new(File::create_new(diagnostics)?);
    for row in diagnostic_rows {
        writeln!(report, "{row}")?;
    }
    report.flush()?;
    Ok(())
}

fn pack(path: &Path, offset: i32) -> Result<()> {
    let mut file = File::create_new(path)?;
    file.write_all(b"UOR4400A")?;
    file.write_all(&offset.to_le_bytes())?;
    file.sync_all()?;
    Ok(())
}

fn unpack(path: &str) -> Result<i32> {
    let packed = fs::read(path)?;
    if packed.len() != 12 || &packed[..8] != b"UOR4400A" {
        return Err("bad native displacement artifact shape or version".into());
    }
    let offset = i32::from_le_bytes(packed[8..].try_into()?);
    if !(-RADIUS..=RADIUS).contains(&offset) {
        return Err("native displacement outside fit grid".into());
    }
    Ok(offset)
}

fn seal(grid: &str, folder: &str) -> Result<()> {
    let summary = fs::read_to_string(grid)?;
    let cells = summary
        .lines()
        .take(2 * WIDTH)
        .map(|row| {
            let values = row
                .split_whitespace()
                .map(str::parse::<i64>)
                .collect::<std::result::Result<Vec<_>, _>>()?;
            if values.len() != 2 {
                return Err("bad fit grid cell".into());
            }
            Ok((values[0], values[1]))
        })
        .collect::<Result<Vec<_>>>()?;
    if cells.len() != 2 * WIDTH {
        return Err("wrong fit grid size".into());
    }
    let folder = Path::new(folder);
    fs::create_dir(folder)?;
    let mut receipt = File::create_new(folder.join("fit.jsonl"))?;
    for (arm, cells) in ["correct", "exchanged"]
        .into_iter()
        .zip(cells.chunks_exact(WIDTH))
    {
        let (index, &(wins, margin)) = cells
            .iter()
            .enumerate()
            .max_by_key(|&(index, &(wins, margin))| {
                let offset = index as i32 - RADIUS;
                (wins, margin, -offset.abs(), -offset)
            })
            .ok_or("empty fit grid")?;
        let offset = index as i32 - RADIUS;
        pack(&folder.join(format!("{arm}.bin")), offset)?;
        writeln!(
            receipt,
            "{}",
            json!({"arm":arm,"offset":offset,"wins":wins,"margin":margin})
        )?;
    }
    pack(&folder.join("no-update.bin"), 0)?;
    let (wins, margin) = cells[RADIUS as usize];
    writeln!(
        receipt,
        "{}",
        json!({"arm":"no-update","offset":0,"wins":wins,"margin":margin})
    )?;
    Ok(())
}

fn emit(blind: &str, scores: &str, output: &str) -> Result<()> {
    let rows: Vec<Blind> = lines(blind)?;
    let scores = fs::read_to_string(scores)?;
    let mut scores = scores.split_whitespace().map(str::parse::<i32>);
    let mut captured = Vec::new();
    for row in rows {
        let mut winner = None;
        let (mut first, mut second) = (FLOOR, FLOOR);
        for site in row.sites {
            let value = scores.next().ok_or("score vector shortened")??;
            if !(FLOOR..=0).contains(&value) {
                return Err("score out of range".into());
            }
            if value > first {
                second = first;
                first = value;
                winner = Some(site);
            } else if value > second {
                second = value;
            }
        }
        let strict = first > second;
        let site = winner.filter(|_| strict);
        captured.push(
            json!({"id":row.id,"strict":strict,"score":first,"runner_up_score":second,
            "token_index":site.map(|s| s.token_index),"token_id":site.map(|s| s.token_id),
            "byte_start":site.map(|s| s.byte_start),"byte_end":site.map(|s| s.byte_end),
            "segment":site.map(|s| s.segment)}),
        );
    }
    if scores.next().is_some() {
        return Err("score vector has trailing data".into());
    }
    let mut out = BufWriter::new(File::create_new(output)?);
    for row in captured {
        writeln!(out, "{row}")?;
    }
    out.flush()?;
    Ok(())
}

fn main() -> Result<()> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let args = args.iter().map(String::as_str).collect::<Vec<_>>();
    match args.as_slice() {
        ["prepare-fit", blind, grade, packet, diag] => prepare(blind, Some(grade), packet, diag),
        ["prepare-score", blind, packet, diag] => prepare(blind, None, packet, diag),
        ["seal", grid, folder] => seal(grid, folder),
        ["offset", artifact] => {
            println!("{}", unpack(artifact)?);
            Ok(())
        }
        ["emit", blind, scores, output] => emit(blind, scores, output),
        _ => Err("expected prepare-fit, prepare-score, seal, offset or emit".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn site(token_index: i32, token_id: u32) -> Site {
        Site {
            token_index,
            token_id,
            byte_start: token_index as usize,
            byte_end: token_index as usize + 1,
            segment: 0,
        }
    }

    #[test]
    fn longest_then_least_repeated_exact_span_preserves_original_address() {
        let passage = [
            site(4, 11),
            site(5, 12),
            site(6, 9),
            site(7, 11),
            site(8, 12),
            site(9, 4),
            site(10, 31),
            site(11, 32),
        ];
        let query = [
            site(17, 11),
            site(18, 12),
            site(19, 7),
            site(20, 31),
            site(21, 32),
        ];
        assert_eq!(
            anchors(&passage, &query).unwrap(),
            Anchors {
                length: 2,
                multiplicity: 1,
                ends: vec![11]
            }
        );
        assert_eq!(
            anchors(&passage, &[site(17, 11), site(18, 12)]).unwrap(),
            Anchors {
                length: 2,
                multiplicity: 2,
                ends: vec![5, 8]
            }
        );
        assert_eq!(
            anchors(&passage, &[site(17, 99)]).unwrap(),
            Anchors::default()
        );
    }

    #[test]
    fn gap_breaks_consecutive_match() {
        let passage = [site(4, 11), site(6, 12)];
        let query = [site(17, 11), site(18, 12)];
        assert_eq!(
            anchors(&passage, &query).unwrap(),
            Anchors {
                length: 1,
                multiplicity: 1,
                ends: vec![4, 6]
            }
        );
    }
}
