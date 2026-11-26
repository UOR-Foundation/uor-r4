use std::{
    fs,
    io::{BufWriter, Write},
    path::Path,
};

use serde::Deserialize;
use uor_r4_integer::{
    discrete_d11::IntegerDiscreteModel,
    role_action::instruction::{
        bound::{FirstRole, Pending, Scope, Span},
        learned::{ActionPoint, Controls, Learned, Query, Selection, SelectionStatus},
    },
};
use uor_r4_tokenizer::dialogue::DialogueProtocol;

use super::{
    checked_read, new_output, pack, publish, sha, write_point, write_word, Result, Source,
    CODEC_SHA256, FULL, TEACHER_SHA256,
};

const TRAIN_SCHEMA: u32 = 1;

const ABSENT: u32 = u32::MAX;
const SCOPE: usize = 1;
const ROLE: usize = 2;
const PENDING: usize = 3;
const ARMS: [&str; 4] = ["all", "scope", "first_role", "pending"];

#[derive(Deserialize)]
struct Gold {
    affirmed: Span,
    excluded: Span,
    referenced: Span,
    first_role: FirstRole,
    pending: Pending,
}

#[derive(Deserialize)]
struct Earlier {
    prompt: Vec<u32>,
    ids: Vec<u32>,
}

#[derive(Deserialize)]
struct Stock {
    earlier: Earlier,
    prompt: Vec<u32>,
}

#[derive(Deserialize)]
struct Row {
    id: String,
    cohort: String,
    fold: usize,
    turns: [String; 2],
    stock: Stock,
    gold_binding: Gold,
    role_phrase: Span,
    pending_phrase: Span,
    role_mentioned_first: Option<FirstRole>,
}

fn decoded(span: Span) -> Span {
    Span {
        start: span.start + 1,
        end: span.end + 1,
    }
}

fn role_id(role: FirstRole) -> u32 {
    if role == FirstRole::Home {
        0
    } else {
        1
    }
}

fn pending_id(pending: Pending) -> u32 {
    if pending == Pending::Stop {
        0
    } else {
        1
    }
}

fn words(selection: Selection) -> [u32; 3] {
    let code = match selection.status {
        SelectionStatus::Supplied => 0,
        SelectionStatus::Chosen => 1,
        SelectionStatus::Tied => 2,
        SelectionStatus::NoWitness => 3,
    };
    let best = selection.distance.unwrap_or(ABSENT);
    let rival = selection.margin.map_or(ABSENT, |value| best + value);
    [code, best, rival]
}

fn witness_words(output: &mut impl Write, selection: Selection) -> Result<()> {
    for witness in selection.witnesses {
        let [start, end] =
            witness.map_or([ABSENT; 2], |value| [value.tokens.start, value.tokens.end]);
        write_word(output, start)?;
        write_word(output, end)?;
    }
    Ok(())
}

fn write_actions(out: &mut impl Write, actions: &[ActionPoint]) -> Result<()> {
    write_word(out, actions.len() as u32)?;
    for action in actions {
        write_word(out, action.source.tokens.start)?;
        write_word(out, action.source.tokens.end)?;
        write_point(out, &action.point)?;
    }
    Ok(())
}

fn overlaps(a: Span, b: Span) -> bool {
    a.start < b.end && b.start < a.end
}

fn ranked_source(offered: Option<u32>, selected: Selection, wins: bool) -> Result<&'static str> {
    let Some(offered) = offered else {
        if wins {
            return Err("an absent gold candidate was selected".into());
        }
        return Ok("absent");
    };
    let best = selected
        .distance
        .ok_or("offered but no winner or tie was recorded")?;
    if offered < best {
        return Err("recorded best distance exceeded an offered candidate".into());
    }
    if wins {
        if offered != best || selected.status != SelectionStatus::Chosen {
            return Err("chosen gold candidate differs from its ranked distance".into());
        }
        return Ok("won");
    }
    Ok(if offered == best {
        if selected.status == SelectionStatus::Tied {
            "tied_at_best"
        } else {
            "equal_distance_source_lost"
        }
    } else {
        "outscored"
    })
}

fn run_row(
    row: &Row,
    source: &Source,
    learned: &Learned,
    device: &mut impl Write,
    expected: &mut impl Write,
    receipts: &mut impl Write,
    counters: &mut [[u32; 12]; 4],
    inspection: &mut Option<BufWriter<fs::File>>,
) -> Result<()> {
    let protocol = DialogueProtocol::literal_roles_v2(&source.codec)?;
    let encoder = protocol.bind(&source.codec)?;
    let (suffix, tokens) = encoder.encode_user_prefix_with_range(&row.turns[1], true);
    let tokens = tokens.ok_or("frozen reference has no native user tape")?;
    let original_history_len = row.stock.earlier.prompt.len() + row.stock.earlier.ids.len();
    let original = [
        row.stock.earlier.prompt.as_slice(),
        row.stock.earlier.ids.as_slice(),
        suffix.tokens.as_slice(),
    ]
    .concat();
    if original != row.stock.prompt || row.stock.earlier.ids.last() != Some(&source.eos) {
        return Err(format!(
            "{} stock history does not frame the actual user turn",
            row.id
        )
        .into());
    }
    let turn = source.turn(
        &row.stock.prompt,
        tokens.start + original_history_len,
        tokens.end + original_history_len,
    );
    let reader = source
        .model
        .role_action()
        .ok_or("missing replay source reader")?;
    let query = Query::new(&turn, reader.signatures(), &source.roots, &source.codec)?
        .ok_or("held row outside source bounds")?;
    let points = query.scope_candidates();
    let mut triples = Vec::new();
    query.scope_triples(|a, e, r| triples.push([a, e, r]));
    let gold = Scope {
        affirmed: decoded(row.gold_binding.affirmed),
        excluded: decoded(row.gold_binding.excluded),
        referenced: decoded(row.gold_binding.referenced),
    };
    let mut action_groups = Vec::with_capacity(points.len());
    for point in points {
        action_groups.push(query.action_candidates(point.source.bytes)?);
    }
    let supplied_actions = query.action_candidates(gold.referenced)?;
    let gold_take = query
        .surface(gold.affirmed)
        .ok_or("bad gold affirmed span")?
        .eq_ignore_ascii_case(
            query
                .surface(gold.referenced)
                .ok_or("bad gold referenced span")?,
        );
    write_word(device, row.fold as u32)?;
    write_word(device, points.len() as u32)?;
    for point in points {
        write_word(device, point.source.tokens.start)?;
        write_word(device, point.source.tokens.end)?;
        write_point(device, &point.point)?;
    }
    write_word(device, triples.len() as u32)?;
    for triple in &triples {
        for &i in triple {
            write_word(device, i as u32)?;
        }
    }
    for actions in &action_groups {
        write_actions(device, actions)?;
    }
    write_actions(device, &supplied_actions)?;
    for (mode, name) in ARMS.into_iter().enumerate() {
        let result = learned.infer_query(
            &query,
            Controls {
                scope: matches!(mode, ROLE | PENDING).then_some(gold),
                first_role: matches!(mode, SCOPE | PENDING).then_some(row.gold_binding.first_role),
                pending: matches!(mode, SCOPE | ROLE).then_some(row.gold_binding.pending),
            },
        )?;
        for selection in result.selections {
            for word in words(selection) {
                write_word(expected, word)?;
            }
            witness_words(expected, selection)?;
        }
        let learned_actions = [
            result
                .first_role
                .map(role_id)
                .filter(|_| result.selections[1].status == SelectionStatus::Chosen),
            result
                .pending
                .map(pending_id)
                .filter(|_| result.selections[2].status == SelectionStatus::Chosen),
        ];
        for value in learned_actions {
            write_word(expected, value.unwrap_or(ABSENT))?;
        }
        let selected_scope = result.selections[0]
            .witnesses
            .map(|w| w.map(|value| value.bytes));
        let scope_correct = selected_scope
            == [
                Some(gold.affirmed),
                Some(gold.excluded),
                Some(gold.referenced),
            ];
        let scope_take = match (selected_scope[0], selected_scope[2]) {
            (Some(affirmed), Some(referenced)) => Some(
                query
                    .surface(affirmed)
                    .ok_or("invalid learned affirmed span")?
                    .eq_ignore_ascii_case(
                        query
                            .surface(referenced)
                            .ok_or("invalid learned referenced span")?,
                    ),
            ),
            _ => None,
        };
        let role_source =
            result.selections[1].witnesses[0].map(|w| overlaps(w.bytes, decoded(row.role_phrase)));
        let pending_source = result.selections[2].witnesses[0]
            .map(|w| overlaps(w.bytes, decoded(row.pending_phrase)));
        if let Some(output) = inspection.as_mut() {
            let scope_order = if gold_take == (gold.affirmed.start < gold.excluded.start) {
                "referenced_first"
            } else {
                "referenced_later"
            };
            let field_result = match mode {
                SCOPE => {
                    let gold_addresses = [gold.affirmed, gold.excluded, gold.referenced];
                    let gold_triple = triples.iter().position(|indices| {
                        indices.map(|i| points[i].source.bytes) == gold_addresses
                    });
                    let distances = triples
                        .iter()
                        .map(|indices| {
                            indices
                                .iter()
                                .enumerate()
                                .map(|(head, &i)| {
                                    learned
                                        .distance(head, &points[i].point)
                                        .ok_or("missing scope bank")
                                })
                                .sum::<std::result::Result<u32, &str>>()
                        })
                        .collect::<std::result::Result<Vec<_>, _>>()?;
                    let offered = gold_triple.map(|ordinal| distances[ordinal]);
                    let scope_rank = ranked_source(offered, result.selections[0], scope_correct)?;
                    let aliases = gold_triple.map(|gold| {
                        let ordered_point = triples[gold].map(|i| points[i].point);
                        triples
                            .iter()
                            .enumerate()
                            .filter(|(index, alternative)| {
                                *index != gold
                                    && alternative.map(|i| points[i].point) == ordered_point
                            })
                            .count()
                    });
                    let true_rank = offered.map(|score| {
                        1 + distances
                            .iter()
                            .filter(|&&distance| distance < score)
                            .count()
                    });
                    let tie_count = offered.map(|score| {
                        distances
                            .iter()
                            .filter(|&&distance| distance == score)
                            .count()
                    });
                    let nearest_wrong = gold_triple.and_then(|gold| {
                        distances
                            .iter()
                            .enumerate()
                            .filter_map(|(i, &distance)| (i != gold).then_some(distance))
                            .min()
                    });
                    let gap = nearest_wrong
                        .zip(offered)
                        .map(|(wrong, gold)| i64::from(wrong) - i64::from(gold));
                    Some(serde_json::json!({
                        "candidate_count":triples.len(), "source_candidates":usize::from(offered.is_some()),
                        "source_rank":scope_rank,"gold_score":offered,"best_score":result.selections[0].distance,
                        "true_rank":true_rank, "gold_tie_count":tie_count,
                        "nearest_wrong_score":nearest_wrong, "gold_gap":gap,
                        "wrong_feature_aliases":aliases,
                        "observed_polarity":scope_take,
                        "false_take":scope_take==Some(true) && !gold_take,
                    }))
                }
                ROLE | PENDING => {
                    let (axis, head, source_match, raw_span, class) = if mode == ROLE {
                        (
                            0,
                            3,
                            role_source,
                            row.role_phrase,
                            role_id(row.gold_binding.first_role),
                        )
                    } else {
                        (
                            1,
                            5,
                            pending_source,
                            row.pending_phrase,
                            pending_id(row.gold_binding.pending),
                        )
                    };
                    let gold_span = decoded(raw_span);
                    let physical = supplied_actions
                        .iter()
                        .filter(|p| overlaps(p.source.bytes, gold_span))
                        .collect::<Vec<_>>();
                    let aliases: usize = supplied_actions
                        .iter()
                        .filter(|wrong| !overlaps(wrong.source.bytes, gold_span))
                        .map(|wrong| {
                            physical
                                .iter()
                                .filter(|right| {
                                    let a = wrong.source.tokens;
                                    let b = right.source.tokens;
                                    (a.end <= b.start || b.end <= a.start)
                                        && wrong.point == right.point
                                })
                                .count()
                        })
                        .sum();
                    let best_source = physical
                        .iter()
                        .flat_map(|p| {
                            (0..2).filter_map(|class| learned.distance(head + class, &p.point))
                        })
                        .min();
                    let best_gold_class = physical
                        .iter()
                        .filter_map(|p| learned.distance(head + class as usize, &p.point))
                        .min();
                    let selection = result.selections[axis + 1];
                    let class_correct = learned_actions[axis] == Some(class);
                    let source_correct = source_match == Some(true);
                    Some(serde_json::json!({
                        "candidate_count":supplied_actions.len(),"source_candidates":physical.len(),
                        "source_rank":ranked_source(best_source, selection, source_correct)?,
                        "source_and_gold_class_rank":ranked_source(best_gold_class, selection, source_correct && class_correct)?,
                        "gold_score":best_gold_class, "best_score":selection.distance,
                        "wrong_feature_aliases":(!physical.is_empty()).then_some(aliases),
                        "class_correct":class_correct, "source_correct":source_correct,
                        "role_mentions_desired_first":row.role_mentioned_first.map(|r| r==row.gold_binding.first_role)
                    }))
                }
                _ => None,
            };
            if let Some(fields) = field_result {
                serde_json::to_writer(
                    &mut *output,
                    &serde_json::json!({
                        "id":row.id,"cohort":row.cohort,"fold":row.fold,"field":name,
                        "gold_take":gold_take,"scope_mention_order":scope_order,
                        "diagnostic":fields
                    }),
                )?;
                output.write_all(b"\n")?;
            }
        }
        let count = &mut counters[mode];
        count[0] += 1;
        count[1] += u32::from(result.structurally_present);
        count[2] += u32::from(result.fields.is_some());
        count[3] += u32::from(scope_correct);
        count[4] += u32::from(scope_take == Some(gold_take));
        count[5] += u32::from(scope_take == Some(true) && !gold_take);
        count[6] += u32::from(learned_actions[0] == Some(role_id(row.gold_binding.first_role)));
        count[7] += u32::from(learned_actions[1] == Some(pending_id(row.gold_binding.pending)));
        count[8] += u32::from(role_source == Some(true));
        count[9] += u32::from(pending_source == Some(true));
        count[10] += u32::from(
            result
                .selections
                .iter()
                .any(|s| s.status == SelectionStatus::Tied),
        );
        count[11] += u32::from(
            result
                .selections
                .iter()
                .any(|s| s.status == SelectionStatus::NoWitness),
        );
        serde_json::to_writer(
            &mut *receipts,
            &serde_json::json!({
                "id":row.id, "cohort":row.cohort,"fold":row.fold,"arm":name,"native":result,"scope_match":scope_correct,
                "scope_take":scope_take,"gold_take":gold_take,"role_label":learned_actions[0],"pending_label":learned_actions[1],
                "gold_role":role_id(row.gold_binding.first_role),"gold_pending":pending_id(row.gold_binding.pending),
                "role_overlaps_gold_phrase":role_source,"pending_overlaps_gold_phrase":pending_source
            }),
        )?;
        receipts.write_all(b"\n")?;
    }
    Ok(())
}

#[derive(Deserialize)]
struct ManifestRow {
    fold: usize,
    sha256: String,
    reader_sha256: String,
    config_sha256: String,
}

pub fn run(args: &[String]) -> Result<()> {
    let [base, codec, models, reference, output] = args else {
        return Err("replay requires BASELINE_ROOT CODEC MODELS PANEL_REFERENCE OUTPUT".into());
    };
    let folds = pack::frozen_folds()?;
    let bytes = pack::read_artifact(Path::new(base), &folds[FULL])?;
    let source = Source::read(&bytes, Path::new(codec))?;
    drop(bytes);
    let reference = fs::read(reference)?;
    let rows: Vec<Row> = serde_json::from_slice(&reference)?;
    if !matches!(rows.len(), 512 | 128 | 256) {
        return Err("replay requires a registered panel census".into());
    }
    let models = Path::new(models);
    let manifest_bytes = fs::read_to_string(models.join("manifest.jsonl"))?;
    let manifest: Vec<ManifestRow> = manifest_bytes
        .lines()
        .map(serde_json::from_str)
        .collect::<std::result::Result<_, _>>()?;
    if manifest.len() != FULL + 1 {
        return Err("model manifest lacks all nine folds".into());
    }
    let mut fits = Vec::with_capacity(FULL + 1);
    for (fold, entry) in manifest.iter().enumerate() {
        if entry.fold != fold {
            return Err("model manifest has the wrong fold order".into());
        }
        let dir = models.join(format!("fold-{fold}"));
        let bytes = checked_read(&dir.join("ordered-all.d11"), &entry.sha256)?;
        let model = IntegerDiscreteModel::from_bytes(&bytes)?;
        let reader = model.role_action().ok_or("model lacks ACT05 reader")?;
        let binding = model
            .role_action_binding()
            .ok_or("model lacks fit binding")?;
        if reader.to_bytes() != checked_read(&dir.join("ordered-all.reader"), &entry.reader_sha256)?
            || model.tokenizer_sha256() != Some(CODEC_SHA256)
            || model.role_action_sha256() != Some(entry.reader_sha256.as_str())
            || binding.fit_config_sha256 != entry.config_sha256
            || binding.train_sha256 != TEACHER_SHA256
        {
            return Err(format!("fold {fold} lacks the exact declared reader or binding").into());
        }
        fits.push(
            reader
                .bound_instruction()
                .ok_or("artifact is missing learned state")?
                .clone(),
        );
    }
    let output = Path::new(output);
    publish(output, |output| {
        let mut device = new_output(&output.join("queries.bin"))?;
        let mut expected = new_output(&output.join("rust.words"))?;
        let mut details = new_output(&output.join("rust.jsonl"))?;
        write_word(&mut device, TRAIN_SCHEMA)?;
        write_word(&mut device, rows.len() as u32)?;
        let mut counts = [[0; 12]; 4];
        let mut inspection = Some(new_output(&output.join("source-inventory.jsonl"))?);
        for row in &rows {
            let learned = fits
                .get(row.fold)
                .ok_or("reference fold outside frozen split")?;
            run_row(
                row,
                &source,
                learned,
                &mut device,
                &mut expected,
                &mut details,
                &mut counts,
                &mut inspection,
            )?;
        }
        device.flush()?;
        expected.flush()?;
        details.flush()?;
        if let Some(output) = &mut inspection {
            output.flush()?;
        }
        let mut summary = new_output(&output.join("rust.json"))?;
        serde_json::to_writer_pretty(
            &mut summary,
            &serde_json::json!({
                "reference_sha256":sha(&reference),
                "models_manifest_sha256":sha(manifest_bytes.as_bytes()),
                "fields":["enrolled","structural","complete","exact_scope_addresses","correct_scope_polarity","false_take",
                          "correct_first_role","correct_pending","role_source_overlap","pending_source_overlap","tied","no_witness"],
                "arms":ARMS.into_iter().zip(counts).collect::<std::collections::BTreeMap<_,_>>(),
            }),
        )?;
        summary.flush()?;
        Ok(())
    })
}
