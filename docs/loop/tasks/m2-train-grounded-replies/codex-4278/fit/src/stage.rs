use std::{
    collections::{BTreeMap, HashSet},
    fs,
    io::{BufRead, BufReader, Write},
    path::Path,
};

use serde::Deserialize;
use uor_r4_integer::role_action::instruction::{
    bound::{Scope, Span},
    learned::{Occurrence, Point, Query},
};

use super::{new_output, sha, write_point, write_word, Result, Source, FULL, TRAIN_SCHEMA};

#[derive(Deserialize)]
struct Row {
    family_id: usize,
    kind: String,
    admission: String,
    admission_pair: Option<String>,
    qualifier: Option<String>,
    directions: Option<String>,
    instruction: Option<String>,
    requested_role: Option<String>,
    requested_horizon: Option<u32>,
    prompt_ids: Vec<u32>,
    user_start: usize,
    user_end: usize,
    turns: [String; 2],
}

fn one_offset(source: &str, pattern: &str) -> Result<usize> {
    let mut matches = source.match_indices(pattern);
    let first = matches
        .next()
        .ok_or("training cue absent from own source")?;
    if matches.next().is_some() {
        return Err("training cue repeats in its own source".into());
    }
    Ok(first.0)
}

fn lexical(text: &str) -> Vec<(usize, &str)> {
    let mut offset = 0;
    text.split_inclusive(|c: char| !c.is_alphanumeric())
        .filter_map(|piece| {
            let start = offset;
            offset += piece.len();
            let word = piece.trim_end_matches(|c: char| !c.is_alphanumeric());
            (!word.is_empty()).then_some((start, word))
        })
        .collect()
}

fn signed_spans(current: &Row, opposite: &Row) -> Result<Scope> {
    let q = current.qualifier.as_deref().ok_or("missing qualifier")?;
    let offset = 1 + one_offset(&current.turns[1], q)?;
    let terms = lexical(q);
    let swapped = lexical(
        opposite
            .qualifier
            .as_deref()
            .ok_or("missing counterpart qualifier")?,
    );
    if terms.len() != swapped.len() {
        return Err("training scope counterpart changed length".into());
    }
    let differs = terms
        .iter()
        .zip(swapped)
        .enumerate()
        .filter_map(|(i, (a, b))| (a.1 != b.1).then_some(i))
        .collect::<Vec<_>>();
    let [x, y] = differs.as_slice() else {
        return Err("training scope counterpart does not swap exactly two terms".into());
    };
    let start = terms[*x];
    let end = terms[*y];
    let heading = *terms
        .iter()
        .skip(*y + 1)
        .rev()
        .find(|(_, term)| term.eq_ignore_ascii_case(start.1) || term.eq_ignore_ascii_case(end.1))
        .ok_or("scope counterpart has no later physical heading")?;
    let own = if heading.1.eq_ignore_ascii_case(start.1) {
        start
    } else {
        end
    };
    let other = if own == start { end } else { start };
    let (affirmed, excluded) = match current.admission.as_str() {
        "take" => (own, other),
        "defer" => (other, own),
        _ => return Err("unknown training admission".into()),
    };
    let span = |(start, term): (usize, &str)| Span {
        start: (offset + start) as u32,
        end: (offset + start + term.len()) as u32,
    };
    Ok(Scope {
        affirmed: span(affirmed),
        excluded: span(excluded),
        referenced: span(heading),
    })
}

pub fn run(args: &[String]) -> Result<()> {
    let [base, codec, teacher, output] = args else {
        return Err("stage requires BASE CODEC TEACHER OUTPUT".into());
    };
    let source = Source::read(Path::new(base), Path::new(codec))?;
    let reader = source
        .model
        .role_action()
        .ok_or("training source reader is missing")?;
    let mut rows = Vec::<Row>::new();
    let mut pairs: BTreeMap<String, [Option<usize>; 2]> = BTreeMap::new();
    let mut sentinels = 0;
    for (ordinal, line) in BufReader::new(fs::File::open(teacher)?).lines().enumerate() {
        let row: Row = serde_json::from_str(&line?)?;
        if row.family_id >= FULL {
            return Err("a training observation has no registered family".into());
        }
        if let Some(pair) = row.admission_pair.as_deref() {
            let polarity = usize::from(row.admission != "take");
            if pairs.entry(pair.to_owned()).or_default()[polarity]
                .replace(ordinal)
                .is_some()
            {
                return Err("repeated training contrast member".into());
            }
        } else {
            sentinels += 1;
        }
        rows.push(row);
    }
    if rows.len() != 4144 || pairs.len() != 2048 || sentinels != 48 {
        return Err("TRAIN case census differs from the frozen teacher".into());
    }
    let output = Path::new(output);
    fs::create_dir(output)?;
    let mut coordinates: BTreeMap<(usize, usize, Point), (usize, Occurrence)> = BTreeMap::new();
    let mut unavailable = [0; 3];
    let mut per_family = [0; FULL];
    let mut gold_spans = new_output(&output.join("annotations.jsonl"))?;
    for (ordinal, row) in rows.iter().enumerate() {
        let Some(pair) = row.admission_pair.as_deref() else {
            continue;
        };
        let [Some(take), Some(defer)] = pairs[pair] else {
            return Err("incomplete training scope pair".into());
        };
        let positive = &rows[take];
        let alternate = &rows[if ordinal == take { defer } else { take }];
        if positive.family_id != row.family_id
            || alternate.family_id != row.family_id
            || alternate.requested_role != row.requested_role
            || alternate.requested_horizon != row.requested_horizon
        {
            return Err("training counterpart changed a held field".into());
        }
        let scope = signed_spans(row, alternate)?;
        let turn = source.turn(&row.prompt_ids, row.user_start, row.user_end);
        if source.codec.decode_bytes(
            turn.prompt
                .get(turn.user_content.clone())
                .ok_or("invalid training frame")?,
        ) != format!(" {}", row.turns[1]).as_bytes()
        {
            return Err(format!(
                "train row {ordinal} does not map exactly to the current user bytes"
            )
            .into());
        }
        let query = Query::new(&turn, reader.signatures(), &source.roots, &source.codec)?
            .ok_or("training row outside query bounds")?;
        let candidates = query.scope_candidates();
        let addresses = [scope.affirmed, scope.excluded, scope.referenced];
        let mut triplet = None;
        query.scope_triples(|a, e, r| {
            if [a, e, r].map(|index| candidates[index].source.bytes) == addresses {
                triplet = Some([a, e, r]);
            }
        });
        let mut observe = |head, interned: Occurrence, point| {
            coordinates
                .entry((head, row.family_id, point))
                .or_insert((ordinal, interned));
        };
        if let Some(indices) = triplet {
            for (head, index) in indices.into_iter().enumerate() {
                let witness = &candidates[index];
                observe(head, witness.source, witness.point);
            }
        } else {
            unavailable[0] += 1;
        }
        let role = match row.requested_role.as_deref() {
            Some("home") => 3,
            Some("job") => 4,
            _ => return Err("missing training role".into()),
        };
        let end = match row.requested_horizon {
            Some(3) => 5,
            Some(4) => 6,
            _ => return Err("missing training release action".into()),
        };
        let actions = query.action_candidates(scope.referenced)?;
        let phrases = [
            positive
                .directions
                .as_deref()
                .ok_or("missing TRAIN role annotation")?,
            positive
                .instruction
                .as_deref()
                .ok_or("missing TRAIN release annotation")?,
        ];
        for (head, phrase) in [role, end].into_iter().zip(phrases) {
            let start = (1 + one_offset(&row.turns[1], phrase)?) as u32;
            let candidate = actions
                .iter()
                .find(|p| p.source.bytes.start <= start && start < p.source.bytes.end);
            if let Some(candidate) = candidate {
                observe(head, candidate.source, candidate.point);
            } else {
                unavailable[if head < 5 { 1 } else { 2 }] += 1;
            }
        }
        per_family[row.family_id] += 1;
        serde_json::to_writer(
            &mut gold_spans,
            &serde_json::json!({
                "ordinal":ordinal, "family":row.family_id, "kind":row.kind, "scope":scope,
                "scope_witness":triplet.is_some(), "role_head":role, "pending_head":end
            }),
        )?;
        gold_spans.write_all(b"\n")?;
    }
    let mut observations = new_output(&output.join("observations.bin"))?;
    let mut provenance = new_output(&output.join("origins.jsonl"))?;
    write_word(&mut observations, TRAIN_SCHEMA)?;
    write_word(&mut observations, coordinates.len() as u32)?;
    let observation_counts: HashSet<(usize, usize)> = coordinates
        .keys()
        .map(|&(head, family, _)| (head, family))
        .collect();
    for (index, ((head, family, point), (teacher_ordinal, occurrence))) in
        coordinates.into_iter().enumerate()
    {
        write_word(&mut observations, family as u32)?;
        write_word(&mut observations, head as u32)?;
        write_point(&mut observations, &point)?;
        serde_json::to_writer(
            &mut provenance,
            &serde_json::json!({
                "observation":index,"family":family,"head":head,"teacher_ordinal":teacher_ordinal,"source":occurrence
            }),
        )?;
        provenance.write_all(b"\n")?;
    }
    serde_json::to_writer_pretty(
        new_output(&output.join("stage.json"))?,
        &serde_json::json!({
            "seed":super::SEED, "family_rows":per_family, "missing_projections":unavailable,
            "teacher_sha256":sha(&fs::read(teacher)?), "ignored_unbound_sentinels":sentinels,
            "covered_head_family_pairs":observation_counts.len(),
            "fit":"observed points, mean L1 medoid then farthest-first, family excluded prior to fitting",
            "scope_projections":"left-tail, right-head, joined governance with center removed",
            "action_projections":"ordered complete clause, leading six, trailing six"
        }),
    )?;
    Ok(())
}
