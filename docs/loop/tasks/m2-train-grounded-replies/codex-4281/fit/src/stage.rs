use std::{collections::BTreeMap, fs, io::BufRead, path::Path};

use serde::Deserialize;
use uor_r4_integer::role_action::instruction::{
    bound::{Scope, Span},
    learned::Query,
};

use super::{
    checked_read, pack, publish, sha, write_new, write_point, write_word, Result, Source, FULL,
    TEACHER_SHA256,
};

const PACKET_VERSION: u32 = 2;
const PAIRS: usize = 2048;
const UNBOUND: usize = 48;

#[derive(Deserialize)]
struct Row {
    id: String,
    cohort: String,
    family_id: usize,
    kind: String,
    admission: String,
    admission_pair: Option<String>,
    qualifier: Option<String>,
    requested_role: Option<String>,
    requested_horizon: Option<u32>,
    prompt_ids: Vec<u32>,
    user_start: usize,
    user_end: usize,
    turns: [String; 2],
}

// Same signed qualifier/counterpart rule used in codex-4278/fit/src/stage.rs.
// No values, generated answer, or held reference is used in choosing scope.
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

type Pairs = BTreeMap<String, [Option<usize>; 2]>;

fn paired_rows(teacher: &[u8]) -> Result<(Vec<Row>, Pairs)> {
    let mut rows = Vec::new();
    let mut pairs = Pairs::new();
    let mut sentinels = 0;
    for (ordinal, line) in teacher.lines().enumerate() {
        let row: Row = serde_json::from_str(&line?)?;
        if row.cohort != "train" || row.family_id >= FULL {
            return Err("row outside the registered TRAIN families".into());
        }
        if let Some(pair) = row.admission_pair.as_ref() {
            let side = match row.admission.as_str() {
                "take" => 0,
                "defer" => 1,
                _ => return Err("paired row has invalid admission".into()),
            };
            if pairs.entry(pair.clone()).or_default()[side]
                .replace(ordinal)
                .is_some()
            {
                return Err("repeated TRAIN contrast member".into());
            }
        } else {
            sentinels += 1;
        }
        rows.push(row);
    }
    if pairs.len() != PAIRS || sentinels != UNBOUND || rows.len() != PAIRS * 2 + UNBOUND {
        return Err("TRAIN census differs from the frozen teacher".into());
    }
    Ok((rows, pairs))
}

struct Side {
    gold: u32,
    candidates: usize,
    same_polarity_rivals: usize,
    equal_point_rivals: usize,
}

fn stage_side(source: &Source, row: &Row, scope: Scope, output: &mut Vec<u8>) -> Result<Side> {
    let reader = source
        .model
        .role_action()
        .ok_or("TRAIN source reader missing")?;
    let turn = source.turn(&row.prompt_ids, row.user_start, row.user_end);
    let user = turn
        .prompt
        .get(turn.user_content.clone())
        .ok_or("invalid TRAIN frame")?;
    if source.codec.decode_bytes(user) != format!(" {}", row.turns[1]).as_bytes() {
        return Err("TRAIN row does not decode to the signed current user text".into());
    }
    let query = Query::new(&turn, reader.signatures(), &source.roots, &source.codec)?
        .ok_or("TRAIN row outside scope query bounds")?;
    let points = query.scope_candidates();
    let mut triples = Vec::new();
    query.scope_triples(|a, e, r| triples.push([a, e, r]));
    let addresses = [scope.affirmed, scope.excluded, scope.referenced];
    let mut matching = triples
        .iter()
        .enumerate()
        .filter(|(_, triple)| triple.map(|index| points[index].source.bytes) == addresses);
    let (gold, indices) = matching.next().ok_or("TRAIN gold scope tuple absent")?;
    if matching.next().is_some() || triples.len() < 2 {
        return Err("TRAIN requires exactly one gold tuple and at least one rival".into());
    }
    let is_take = |indices: [usize; 3]| -> Result<bool> {
        let surface = |slot: usize| {
            query
                .surface(points[slot].source.bytes)
                .ok_or("invalid candidate surface")
        };
        Ok(surface(indices[0])?.eq_ignore_ascii_case(surface(indices[2])?))
    };
    if is_take(*indices)? != (row.admission == "take") {
        return Err("TRAIN source tuple disagrees with its signed admission".into());
    }
    write_word(output, u32::try_from(points.len())?)?;
    for point in points {
        write_word(output, point.source.bytes.start)?;
        write_word(output, point.source.bytes.end)?;
        write_point(output, &point.point)?;
    }
    write_word(output, u32::try_from(triples.len())?)?;
    let gold_features = indices.map(|index| points[index].point);
    let mut same_polarity_rivals = 0;
    let mut equal_point_rivals = 0;
    for (ordinal, &triple) in triples.iter().enumerate() {
        for index in triple {
            write_word(output, u32::try_from(index)?)?;
        }
        if ordinal != gold {
            same_polarity_rivals += usize::from(is_take(triple)? == (row.admission == "take"));
            equal_point_rivals +=
                usize::from(triple.map(|index| points[index].point) == gold_features);
        }
    }
    let gold = u32::try_from(gold)?;
    write_word(output, gold)?;
    Ok(Side {
        gold,
        candidates: triples.len(),
        same_polarity_rivals,
        equal_point_rivals,
    })
}

pub(super) struct Train {
    pub packet: Vec<u8>,
    pub annotations: Vec<u8>,
    pub census: serde_json::Value,
}

pub(super) fn derive(source: &Source, teacher: &[u8]) -> Result<Train> {
    let (rows, pairs) = paired_rows(teacher)?;
    let mut packet = Vec::new();
    let mut annotations = Vec::new();
    let mut per_family = [0; FULL];
    let mut candidates = 0;
    let mut same_polarity_rivals = 0;
    let mut equal_point_rivals = 0;
    write_word(&mut packet, PACKET_VERSION)?;
    write_word(&mut packet, u32::try_from(pairs.len())?)?;
    for (key, sides) in pairs {
        let [Some(take), Some(defer)] = sides else {
            return Err("incomplete TRAIN opposition pair".into());
        };
        let [take_row, defer_row] = [&rows[take], &rows[defer]];
        if take_row.family_id != defer_row.family_id
            || take_row.requested_role != defer_row.requested_role
            || take_row.requested_horizon != defer_row.requested_horizon
            || take_row.turns[0] != defer_row.turns[0]
        {
            return Err("TRAIN opposition pair changes another field".into());
        }
        write_word(&mut packet, u32::try_from(take_row.family_id)?)?;
        for (ordinal, row, other) in [(take, take_row, defer_row), (defer, defer_row, take_row)] {
            let scope = signed_spans(row, other)?;
            let side = stage_side(source, row, scope, &mut packet)
                .map_err(|error| format!("TRAIN {} ({ordinal}): {error}", row.id))?;
            per_family[row.family_id] += 1;
            candidates += side.candidates;
            same_polarity_rivals += side.same_polarity_rivals;
            equal_point_rivals += side.equal_point_rivals;
            serde_json::to_writer(
                &mut annotations,
                &serde_json::json!({
                    "id": row.id, "teacher_ordinal": ordinal, "family": row.family_id,
                    "kind": row.kind, "pair": key, "admission": row.admission,
                    "scope": scope, "gold_candidate": side.gold, "candidate_count": side.candidates,
                    "same_polarity_rivals": side.same_polarity_rivals,
                    "equal_point_rivals": side.equal_point_rivals,
                }),
            )?;
            annotations.push(b'\n');
        }
    }
    if per_family != [512; FULL] || same_polarity_rivals == 0 {
        return Err("TRAIN lacks its registered family balance or same-label contrasts".into());
    }
    let census = serde_json::json!({
        "version": PACKET_VERSION, "teacher_sha256": TEACHER_SHA256,
        "pair_order": "ascending signed pair ID, take then defer",
        "pairs": PAIRS, "rows": per_family.iter().sum::<usize>(), "ignored_unbound_sentinels": UNBOUND,
        "family_rows": per_family, "candidates": candidates, "same_polarity_rivals": same_polarity_rivals,
        "equal_point_rivals": equal_point_rivals,
        "packet_sha256": sha(&packet), "annotations_sha256": sha(&annotations),
    });
    Ok(Train {
        packet,
        annotations,
        census,
    })
}

pub(super) fn run(args: &[String]) -> Result<()> {
    let [root, codec, teacher, baseline, output] = args else {
        return Err("stage requires ACT05_ROOT CODEC TEACHER BASELINE_WORDS OUTPUT".into());
    };
    let folds = pack::frozen_folds()?;
    let words = checked_read(Path::new(baseline), super::BASELINE_SHA256)?;
    let states = pack::read_fit(&words)?;
    let fold_receipt = pack::verify_folds(Path::new(root), &folds, &states)?;
    let bytes = pack::read_artifact(Path::new(root), &folds[FULL])?;
    let source = Source::read(&bytes, Path::new(codec))?;
    let teacher = checked_read(Path::new(teacher), TEACHER_SHA256)?;
    let train = derive(&source, &teacher)?;
    publish(Path::new(output), |dir| {
        write_new(&dir.join("scope-pairs.bin"), &train.packet)?;
        write_new(&dir.join("annotations.jsonl"), &train.annotations)?;
        write_new(&dir.join("baseline.words"), &words)?;
        write_new(&dir.join("folds.sha256"), fold_receipt.as_bytes())?;
        let mut census = train.census;
        census["baseline_sha256"] = serde_json::Value::String(sha(&words));
        census["folds_sha256"] = serde_json::Value::String(sha(fold_receipt.as_bytes()));
        write_new(
            &dir.join("stage.json"),
            &serde_json::to_vec_pretty(&census)?,
        )?;
        Ok(())
    })
}

pub(super) fn verify_train(
    root: &Path,
    teacher: &Path,
    source: &Source,
    receipt: &str,
) -> Result<serde_json::Value> {
    let signed = checked_read(teacher, TEACHER_SHA256)?;
    let expected = derive(source, &signed)?;
    if fs::read(root.join("scope-pairs.bin"))? != expected.packet
        || fs::read(root.join("annotations.jsonl"))? != expected.annotations
        || fs::read(root.join("folds.sha256"))? != receipt.as_bytes()
    {
        return Err("staged TRAIN bytes differ from signed derivation".into());
    }
    let mut census = expected.census;
    census["baseline_sha256"] = serde_json::Value::String(super::BASELINE_SHA256.to_owned());
    census["folds_sha256"] = serde_json::Value::String(sha(receipt.as_bytes()));
    if fs::read(root.join("stage.json"))? != serde_json::to_vec_pretty(&census)? {
        return Err("staged TRAIN receipt differs from signed derivation".into());
    }
    Ok(census)
}
