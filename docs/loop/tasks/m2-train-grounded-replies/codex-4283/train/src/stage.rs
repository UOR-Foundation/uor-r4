use serde::Serialize;
use serde_json::{json, Value};
use std::collections::BTreeSet;
use uor_r4_integer::{
    discrete_d11::IntegerDiscreteModel,
    role_action::{
        instruction::{
            bound::{Scope, Span},
            learned::{Occurrence, Point, Query},
        },
        Turn,
    },
};
use uor_r4_tokenizer::{
    dialogue::{DialogueEncoder, DialogueProtocol, Message},
    ByteBpeTokenizer,
};

use super::{check, sha, wording, write_jsonl, write_point, write_word, Result};

const PACKET_VERSION: usize = 2;
const MAX_PAIRS: usize = 2048;
const MAX_POINTS: usize = 128;
const MAX_TRIPLES_TOTAL: usize = 1 << 22;
const MAX_BYTE_POSITION: u32 = 4096;
const COORDINATE_LIMIT: i16 = 24;
const FAMILIES: usize = 8;

pub struct Source<'a> {
    model: &'a IntegerDiscreteModel,
    codec: &'a ByteBpeTokenizer,
    encoder: DialogueEncoder<'a>,
    history: Vec<u32>,
    roots: Vec<u32>,
    period: u32,
    other_sentence_ends: [u32; 2],
    eos: u32,
}

impl<'a> Source<'a> {
    pub fn new(
        model: &'a IntegerDiscreteModel,
        codec: &'a ByteBpeTokenizer,
        protocol: DialogueProtocol,
    ) -> Result<Self> {
        let encoder = protocol.bind(codec)?;
        let history = encoder.encode_open_history(&[
            Message {
                role: "user",
                content: wording::FIRST_USER,
            },
            Message {
                role: "assistant",
                content: wording::FIRST_ASSISTANT,
            },
        ]);
        check(history.emitted_turns == 2, "TRAIN history lost a turn")?;
        let punctuation = |text| match codec.encode(text).as_slice() {
            [id] => Ok(*id),
            _ => Err("punctuation is not an exact single token"),
        };
        Ok(Self {
            model,
            codec,
            encoder,
            history: history.tokens,
            roots: model.packed_codebook_roots(),
            period: punctuation(".")?,
            other_sentence_ends: [punctuation("?")?, punctuation("!")?],
            eos: protocol.eos_id,
        })
    }
}

#[derive(Default, Serialize)]
struct Counts {
    pairs: usize,
    rows: usize,
    gold_present: usize,
    rows_without_exact_gold_feature_alias: usize,
    pairs_without_exact_gold_feature_alias: usize,
    rejected_rows: usize,
    points: usize,
    candidates: usize,
    same_polarity_rivals: usize,
    same_surface_rivals: usize,
    equal_point_rivals: usize,
    max_row_points: usize,
    max_row_candidates: usize,
}

impl Counts {
    fn record(&mut self, side: &Side) {
        self.gold_present += 1;
        self.rows_without_exact_gold_feature_alias += usize::from(side.equal_point_rivals == 0);
        self.points += side.point_count;
        self.candidates += side.candidate_count;
        self.same_polarity_rivals += side.same_polarity_rivals;
        self.same_surface_rivals += side.same_surface_rivals.len();
        self.equal_point_rivals += side.equal_point_rivals;
        self.max_row_points = self.max_row_points.max(side.point_count);
        self.max_row_candidates = self.max_row_candidates.max(side.candidate_count);
    }
}

struct Side {
    packet: Vec<u8>,
    geometry: Vec<u8>,
    gold_geometry: Vec<u8>,
    scope: Scope,
    user_start: usize,
    user_end: usize,
    prompt_ids: Vec<u32>,
    gold_occurrences: [Occurrence; 3],
    gold: usize,
    point_count: usize,
    candidate_count: usize,
    exact_neutral_rival: [Occurrence; 3],
    same_surface_rivals: Vec<[Occurrence; 3]>,
    same_polarity_rivals: usize,
    equal_point_rivals: usize,
}

fn ordered(scope: Scope) -> [Span; 3] {
    [scope.affirmed, scope.excluded, scope.referenced]
}

fn framed(span: Span) -> Span {
    // The signed literal role protocol prepends one byte to user content.
    Span {
        start: span.start + 1,
        end: span.end + 1,
    }
}

// Matches the physical pair fitter's fold key. Drop byte offsets and compact
// only unused points. Keep all index distinctions between physical witnesses.
fn device_geometry(points: &[Point], triples: &[[usize; 3]], gold: usize) -> Result<Vec<u8>> {
    let mut compact = vec![None; points.len()];
    let mut active = Vec::new();
    let mut indices = Vec::new();
    for triple in triples {
        for &index in triple {
            let next = *compact[index].get_or_insert_with(|| {
                let count = active.len();
                active.push(&points[index]);
                count
            });
            indices.push(u16::try_from(next)?);
        }
    }
    let mut geometry = Vec::new();
    for count in [active.len(), triples.len(), gold] {
        write_word(&mut geometry, count)?;
    }
    for point in active {
        write_point(&mut geometry, point);
    }
    for index in indices {
        geometry.extend_from_slice(&index.to_le_bytes());
    }
    Ok(geometry)
}

fn stage_side(source: &Source<'_>, row: &wording::Row) -> Result<Side> {
    let reader = source
        .model
        .role_action()
        .ok_or("missing registered role-action reader")?;
    let (suffix, user_range) = source
        .encoder
        .encode_user_prefix_with_range(&row.user, true);
    let user_range = user_range.ok_or("missing framed current user turn")?;
    let user_start = source.history.len() + user_range.start;
    let user_end = source.history.len() + user_range.end;
    let mut prompt = source.history.clone();
    prompt.extend(suffix.tokens);
    let turn = Turn {
        prompt: &prompt,
        user_content: user_start..user_end,
        period: source.period,
        other_sentence_ends: source.other_sentence_ends,
        eos: source.eos,
    };
    let decoded = source.codec.decode_bytes(&prompt[user_start..user_end]);
    check(
        decoded == format!(" {}", row.user).as_bytes(),
        "TRAIN frame fails lossless byte replay",
    )?;
    let query = Query::new(&turn, reader.signatures(), &source.roots, source.codec)?
        .ok_or("TRAIN prompt is outside the native Query token or text bounds")?;
    let candidates = query.scope_candidates();
    check(
        (3..=MAX_POINTS).contains(&candidates.len()),
        "point count outside device ABI bounds",
    )?;

    let gold_spans = ordered(row.gold_binding).map(framed);
    let scope = Scope {
        affirmed: gold_spans[0],
        excluded: gold_spans[1],
        referenced: gold_spans[2],
    };
    let mut point_addrs = BTreeSet::new();
    let mut point_words = Vec::new();
    let mut packet = Vec::new();
    write_word(&mut packet, candidates.len())?;
    for candidate in candidates {
        let bytes = candidate.source.bytes;
        check(
            bytes.start < bytes.end
                && bytes.end <= MAX_BYTE_POSITION
                && point_addrs.insert((bytes.start, bytes.end)),
            "invalid or duplicate candidate byte address",
        )?;
        check(
            candidate
                .point
                .iter()
                .flatten()
                .all(|&word| (-COORDINATE_LIMIT..=COORDINATE_LIMIT).contains(&word)),
            "native candidate coordinate exceeds the device domain",
        )?;
        write_word(&mut packet, bytes.start as usize)?;
        write_word(&mut packet, bytes.end as usize)?;
        write_point(&mut packet, &candidate.point);
        point_words.push(candidate.point);
    }

    let mut triples = Vec::new();
    query.scope_triples(|a, e, r| triples.push([a, e, r]));
    check(triples.len() > 1, "TRAIN prompt has no rival tuple")?;
    let occurrences = |triple: [usize; 3]| triple.map(|index| candidates[index].source);
    let byte_spans = |triple| occurrences(triple).map(|occurrence| occurrence.bytes);
    let mut gold = None;
    let mut seen_triples = BTreeSet::new();
    for (ordinal, &triple) in triples.iter().enumerate() {
        let [a, e, r] = triple;
        check(
            a != e && a != r && e != r && seen_triples.insert(triple),
            "invalid or duplicate physical tuple",
        )?;
        if byte_spans(triple) == gold_spans {
            check(
                gold.replace(ordinal).is_none(),
                "authored gold matched more than one tuple",
            )?;
        }
    }
    let gold = gold.ok_or("authored gold bytes are absent from native tuples")?;
    let gold_occurrences = occurrences(triples[gold]);
    let gold_points = triples[gold].map(|index| point_words[index]);
    let gold_names = gold_spans.map(|span| query.surface(span).unwrap_or(""));
    let expected_take = row.admission == "take";
    check(
        gold_names[0].eq_ignore_ascii_case(gold_names[2]) == expected_take,
        "gold addresses disagree with authored direction",
    )?;

    let mut rival_spans = row.neutral_mentions.map(framed);
    if !expected_take {
        rival_spans.swap(0, 1);
    }
    let expected_neutral = [rival_spans[0], rival_spans[1], gold_spans[2]];
    let mut exact_neutral_rival = None;
    let mut same_surface_rivals = Vec::new();
    let mut same_polarity_rivals = 0;
    let mut equal_point_rivals = 0;
    write_word(&mut packet, triples.len())?;
    for (ordinal, &triple) in triples.iter().enumerate() {
        for index in triple {
            write_word(&mut packet, index)?;
        }
        if ordinal == gold {
            continue;
        }
        let spans = byte_spans(triple);
        let names = spans.map(|span| query.surface(span).unwrap_or(""));
        if spans == expected_neutral {
            exact_neutral_rival = Some(occurrences(triple));
        }
        if names
            .iter()
            .zip(gold_names)
            .all(|(x, y)| x.eq_ignore_ascii_case(y))
        {
            same_surface_rivals.push(occurrences(triple));
        }
        same_polarity_rivals +=
            usize::from(names[0].eq_ignore_ascii_case(names[2]) == expected_take);
        equal_point_rivals += usize::from(triple.map(|index| point_words[index]) == gold_points);
    }
    let exact_neutral_rival = exact_neutral_rival.ok_or("authored lookalike tuple is absent")?;
    let mut geometry = Vec::new();
    for point in &gold_points {
        write_point(&mut geometry, point);
    }
    write_word(&mut packet, gold)?;
    let point_count = candidates.len();
    Ok(Side {
        packet,
        geometry: device_geometry(&point_words, &triples, gold)?,
        gold_geometry: geometry,
        scope,
        user_start,
        user_end,
        prompt_ids: prompt,
        gold_occurrences,
        gold,
        point_count,
        candidate_count: triples.len(),
        exact_neutral_rival,
        same_surface_rivals,
        same_polarity_rivals,
        equal_point_rivals,
    })
}

#[derive(Default)]
struct Family {
    counts: Counts,
    pair_keys: BTreeSet<String>,
    gold_keys: BTreeSet<String>,
    gold_row_keys: BTreeSet<String>,
}

impl Family {
    fn receipt(&self) -> Value {
        json!({
            "counts": self.counts,
            "unique_native_pair_geometries": self.pair_keys.len(),
            "unique_gold_pair_geometries": self.gold_keys.len(),
            "unique_gold_row_geometries": self.gold_row_keys.len(),
        })
    }
}

fn pair_digest(first: &[u8], second: &[u8]) -> String {
    sha(&[first, second].concat())
}

pub struct Output {
    pub packet: Vec<u8>,
    pub annotations: Vec<u8>,
    pub census: Value,
    pub complete: bool,
}

pub fn derive(source: &Source<'_>, pairs: &[wording::Pair]) -> Result<Output> {
    check(
        !pairs.is_empty() && pairs.len() <= MAX_PAIRS,
        "TRAIN pair count outside device limits",
    )?;
    let mut totals = Family::default();
    let mut families: [Family; FAMILIES] = std::array::from_fn(|_| Family::default());
    let mut packet = Vec::new();
    let mut annotations = Vec::new();
    write_word(&mut packet, PACKET_VERSION)?;
    write_word(&mut packet, pairs.len())?;
    for pair in pairs {
        let family = &mut families[pair.family];
        family.counts.pairs += 1;
        totals.counts.pairs += 1;
        write_word(&mut packet, pair.family)?;
        let sides = pair.sides.each_ref().map(|row| stage_side(source, row));
        let keys = match &sides {
            [Ok(first), Ok(second)] => {
                let key = pair_digest(&first.geometry, &second.geometry);
                let gold_key = pair_digest(&first.gold_geometry, &second.gold_geometry);
                family.pair_keys.insert(key.clone());
                family.gold_keys.insert(gold_key.clone());
                totals.pair_keys.insert(key.clone());
                totals.gold_keys.insert(gold_key.clone());
                let distinguishable =
                    usize::from(first.equal_point_rivals == 0 && second.equal_point_rivals == 0);
                family.counts.pairs_without_exact_gold_feature_alias += distinguishable;
                totals.counts.pairs_without_exact_gold_feature_alias += distinguishable;
                Some((key, gold_key))
            }
            _ => None,
        };
        for (index, (row, staged)) in pair.sides.iter().zip(sides).enumerate() {
            family.counts.rows += 1;
            totals.counts.rows += 1;
            let mut annotation = json!({
                "schema": "uor-r4.governing-source-train-annotation/1",
                "id": row.id,
                "pair": row.pair,
                "family": row.family_id,
                "family_name": row.family,
                "construction": row.construction,
                "admission": row.admission,
                "side": index,
                "gold_binding": row.gold_binding,
            });
            match staged {
                Ok(side) => {
                    family.counts.record(&side);
                    totals.counts.record(&side);
                    let gold_key = sha(&side.gold_geometry);
                    family.gold_row_keys.insert(gold_key.clone());
                    totals.gold_row_keys.insert(gold_key.clone());
                    annotation["status"] = "staged".into();
                    annotation["scope"] = json!(side.scope);
                    annotation["gold_candidate"] = side.gold.into();
                    annotation["gold_occurrences"] = json!(side.gold_occurrences);
                    annotation["user_start"] = side.user_start.into();
                    annotation["user_end"] = side.user_end.into();
                    annotation["prompt_ids"] = json!(side.prompt_ids);
                    annotation["point_count"] = side.point_count.into();
                    annotation["candidate_count"] = side.candidate_count.into();
                    annotation["same_polarity_rivals"] = side.same_polarity_rivals.into();
                    annotation["same_surface_rivals"] = json!(side.same_surface_rivals);
                    annotation["exact_neutral_rival"] = json!(side.exact_neutral_rival);
                    annotation["equal_point_rivals"] = side.equal_point_rivals.into();
                    annotation["gold_row_geometry_sha256"] = gold_key.into();
                    if let Some((pair_key, gold_key)) = &keys {
                        annotation["pair_geometry_sha256"] = pair_key.clone().into();
                        annotation["gold_pair_geometry_sha256"] = gold_key.clone().into();
                    }
                    packet.extend(side.packet);
                }
                Err(error) => {
                    family.counts.rejected_rows += 1;
                    totals.counts.rejected_rows += 1;
                    annotation["status"] = "rejected_by_stage".into();
                    annotation["reason"] = error.to_string().into();
                }
            }
            write_jsonl(&mut annotations, &annotation)?;
        }
    }

    let complete = totals.counts.rejected_rows == 0
        && families
            .iter()
            .all(|family| family.counts.pairs == wording::PAIRS_PER_FAMILY)
        && totals.counts.candidates <= MAX_TRIPLES_TOTAL
        && totals.pair_keys.len() > 64;
    let folds = (0..=FAMILIES)
        .map(|excluded| {
            let unique: BTreeSet<_> = families
                .iter()
                .enumerate()
                .filter(|(i, _)| *i != excluded)
                .flat_map(|(_, family)| family.pair_keys.iter())
                .collect();
            json!({"fold": excluded, "unique_native_pair_geometries": unique.len()})
        })
        .collect::<Vec<_>>();
    let per_family = families.iter().map(Family::receipt).collect::<Vec<_>>();
    let census = json!({
        "schema": "uor-r4.governing-source-train/1",
        "packet_version": PACKET_VERSION,
        "packet_sha256": complete.then(|| sha(&packet)),
        "complete": complete,
        "pair_order": "family then cell ascending, TAKE then DEFER",
        "geometry": "device compaction based on first referenced point, all tuples and gold ordinal retained, physical byte offsets excluded",
        "distinguishability": "no distinct-address rival with the exact ordered 3 x 96 integer words of gold",
        "family_ids": (0..FAMILIES).collect::<Vec<_>>(),
        "per_family": per_family,
        "folds": folds,
        "total": totals.receipt(),
    });
    Ok(Output {
        packet,
        annotations,
        census,
        complete,
    })
}
