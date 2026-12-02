//! Frame frozen TRAIN with the ordinary D11 clause operator and verify device readback.
use serde::Deserialize;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File},
    io::{BufWriter, Write},
    path::Path,
    process::ExitCode,
};
use uor_r4_integer::{
    discrete_d11::{pack_role_action, IntegerDiscreteModel, RoleActionBinding},
    role_action::{
        clause_relation::{Attachment, Candidates, Policy},
        window_pair::{Bank, Pair, Prototype, Score},
        Turn, ABSENT,
    },
};
use uor_r4_tokenizer::{dialogue::DialogueProtocol, ByteBpeTokenizer};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const FAMILIES: usize = 8;
const N: usize = 4096;
const SIGNED_TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const SIGNED_PARENT: &str = "2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302";
const ARMS: [(Attachment, &str); 2] = [
    (Attachment::Matched, "matched"),
    (Attachment::Displaced, "displaced"),
];

#[derive(Deserialize)]
struct Literal {
    id: String,
    family_id: usize,
    admission: String,
    prompt: String,
    prompt_ids: Vec<u32>,
    user_start: usize,
    user_end: usize,
    second_suffix: Vec<u32>,
}

struct Row {
    id: String,
    family: usize,
    label: usize,
    points: [Candidates; 2],
}

#[derive(Clone, Copy)]
struct Group {
    family: usize,
    wrapper: usize,
    rows: [usize; 4],
}

fn sha(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

fn fields<T: std::str::FromStr, const N: usize>(text: &str) -> Result<[T; N]>
where
    T::Err: std::error::Error + 'static,
{
    let parsed = text
        .split('\t')
        .map(str::parse)
        .collect::<std::result::Result<Vec<_>, _>>()?;
    parsed
        .try_into()
        .map_err(|_| "wrong TSV field count".into())
}

fn load(
    parent: &Path,
    codec_path: &Path,
    prior: &Path,
    teacher: &Path,
    ordinals: &Path,
) -> Result<Vec<Row>> {
    let parent_bytes = fs::read(parent)?;
    let codec_bytes = fs::read(codec_path)?;
    if sha(&parent_bytes) != SIGNED_PARENT || sha(&codec_bytes) != SIGNED_TOKENIZER {
        return Err("signed parent or tokenizer identity mismatch".into());
    }
    let codec = ByteBpeTokenizer::from_tokenizer_json_bytes(&codec_bytes)
        .ok_or("invalid tokenizer JSON")?;
    let protocol = DialogueProtocol::literal_roles_version(&codec, 2)?;
    let encoder = protocol.bind(&codec)?;
    let atomic = |text: &str| -> Result<u32> {
        match codec.encode(text).as_slice() {
            [id] if codec.decode_bytes(&[*id]) == text.as_bytes() => Ok(*id),
            _ => Err("literal tokenizer has no atomic turn delimiter".into()),
        }
    };
    let period = atomic(".")?;
    let other_sentence_ends = [atomic("?")?, atomic("!")?];
    let prior = IntegerDiscreteModel::from_bytes(&fs::read(prior.join("fold-8/ordered-all.d11"))?)?;
    let reader = prior
        .role_action()
        .ok_or("missing prior role/action reader")?;
    if reader.rows().len() != 376
        || reader.window_policy().is_none()
        || prior.tokenizer_sha256() != Some(SIGNED_TOKENIZER)
    {
        return Err("prior reader identity mismatch".into());
    }
    let roots = prior.packed_codebook_roots();
    let mut literals: BTreeMap<String, Literal> = BTreeMap::new();
    // Bridge sentinels use a different enrollment and do not provide origins.
    for line in fs::read_to_string(teacher)?.lines() {
        let value: serde_json::Value = serde_json::from_str(line)?;
        if value["admission_pair"].is_null() {
            continue;
        }
        let literal: Literal = serde_json::from_value(value)?;
        if literals.insert(literal.id.clone(), literal).is_some() {
            return Err("duplicate literal identity".into());
        }
    }
    let mut rows = Vec::new();
    for line in fs::read_to_string(ordinals)?.lines() {
        let cells: Vec<_> = line.split('\t').collect();
        let [ordinal, family, _, id] = *cells.as_slice() else {
            return Err("invalid matched ordinal record".into());
        };
        let literal = literals
            .remove(id)
            .ok_or("matched ordinal missing from frozen TRAIN")?;
        let (suffix, content) = encoder.encode_user_prefix_with_range(&literal.prompt, true);
        let content = content.ok_or("literal has no text")?;
        let start = literal
            .prompt_ids
            .len()
            .checked_sub(suffix.tokens.len())
            .ok_or("frozen prompt is shorter than current literal turn")?;
        if ordinal.parse::<usize>()? != rows.len()
            || family.parse::<usize>()? != literal.family_id
            || literal.family_id >= FAMILIES
            || literal.prompt_ids[start..] != suffix.tokens
            || literal.second_suffix != suffix.tokens
            || (literal.user_start, literal.user_end)
                != (start + content.start, start + content.end)
        {
            return Err("frozen ordinal, family, or literal encoding differs".into());
        }
        let label = match literal.admission.as_str() {
            "defer" => 0,
            "take" => 1,
            _ => return Err("unexpected admission label".into()),
        };
        let turn = Turn {
            prompt: &literal.prompt_ids,
            user_content: literal.user_start..literal.user_end,
            period,
            other_sentence_ends,
            eos: protocol.eos_id,
        };
        let points = [
            reader.clause_candidates(&turn, &roots, &codec, ARMS[0].0)?,
            reader.clause_candidates(&turn, &roots, &codec, ARMS[1].0)?,
        ];
        if points[0].entries().len() != points[1].entries().len()
            || points[0]
                .entries()
                .iter()
                .zip(points[1].entries())
                .any(|(a, b)| a.slot == b.slot)
        {
            return Err("attachment comparison violates its support or distinct address".into());
        }
        rows.push(Row {
            id: id.to_owned(),
            family: literal.family_id,
            label,
            points,
        });
    }
    if rows.len() != N || !literals.is_empty() {
        return Err("wrong frozen matched census".into());
    }
    Ok(rows)
}

fn word(output: &mut impl Write, value: usize) -> Result<()> {
    output.write_all(&u32::try_from(value)?.to_le_bytes())?;
    Ok(())
}

fn row_bytes(output: &mut impl Write, row: &Row, arm: usize) -> Result<()> {
    let points = row.points[arm].entries();
    for value in [row.family, row.label, points.len()] {
        word(output, value)?;
    }
    for candidate in points {
        word(output, candidate.slot)?;
        for value in candidate.pair.first.iter().chain(&candidate.pair.second) {
            output.write_all(&value.to_le_bytes())?;
        }
    }
    Ok(())
}

fn project(rows: &[Row], output: &Path) -> Result<()> {
    fs::create_dir(output)?;
    for (arm, (_, name)) in ARMS.iter().enumerate() {
        let mut bytes = BufWriter::new(File::create(output.join(format!("{name}.bin")))?);
        bytes.write_all(b"UORREL01")?;
        word(&mut bytes, rows.len())?;
        for row in rows {
            row_bytes(&mut bytes, row, arm)?;
        }
        bytes.flush()?;
    }
    Ok(())
}

fn groups(path: &Path, rows: &[Row]) -> Result<Vec<Group>> {
    let mut seen = BTreeSet::new();
    let mut groups = Vec::new();
    for line in fs::read_to_string(path)?.lines() {
        let [family, wrapper, a, b, c, d] = fields::<usize, 6>(line)?;
        for (i, row) in [a, b, c, d].into_iter().enumerate() {
            if row >= N
                || !seen.insert(row)
                || rows[row].family != family
                || rows[row].label != i % 2
            {
                return Err("invalid four-row identity".into());
            }
        }
        if wrapper > 1 {
            return Err("invalid wrapper identity".into());
        }
        groups.push(Group {
            family,
            wrapper,
            rows: [a, b, c, d],
        });
    }
    if groups.len() != N / 4 || seen.len() != N {
        return Err("invalid group census".into());
    }
    Ok(groups)
}

fn supported(group: &Group, rows: &[Row], arm: usize) -> bool {
    group
        .rows
        .iter()
        .all(|&r| !rows[r].points[arm].entries().is_empty())
}

fn case_margin(score: Score, label: usize) -> i32 {
    if score.distances[label] == ABSENT || score.distances[label ^ 1] == ABSENT {
        return 0;
    }
    score.distances[label ^ 1] as i32 - score.distances[label] as i32
}

fn candidates(
    rows: &[Row],
    arm: usize,
    train: &[&Group],
    label: usize,
) -> BTreeMap<([i16; 32], [i16; 32]), (usize, usize)> {
    let mut points = BTreeMap::new();
    for group in train {
        for &i in &group.rows {
            if rows[i].label != label {
                continue;
            }
            for candidate in rows[i].points[arm].entries() {
                let Pair { first, second } = candidate.pair;
                let origin = (i, candidate.slot);
                points
                    .entry((first, second))
                    .and_modify(|p: &mut (usize, usize)| *p = (*p).min(origin))
                    .or_insert(origin);
            }
        }
    }
    points
}

fn load_banks(
    path: &Path,
    rows: &[Row],
    groups: &[Group],
    arm: usize,
) -> Result<Vec<(Policy, serde_json::Value)>> {
    let mut banks = Vec::new();
    for line in fs::read_to_string(path)?.lines() {
        let [fold, r0, s0, r1, s1, support, unique0, unique1, wins, margin] =
            fields::<i32, 10>(line)?;
        let fold = usize::try_from(fold)?;
        if fold != banks.len() || fold > FAMILIES {
            return Err("invalid fit fold".into());
        }
        let train: Vec<_> = groups
            .iter()
            .filter(|g| g.family != fold && supported(g, rows, arm))
            .collect();
        if usize::try_from(support)? != train.len() {
            return Err("GPU used a different TRAIN support census".into());
        }
        let mut points = Vec::new();
        for (label, (row, slot, unique)) in [(r0, s0, unique0), (r1, s1, unique1)]
            .into_iter()
            .enumerate()
        {
            let row = usize::try_from(row)?;
            let slot = usize::try_from(slot)?;
            let origin = rows
                .get(row)
                .ok_or("prototype origin outside frozen panel")?;
            let pair = origin.points[arm]
                .entries()
                .iter()
                .find(|candidate| candidate.slot == slot)
                .ok_or("wrong prototype origin slot")?
                .pair;
            let eligible = candidates(rows, arm, &train, label);
            if origin.family == fold
                || origin.label != label
                || eligible.len() != usize::try_from(unique)?
                || eligible.get(&(pair.first, pair.second)) != Some(&(row, slot))
            {
                return Err("prototype identity or unique pool census differs".into());
            }
            points.push(Prototype {
                pair,
                target: label as u32,
                votes: u32::try_from(support)?,
            });
        }
        let bank = Bank {
            points: points.try_into().map_err(|_| "incorrect bank width")?,
        };
        let mut observed = [0, 0];
        for g in &train {
            let least = g
                .rows
                .iter()
                .map(|&r| case_margin(rows[r].points[arm].score(&bank), rows[r].label))
                .min()
                .ok_or("empty quartet")?;
            observed[0] += i32::from(least > 0);
            observed[1] += least.clamp(-64, 64);
        }
        if observed != [wins, margin] {
            return Err("GPU selected objective differs from shared Rust replay".into());
        }
        banks.push((Policy { attachment: ARMS[arm].0, admission: bank }, json!({
            "fold":fold,"support":support,"unique":[unique0,unique1],"train_wins":wins,"train_margin":margin,
            "origins":[[r0,s0],[r1,s1]]
        })));
    }
    if banks.len() != FAMILIES + 1 {
        return Err("wrong fit census".into());
    }
    Ok(banks)
}

fn differential(
    path: &Path,
    full: bool,
    banks: &[(Policy, serde_json::Value)],
    rows: &[Row],
    arm: usize,
) -> Result<Vec<Score>> {
    let mut all = Vec::new();
    for line in fs::read_to_string(path)?.lines() {
        let [index, d0, d1, s0, s1, target] = fields::<u32, 6>(line)?;
        let row = rows
            .get(index as usize)
            .ok_or("GPU row outside literal panel")?;
        let score =
            row.points[arm].score(&banks[if full { FAMILIES } else { row.family }].0.admission);
        if index as usize != all.len()
            || score.distances != [d0, d1]
            || score.slots != [s0, s1]
            || score.selected.map_or(ABSENT, |m| m.target) != target
        {
            return Err(
                format!("GPU/Rust distances, slots or route disagree at row {index}").into(),
            );
        }
        all.push(score);
    }
    if all.len() != N {
        return Err("wrong replay census".into());
    }
    Ok(all)
}

fn summarize(
    rows: &[Row],
    groups: &[Group],
    scores: &[Score],
    collisions: &Path,
    arm: usize,
) -> Result<serde_json::Value> {
    let mut known = BTreeSet::new();
    for line in fs::read_to_string(collisions)?.lines().skip(1) {
        let [_, family, wrapper, placement, a, b] = fields::<usize, 6>(line)?;
        if (family, wrapper, placement) != (1, 1, 1) || !known.insert((a, b)) {
            return Err("unexpected turn in frozen collision set".into());
        }
    }
    if known.len() != 64 {
        return Err("wrong frozen collision count".into());
    }
    let mut stats = [[[0u32; 13]; 2]; FAMILIES];
    let mut known_stats = [0u32; 5];
    let mut collision_rows = Vec::new();
    for group in groups {
        let [a, b, c, d] = group.rows;
        let margins = group.rows.map(|r| case_margin(scores[r], rows[r].label));
        let wins = margins.map(|x| x > 0);
        let support = group
            .rows
            .map(|r| !rows[r].points[arm].entries().is_empty());
        let ties = margins
            .iter()
            .zip(support)
            .map(|(&m, s)| s && m == 0)
            .filter(|x| *x)
            .count() as u32;
        let metrics = [
            1,
            u32::from(wins.iter().all(|&x| x)),
            u32::from(wins[0] && wins[1]),
            u32::from(wins[2] && wins[3]),
            u32::from(wins[0]),
            u32::from(wins[1]),
            u32::from(wins[2]),
            u32::from(wins[3]),
            ties,
            support.into_iter().filter(|x| !*x).count() as u32,
            u32::from(margins[0] < 0) + u32::from(margins[2] < 0),
            u32::from(margins[1] < 0) + u32::from(margins[3] < 0),
            u32::from(support.iter().all(|&x| x)),
        ];
        for (value, add) in stats[group.family][group.wrapper].iter_mut().zip(metrics) {
            *value += add;
        }
        if known.remove(&(c, d)) {
            known_stats[0] += 1;
            let geometry = |r: usize| {
                rows[r].points[arm]
                    .entries()
                    .iter()
                    .map(|p| (p.pair.first, p.pair.second))
                    .collect::<BTreeSet<_>>()
            };
            known_stats[1] += u32::from(support[2] && support[3] && geometry(c) != geometry(d));
            known_stats[2] += metrics[3];
            known_stats[3] += metrics[1];
            known_stats[4] += u32::from(geometry(a) == geometry(c) && geometry(b) == geometry(d));
            collision_rows.push(json!({
                "group_rows": group.rows.map(|index| {
                    let row = &rows[index];
                    json!({
                        "ordinal":index, "id":row.id, "expected":row.label,
                        "points":row.points[arm].entries().iter().map(|p|
                            json!({"slot":p.slot, "endpoint_tokens":p.endpoint_tokens, "exposes_key":p.exposes_key})
                        ).collect::<Vec<_>>(),
                        "score":scores[index],
                    })
                }),
                "complete_quartet":metrics[1] == 1,
                "after_pair":metrics[3] == 1,
            }));
        }
    }
    if !known.is_empty() || known_stats[0] != 64 {
        return Err("incomplete frozen collision join".into());
    }
    Ok(json!({
        "columns":["groups","quartets","before_pairs","after_pairs","before_defer","before_take","after_defer","after_take","ties","no_binding","false_take","false_defer","fully_supported"],
        "by_family_wrapper":stats,
        "collision_columns":["groups","distinct_after_geometry","after_pairs","quartets","same_labels_invariant_to_neutral_move"],
        "known_collisions":known_stats,
        "collision_rows":collision_rows,
        "all_row_scores_bit_matched":N*2,
    }))
}

fn train_digest(rows: &[Row], groups: &[Group], fold: usize, arm: usize) -> Result<String> {
    let mut bytes = b"UORCLTRAIN01".to_vec();
    for group in groups
        .iter()
        .filter(|g| g.family != fold && supported(g, rows, arm))
    {
        word(&mut bytes, group.family)?;
        word(&mut bytes, group.wrapper)?;
        for r in group.rows {
            bytes.extend_from_slice(rows[r].id.as_bytes());
            row_bytes(&mut bytes, &rows[r], arm)?;
        }
    }
    Ok(sha(&bytes))
}

fn pack(
    parent: &Path,
    prior: &Path,
    rows: &[Row],
    groups_file: &Path,
    collisions: &Path,
    fits: &Path,
    out: &Path,
) -> Result<()> {
    let groups = groups(groups_file, rows)?;
    let parent = fs::read(parent)?;
    fs::create_dir(out)?;
    for (arm, (_, name)) in ARMS.iter().enumerate() {
        let input = fits.join(name);
        let directory = out.join(name);
        fs::create_dir(&directory)?;
        let banks = load_banks(&input.join("origins.tsv"), rows, &groups, arm)?;
        differential(&input.join("full.tsv"), true, &banks, rows, arm)?;
        let scores = differential(&input.join("held.tsv"), false, &banks, rows, arm)?;
        let summary = summarize(rows, &groups, &scores, collisions, arm)?;
        fs::write(
            directory.join("summary.json"),
            serde_json::to_vec_pretty(&summary)?,
        )?;
        let joined: Vec<_> = rows
            .iter()
            .zip(scores)
            .map(|(row, score)| {
                json!({
                    "id":row.id,"family":row.family,"target":row.label,"score":score
                })
            })
            .collect();
        fs::write(
            directory.join("held-scores.json"),
            serde_json::to_vec(&joined)?,
        )?;
        for (fold, (policy, fit)) in banks.into_iter().enumerate() {
            let name = format!("fold-{fold}");
            let old_bytes = fs::read(prior.join(&name).join("ordered-all.d11"))?;
            let old = IntegerDiscreteModel::from_bytes(&old_bytes)?;
            let base = old.role_action().ok_or("missing frozen prior reader")?;
            let base_words = base.to_bytes();
            let treatment = base.clone().with_clause_relation(policy.clone())?;
            let words = treatment.to_bytes();
            if treatment.rows().len() != 376
                || old.tokenizer_sha256() != Some(SIGNED_TOKENIZER)
                || words.len() != base_words.len() + 288
                || words.get(12..12 + base_words.len()) != Some(base_words.as_slice())
            {
                return Err("the relation carrier changed the prior reader words".into());
            }
            let train = train_digest(rows, &groups, fold, arm)?;
            let config = serde_json::to_vec_pretty(&json!({
                "fit":fit,"arm":policy.attachment,"train_sha256":train,"vote_pairs":policy.admission,
                "prior_model_sha256":sha(&old_bytes),"invariant_reader_sha256":sha(&base_words),
                "outer_words_added":288,"tokenizer_sha256":SIGNED_TOKENIZER,"signed_parent_sha256":SIGNED_PARENT,
            }))?;
            let binding = RoleActionBinding {
                seed: 0,
                train_sha256: train,
                fit_config_sha256: sha(&config),
            };
            let artifact = pack_role_action(&parent, &words, &binding)?;
            let loaded = IntegerDiscreteModel::from_bytes(&artifact)?;
            let actual = loaded.role_action().ok_or("round-trip reader missing")?;
            if actual.clause_relation() != Some(&policy)
                || actual.to_bytes() != words
                || loaded.tokenizer_sha256() != old.tokenizer_sha256()
                || loaded.packed_codebook_roots() != old.packed_codebook_roots()
                || !loaded.role_action_binding().is_some_and(|b| {
                    b.train_sha256 == binding.train_sha256
                        && b.fit_config_sha256 == binding.fit_config_sha256
                })
            {
                return Err("relation artifact lossless readback failed".into());
            }
            let path = directory.join(name);
            fs::create_dir(&path)?;
            fs::write(path.join("config.json"), config)?;
            fs::write(path.join("ordered-all.d11"), &artifact)?;
            fs::write(
                path.join("manifest.json"),
                serde_json::to_vec_pretty(&json!({
                    "prior_bytes":old_bytes.len(),"relation_bytes":artifact.len(),
                    "artifact_sha256":sha(&artifact),"reader_sha256":sha(&words),
                    "frozen_uoract03_sha256":sha(&base_words),"preserved_writer_rows":376,
                }))?,
            )?;
        }
    }
    Ok(())
}

fn run() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [cmd, parent, codec, prior, teacher, ordinals, rest @ ..] => {
            let parent = Path::new(parent);
            let prior = Path::new(prior);
            let rows = load(
                parent,
                Path::new(codec),
                prior,
                Path::new(teacher),
                Path::new(ordinals),
            )?;
            match (cmd.as_str(), rest) {
                ("project", [out]) => project(&rows, Path::new(out)),
                ("pack", [groups, collisions, fits, out]) => pack(
                    parent,
                    prior,
                    &rows,
                    Path::new(groups),
                    Path::new(collisions),
                    Path::new(fits),
                    Path::new(out),
                ),
                _ => Err("expected project OUTPUT or pack GROUPS COLLISIONS FIT OUTPUT".into()),
            }
        }
        _ => Err(
            "usage: quartet-clause-relation COMMAND PARENT CODEC PRIOR TEACHER ORDINALS ...".into(),
        ),
    }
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
