//! Coordinate support in the frozen scope-margin inputs.
#![forbid(unsafe_code)]

mod native;
mod support;

use std::{
    collections::{HashMap, HashSet},
    fs,
    path::Path,
};

use native::{sha, Packet, Scope};
use serde::{de::DeserializeOwned, Deserialize};
use serde_json::{json, Value};
use support::{signature, Coordinates, Coverage, Support, Triple};
use uor_r4_integer::{
    discrete_d11::IntegerDiscreteModel,
    role_action::{
        instruction::{
            bound::Span,
            learned::{Learned, Query},
        },
        Reader, Turn,
    },
};
use uor_r4_tokenizer::{dialogue::DialogueProtocol, ByteBpeTokenizer};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

const FAMILIES: [&str; 8] = [
    "binding-desk",
    "catalog-slip",
    "dispatch-draft",
    "gallery-proof",
    "index-entry",
    "notes-copy",
    "office-card",
    "register-proof",
];
const POOLED: usize = FAMILIES.len();
const CODEC_SHA: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const ANNOTATION_SHA: &str = "8ad99096a84bccc53375df7ba50468a0d56c47f08eeb61ebb319ecfd06df49e3";
const TRAIN_SHA: &str = "5c839432291d5c23466221d70f0bc758fe05a424f56ff352dfaa4aae88b4f2c2";

#[derive(Deserialize)]
struct Annotation {
    id: String,
    family: usize,
    pair: String,
    admission: String,
    scope: Scope,
    gold_candidate: usize,
    candidate_count: usize,
}

fn lines<T: DeserializeOwned>(path: &Path) -> Result<Vec<T>> {
    fs::read_to_string(path)?
        .lines()
        .map(|line| serde_json::from_str(line).map_err(Into::into))
        .collect()
}

fn train(
    path: &Path,
    objectives: &Path,
    keys: &mut Coordinates,
) -> Result<([Support; POOLED + 1], HashMap<String, usize>)> {
    let bytes = fs::read(path.join("scope-pairs.bin"))?;
    let annot_path = path.join("annotations.jsonl");
    if sha(&bytes) != TRAIN_SHA || sha(&fs::read(&annot_path)?) != ANNOTATION_SHA {
        return Err("unexpected signed TRAIN packet or annotations".into());
    }
    let mut annotations = lines::<Annotation>(&annot_path)?.into_iter();
    let mut packet = Packet::new(&bytes);
    if packet.count()? != 2 || packet.count()? != 2048 {
        return Err("unexpected signed TRAIN packet schema or pair count".into());
    }
    let mut support: [Support; POOLED + 1] = Default::default();
    let mut ids = HashMap::new();
    let mut candidates = 0;
    let mut pairs = HashSet::new();
    for _ in 0..2048 {
        let family = packet.count()?;
        if family >= POOLED {
            return Err("TRAIN family outside registered folds".into());
        }
        let mut pair_id = String::new();
        let mut pair = Vec::new();
        for expected in ["take", "defer"] {
            let ann = annotations.next().ok_or("TRAIN annotation absent")?;
            if ann.family != family
                || ann.admission != expected
                || ids.insert(ann.id, family).is_some()
            {
                return Err("TRAIN annotation family, admission or ID differs".into());
            }
            if expected == "take" {
                pair_id.clone_from(&ann.pair);
                if !pairs.insert(ann.pair) {
                    return Err("repeated TRAIN pair ID".into());
                }
            } else if ann.pair != pair_id {
                return Err("opposed endpoints have different TRAIN pair IDs".into());
            }
            let mut spans = Vec::new();
            let mut points = Vec::new();
            for _ in 0..packet.count()? {
                let span = packet.span()?;
                if spans.contains(&span) {
                    return Err("repeated TRAIN occurrence bytes".into());
                }
                spans.push(span);
                points.push(keys.intern(packet.point()?));
            }
            let mut tuples = Vec::new();
            for _ in 0..packet.count()? {
                tuples.push([packet.count()?, packet.count()?, packet.count()?]);
            }
            let gold = packet.count()?;
            let comparison = signature(&points, &tuples, gold)?;
            let exact_addresses = ann.scope.addresses(0);
            if ann.gold_candidate != gold
                || ann.candidate_count != tuples.len()
                || tuples[gold].map(|index| spans[index]) != exact_addresses
                || tuples
                    .iter()
                    .filter(|triple| triple.map(|i| spans[i]) == exact_addresses)
                    .count()
                    != 1
            {
                return Err(
                    "TRAIN gold ordinal does not resolve to the annotated addresses".into(),
                );
            }
            candidates += tuples.len();
            pair.push(comparison);
        }
        let [a, b] = pair.try_into().map_err(|_| "incomplete TRAIN pair")?;
        let pair = [a, b];
        for (fold, view) in support.iter_mut().enumerate() {
            if fold != family {
                view.observe(&pair[0]);
                view.observe(&pair[1]);
                view.pairs.insert(pair.clone());
            }
        }
    }
    packet.end()?;
    if annotations.next().is_some() || candidates != 179_712 {
        return Err("unexpected TRAIN source or proposal census".into());
    }
    let objective = lines::<Value>(objectives)?;
    if objective.len() != support.len() {
        return Err("unexpected physical TRAIN fold count".into());
    }
    for (fold, (view, receipt)) in support.iter().zip(objective).enumerate() {
        let rows = if fold == POOLED { 4096 } else { 3584 };
        if view.rows != rows
            || receipt["fold"] != fold
            || receipt["pairs"] != rows / 2
            || receipt["unique_pair_signatures"] != view.pairs.len()
        {
            return Err(format!("TRAIN fold {fold} differs from physical fit census").into());
        }
    }
    Ok((support, ids))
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
struct Held {
    id: String,
    cohort: String,
    family: String,
    fold: usize,
    admission: String,
    turns: [String; 2],
    stock: Stock,
    gold_binding: Scope,
}

#[derive(Deserialize)]
struct Occurrence {
    bytes: Span,
    tokens: Span,
}

#[derive(Deserialize)]
struct Selection {
    status: String,
    distance: Option<u32>,
    witnesses: [Option<Occurrence>; 3],
}

#[derive(Deserialize)]
struct Inquiry {
    selections: [Selection; 3],
}

#[derive(Deserialize)]
struct Rank {
    id: String,
    cohort: String,
    fold: usize,
    arm: String,
    native: Inquiry,
    scope_match: bool,
    scope_take: Option<bool>,
    gold_take: bool,
}

#[derive(Deserialize)]
struct ScopeReceipt {
    id: String,
    fold: usize,
    field: String,
    diagnostic: Diagnostic,
}

#[derive(Deserialize)]
struct Diagnostic {
    candidate_count: usize,
    source_candidates: usize,
    gold_score: u32,
    wrong_feature_aliases: usize,
}

struct Source {
    codec: ByteBpeTokenizer,
    model: IntegerDiscreteModel,
    roots: Vec<u32>,
    protocol: DialogueProtocol,
    period: u32,
    other_sentence_ends: [u32; 2],
    baseline: Vec<Learned>,
}

impl Source {
    fn load(path: &Path, codec: &Path) -> Result<Self> {
        let bytes = fs::read(codec)?;
        if sha(&bytes) != CODEC_SHA {
            return Err("tokenizer is not the signed codec".into());
        }
        let codec = ByteBpeTokenizer::from_tokenizer_json_bytes(&bytes)
            .ok_or("invalid signed tokenizer")?;
        let model =
            IntegerDiscreteModel::from_bytes(&fs::read(path.join("fold-8/ordered-all.d11"))?)?;
        if model.tokenizer_sha256() != Some(CODEC_SHA) {
            return Err("artifact and signed codec do not bind".into());
        }
        let roots = model.packed_codebook_roots();
        let protocol = DialogueProtocol::literal_roles_v2(&codec)?;
        let punct = |text| -> Result<u32> {
            match codec.encode(text).as_slice() {
                [id] => Ok(*id),
                _ => Err("native punctuation does not encode to one token".into()),
            }
        };
        let period = punct(".")?;
        let other_sentence_ends = [punct("?")?, punct("!")?];
        let baseline = (0..=POOLED)
            .map(|fold| -> Result<Learned> {
                let reader_path = path.join(format!("fold-{fold}/ordered-all.reader"));
                let bytes = fs::read(reader_path)?;
                let reader = Reader::from_bytes(&bytes)?;
                Ok(reader
                    .bound_instruction()
                    .ok_or("fold lacks scope heads")?
                    .clone())
            })
            .collect::<Result<_>>()?;
        Ok(Self {
            codec,
            model,
            roots,
            protocol,
            period,
            other_sentence_ends,
            baseline,
        })
    }

    fn query<'a>(&'a self, row: &'a Held) -> Result<Query<'a>> {
        let encoder = self.protocol.bind(&self.codec)?;
        let (suffix, range) = encoder.encode_user_prefix_with_range(&row.turns[1], true);
        let range = range.ok_or("held reference lacks original user range")?;
        let earlier = &row.stock.earlier;
        let before = earlier.prompt.len() + earlier.ids.len();
        let prompt = [&earlier.prompt[..], &earlier.ids[..], &suffix.tokens[..]].concat();
        if prompt != row.stock.prompt || earlier.ids.last() != Some(&self.protocol.eos_id) {
            return Err("held user tape does not reproduce the frozen stock conversation".into());
        }
        let turn = Turn {
            prompt: &row.stock.prompt,
            user_content: before + range.start..before + range.end,
            period: self.period,
            other_sentence_ends: self.other_sentence_ends,
            eos: self.protocol.eos_id,
        };
        let reader = self
            .model
            .role_action()
            .ok_or("source D11 lacks its reader")?;
        Query::new(&turn, reader.signatures(), &self.roots, &self.codec)?
            .ok_or_else(|| "held row outside the native query bounds".into())
    }

    fn distances(&self, fold: usize, query: &Query, tuple: Triple) -> Result<[u32; 3]> {
        let mut result = [0; 3];
        for (head, index) in tuple.into_iter().enumerate() {
            result[head] = self.baseline[fold]
                .distance(head, &query.scope_candidates()[index].point)
                .ok_or("baseline scope bank absent")?;
        }
        Ok(result)
    }
}

#[derive(Default)]
struct PanelCoverage {
    gold: Coverage,
    wrong_positive_gold: Coverage,
    wrong_positive_selected: Coverage,
    false_take: usize,
    wrong_address_positive: usize,
    exact_train_comparisons: usize,
    signatures: HashMap<support::Signature, usize>,
    candidates: usize,
    coordinate_alias_rivals: usize,
}

impl PanelCoverage {
    fn report(&self) -> Value {
        json!({
            "gold": self.gold.report(),
            "wrong_positive_gold_geometry": self.wrong_positive_gold.report(),
            "wrong_positive_selected_geometry": self.wrong_positive_selected.report(),
            "wrong_positives_by_type": {
                "take_instead_of_defer": self.false_take,
                "take_with_wrong_ordered_address": self.wrong_address_positive
            },
            "exact_comparisons_seen_in_train": self.exact_train_comparisons,
            "distinct_comparisons": self.signatures.len(),
            "rows_in_repeated_comparisons": self.signatures.values().filter(|&&n| n > 1).sum::<usize>(),
            "largest_comparison_multiplicity": self.signatures.values().copied().max(),
            "proposals_cross_checked": self.candidates,
            "wrong_address_rivals_equal_to_gold_coordinates": self.coordinate_alias_rivals
        })
    }
}

fn scope_rank<'a>(
    query: &Query,
    row: &Held,
    rank: &'a Rank,
    tuples: &[Triple],
    gold: Triple,
) -> Result<(Option<Triple>, &'a Selection)> {
    let selection = &rank.native.selections[0];
    let points = query.scope_candidates();
    let chosen = if selection.status == "chosen" {
        let mut selected = None;
        for &triple in tuples {
            let matches = triple.iter().zip(&selection.witnesses).all(|(&index, w)| {
                w.as_ref().is_some_and(|w| {
                    let source = points[index].source;
                    w.bytes == source.bytes
                        && w.tokens.start == source.tokens.start
                        && w.tokens.end == source.tokens.end
                })
            });
            if matches && selected.replace(triple).is_some() {
                return Err("repeated exact selected scope".into());
            }
        }
        Some(selected.ok_or("physical selected witnesses did not resolve to one proposal")?)
    } else {
        if selection.status != "tied" || selection.witnesses.iter().any(Option::is_some) {
            return Err("physical scope receipt lacks a tie or selected witnesses".into());
        }
        None
    };
    let take = |tuple: Triple| -> Result<bool> {
        let surface = |i: usize| {
            query
                .surface(points[i].source.bytes)
                .ok_or("invalid scope span")
        };
        Ok(surface(tuple[0])?.eq_ignore_ascii_case(surface(tuple[2])?))
    };
    if rank.gold_take != take(gold)?
        || rank.gold_take != (row.admission == "take")
        || rank.scope_take != chosen.map(take).transpose()?
        || rank.scope_match != (chosen == Some(gold))
    {
        return Err("baseline exact source or polarity differs from frozen selection".into());
    }
    Ok((chosen, selection))
}

fn inspect(
    study: &Path,
    name: &str,
    size: usize,
    source: &Source,
    train: &[Support; POOLED + 1],
    train_ids: &HashMap<String, usize>,
    keys: &mut Coordinates,
) -> Result<Value> {
    let reference = fs::read(study.join(format!("panel-v2/{name}/reference.json")))?;
    let held: Vec<Held> = serde_json::from_slice(&reference)?;
    let export = study.join(format!("physical-v1/export-baseline-{name}/export"));
    let physical = study.join(format!("physical-v1/rank-baseline-{name}"));
    let mut ranks = lines::<Rank>(&export.join("rust.jsonl"))?
        .into_iter()
        .filter(|r| r.arm == "scope");
    let mut scope = lines::<ScopeReceipt>(&export.join("source-inventory.jsonl"))?
        .into_iter()
        .filter(|r| r.field == "scope");
    let receipt: Value = serde_json::from_slice(&fs::read(physical.join("receipt.json"))?)?;
    let rank_words = fs::read(physical.join("device.words"))?;
    let query_bytes = fs::read(export.join("queries.bin"))?;
    let mut packet = Packet::new(&query_bytes);
    if held.len() != size
        || packet.count()? != 1
        || packet.count()? != size
        || receipt["cases"] != size
        || receipt["different_words"] != 0
        || receipt["compared_words"] != size * 4 * 29
        || receipt["words_sha256"] != sha(&rank_words)
        || rank_words != fs::read(export.join("rust.words"))?
    {
        return Err("physical exporter or native scope census differs".into());
    }
    let mut panel = PanelCoverage::default();
    let mut ids = HashSet::new();
    let mut fold_rows = [0; POOLED + 1];
    let mut id_overlap = 0;
    for row in &held {
        let rank = ranks.next().ok_or("baseline rank receipt missing row")?;
        let scope = scope.next().ok_or("baseline scope inventory missing row")?;
        let expected_cohort = if name == "dev" { "train" } else { name };
        if row.cohort != expected_cohort
            || row.id != rank.id
            || row.id != scope.id
            || row.fold != rank.fold
            || row.fold != scope.fold
            || row.cohort != rank.cohort
            || row.fold > POOLED
            || !ids.insert(&row.id)
            || packet.count()? != row.fold
            || (name == "dev" && FAMILIES.get(row.fold) != Some(&row.family.as_str()))
            || (name != "dev" && row.fold != POOLED)
        {
            return Err(format!("different ID, cohort or frozen fold for {}", row.id).into());
        }
        fold_rows[row.fold] += 1;
        if let Some(&family) = train_ids.get(&row.id) {
            if family != row.fold {
                return Err("held row overlaps a sampled TRAIN row".into());
            }
            id_overlap += 1;
        }
        let query = source.query(row)?;
        let points = query.scope_candidates();
        if packet.count()? != points.len() {
            return Err("held candidate point count differs from physical exporter".into());
        }
        for p in points {
            let span = packet.span()?;
            if span.start != p.source.tokens.start
                || span.end != p.source.tokens.end
                || packet.point()? != p.point
            {
                return Err("held native occurrence differs from physical exporter".into());
            }
        }
        let mut tuples = Vec::new();
        query.scope_triples(|a, e, r| tuples.push([a, e, r]));
        if packet.count()? != tuples.len() || scope.diagnostic.candidate_count != tuples.len() {
            return Err("held proposer count differs from physical exporter".into());
        }
        for &tuple in &tuples {
            if tuple != [packet.count()?, packet.count()?, packet.count()?] {
                return Err("held ordered candidate tuple differs from physical exporter".into());
            }
        }
        for _ in 0..=points.len() {
            packet.action_group()?;
        }
        let addresses = row.gold_binding.addresses(1);
        let mut exact = tuples
            .iter()
            .enumerate()
            .filter(|(_, t)| t.map(|i| points[i].source.bytes) == addresses);
        let (gold_ordinal, &gold_tuple) = exact.next().ok_or("original held gold absent")?;
        if exact.next().is_some() || scope.diagnostic.source_candidates != 1 {
            return Err("held gold address is not unique in physical proposals".into());
        }
        let point_ids: Vec<_> = points.iter().map(|p| keys.intern(p.point)).collect();
        let gold = gold_tuple.map(|i| point_ids[i]);
        let aliases = tuples
            .iter()
            .filter(|&&tuple| tuple != gold_tuple && tuple.map(|i| point_ids[i]) == gold)
            .count();
        let comparison = signature(&point_ids, &tuples, gold_ordinal)?;
        let gold_distance = source.distances(row.fold, &query, gold_tuple)?;
        let fit = &train[row.fold];
        if gold_distance.iter().sum::<u32>() != scope.diagnostic.gold_score
            || aliases != scope.diagnostic.wrong_feature_aliases
        {
            return Err(
                "gold head distances or coordinate aliases disagree with physical export input"
                    .into(),
            );
        }
        panel.candidates += tuples.len();
        panel.coordinate_alias_rivals += aliases;
        panel.gold.observe(gold, gold_distance, fit, keys)?;
        panel.exact_train_comparisons += usize::from(fit.comparisons.contains(&comparison));
        *panel.signatures.entry(comparison).or_default() += 1;

        let (chosen, selection) = scope_rank(&query, row, &rank, &tuples, gold_tuple)?;
        if let Some(selected) = chosen {
            let distance = source.distances(row.fold, &query, selected)?;
            if selection.distance != Some(distance.iter().sum()) {
                return Err("selected head distances disagree with physical rank words".into());
            }
            if rank.scope_take == Some(true) && (!rank.scope_match || !rank.gold_take) {
                panel.false_take += usize::from(!rank.gold_take);
                panel.wrong_address_positive += usize::from(rank.gold_take);
                panel
                    .wrong_positive_gold
                    .observe(gold, gold_distance, fit, keys)?;
                panel.wrong_positive_selected.observe(
                    selected.map(|i| point_ids[i]),
                    distance,
                    fit,
                    keys,
                )?;
            }
        }
    }
    packet.end()?;
    let expected = if name == "dev" {
        [64, 64, 64, 64, 64, 64, 64, 64, 0]
    } else {
        [0, 0, 0, 0, 0, 0, 0, 0, size]
    };
    if ranks.next().is_some() || scope.next().is_some() || fold_rows != expected {
        return Err("held receipts or inclusion do not match the registered cohort".into());
    }
    Ok(json!({
        "reference_sha256": sha(&reference),
        "physical_words_sha256": sha(&rank_words),
        "query_packet_sha256": sha(&query_bytes),
        "fold_rows": fold_rows,
        "ids_in_excluded_train_family": id_overlap,
        "coverage": panel.report()
    }))
}

fn run() -> Result<Value> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let [study, baseline, codec] = args.as_slice() else {
        return Err("scope-coverage STUDY_ROOT BASELINE_MODELS SIGNED_CODEC".into());
    };
    let study = Path::new(study);
    let source = Source::load(Path::new(baseline), Path::new(codec))?;
    let mut keys = Coordinates::default();
    let (train, ids) = train(
        &study.join("train"),
        &study.join("device-fit-v1/primary.jsonl"),
        &mut keys,
    )?;
    let mut panels = serde_json::Map::new();
    for (name, size) in [("dev", 512), ("natural", 128), ("fresh", 256)] {
        let measured = inspect(study, name, size, &source, &train, &ids, &mut keys)?;
        panels.insert(name.to_owned(), measured);
    }
    Ok(json!({
        "schema": 1,
        "head_order": ["affirmed", "excluded", "referenced"],
        "train_packet_sha256": TRAIN_SHA,
        "annotations_sha256": ANNOTATION_SHA,
        "train_by_fold": train.each_ref().map(Support::counts),
        "held": panels
    }))
}

fn main() {
    match run() {
        Ok(report) => println!(
            "{}",
            serde_json::to_string_pretty(&report).expect("serializable coverage")
        ),
        Err(error) => {
            eprintln!("scope-coverage: {error}");
            std::process::exit(1);
        }
    }
}
