use crate::{checked_read, ensure, packet, sha, write_new, Result};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};
use uor_r4_integer::{
    discrete_d11::IntegerDiscreteModel,
    role_action::{
        instruction::{
            bound::Span,
            learned::{Occurrence, Query},
        },
        Turn,
    },
};
use uor_r4_tokenizer::{
    dialogue::{DialogueEncoder, DialogueProtocol},
    ByteBpeTokenizer,
};

const ARTIFACT: &str = "06a7d1f197870a193699b75dd58ce6269455da3047da87f032de1d45600ccfa2";
const CODEC: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const RESERVE: &str = "9229e98dc330b73eca6e6564c627c8149664ed3c87de913b127a8a5cd077b634";
const PAIRS: usize = 128;
const PAIRS_PER_FAMILY: usize = 32;
const MAX_POINTS: usize = 128;
const MAX_TRIPLES_PER_SIDE: usize = 1 << 18;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
struct Address {
    bytes: Span,
    tokens: Span,
}

impl From<Occurrence> for Address {
    fn from(source: Occurrence) -> Self {
        Self {
            bytes: source.bytes,
            tokens: Span {
                start: source.tokens.start,
                end: source.tokens.end,
            },
        }
    }
}

#[derive(Deserialize)]
struct Gold {
    affirmed: Span,
    excluded: Span,
    referenced: Span,
}

#[derive(Deserialize)]
struct History {
    prompt: Vec<u32>,
    ids: Vec<u32>,
    stop: String,
}

#[derive(Deserialize)]
struct Governor {
    tokens: [u32; 2],
    native_noun: Span,
}

impl Governor {
    fn gap(&self, noun: Span) -> Result<u32> {
        let [start, end] = self.tokens;
        ensure(
            self.native_noun == noun && start < end,
            "governor noun address disagrees with gold",
        )?;
        if end <= noun.start {
            Ok(noun.start - end)
        } else {
            start
                .checked_sub(noun.end)
                .ok_or_else(|| "governor overlaps candidate tokens".into())
        }
    }
}

#[derive(Deserialize)]
struct Governors {
    referent: Governor,
    rival: Governor,
}

#[derive(Deserialize)]
struct Row {
    id: String,
    family: String,
    admission_pair: String,
    admission: String,
    first_prompt: Vec<u32>,
    second_suffix: Vec<u32>,
    turns: [String; 2],
    structural_history: History,
    structural_prompt_sha256: String,
    native_scope: [Address; 3],
    gold_binding: Gold,
    governors: Governors,
}

struct Source<'a> {
    model: &'a IntegerDiscreteModel,
    codec: &'a ByteBpeTokenizer,
    encoder: DialogueEncoder<'a>,
    protocol: DialogueProtocol,
    roots: Vec<u32>,
    period: u32,
    other_sentence_ends: [u32; 2],
}

impl<'a> Source<'a> {
    fn new(model: &'a IntegerDiscreteModel, codec: &'a ByteBpeTokenizer) -> Result<Self> {
        let protocol = DialogueProtocol::literal_roles_v2(codec)?;
        let single = |text| match codec.encode(text).as_slice() {
            [id] => Ok(*id),
            _ => Err("sentence marker is not a single BPE token"),
        };
        Ok(Self {
            model,
            codec,
            encoder: protocol.bind(codec)?,
            protocol,
            roots: model.packed_codebook_roots(),
            period: single(".")?,
            other_sentence_ends: [single("?")?, single("!")?],
        })
    }

    fn point_packet(&self, row: &Row, output: &mut Vec<u8>) -> Result<serde_json::Value> {
        let mut first = vec![self.protocol.bos_id];
        first.extend(self.encoder.encode_user_prefix(&row.turns[0], false).tokens);
        let history = &row.structural_history;
        let eos = self.protocol.eos_id;
        ensure(
            first == history.prompt
                && first == row.first_prompt
                && history.stop == "eos"
                && history.ids.len() > 1
                && history.ids.last() == Some(&eos)
                && !history.ids[..history.ids.len() - 1].contains(&eos),
            "authenticated first-turn history changed",
        )?;
        let (suffix, user_range) = self
            .encoder
            .encode_user_prefix_with_range(&row.turns[1], true);
        let user_range = user_range.ok_or("missing reserved current user turn")?;
        ensure(
            suffix.tokens == row.second_suffix,
            "registered second-turn IDs changed",
        )?;
        let preface = first.len() + history.ids.len();
        let user_content = preface + user_range.start..preface + user_range.end;
        let prompt = [&first[..], &history.ids, &suffix.tokens].concat();
        let prompt_bytes: Vec<_> = prompt.iter().flat_map(|id| id.to_le_bytes()).collect();
        ensure(
            sha(&prompt_bytes) == row.structural_prompt_sha256
                && self.codec.decode_bytes(&prompt[user_content.clone()])
                    == format!(" {}", row.turns[1]).as_bytes(),
            "registered source tape was not reproduced exactly",
        )?;
        let turn = Turn {
            prompt: &prompt,
            user_content,
            period: self.period,
            other_sentence_ends: self.other_sentence_ends,
            eos,
        };
        let reader = self
            .model
            .role_action()
            .ok_or("missing native reader signatures")?;
        let query = Query::new(&turn, reader.signatures(), &self.roots, self.codec)?
            .ok_or("reserve exceeds the native Query domain")?;

        let raw = [
            row.gold_binding.affirmed,
            row.gold_binding.excluded,
            row.gold_binding.referenced,
        ];
        let framed = raw.map(|span| Span {
            start: span.start + 1,
            end: span.end + 1,
        });
        ensure(
            framed == row.native_scope.map(|span| span.bytes),
            "native scope did not reproduce the independently registered bytes",
        )?;
        let points = query.scope_candidates();
        ensure(
            (3..=MAX_POINTS).contains(&points.len()),
            "reserve point count exceeds V2",
        )?;
        let addresses: Vec<_> = points
            .iter()
            .map(|point| Address::from(point.source))
            .collect();
        let mut seen_addresses = BTreeSet::new();
        packet::word(output, points.len())?;
        for point in points {
            let Span { start, end } = point.source.bytes;
            ensure(
                start < end
                    && end <= 4096
                    && seen_addresses.insert((start, end))
                    && point
                        .point
                        .iter()
                        .flatten()
                        .all(|word| (-24..=24).contains(word)),
                "invalid reserve point address or coordinate",
            )?;
            packet::word(output, start as usize)?;
            packet::word(output, end as usize)?;
            for word in point.point.iter().flatten() {
                output.extend_from_slice(&word.to_le_bytes());
            }
        }
        let mut triples = Vec::new();
        query.scope_triples(|a, e, r| triples.push([a, e, r]));
        ensure(
            (2..=MAX_TRIPLES_PER_SIDE).contains(&triples.len()),
            "reserve tuple count exceeds V2",
        )?;
        packet::word(output, triples.len())?;
        let mut seen_triples = BTreeSet::new();
        let mut gold = None;
        let mut exchange = None;
        let [a, e, r] = row.native_scope;
        for (ordinal, &triple) in triples.iter().enumerate() {
            let [a_ix, e_ix, r_ix] = triple;
            ensure(
                a_ix != e_ix && a_ix != r_ix && e_ix != r_ix && seen_triples.insert(triple),
                "invalid or duplicate reserve tuple",
            )?;
            for index in triple {
                packet::word(output, index)?;
            }
            let scopes = triple.map(|index| addresses[index]);
            if scopes == [a, e, r] {
                ensure(gold.replace(ordinal).is_none(), "gold was proposed twice")?;
            }
            if scopes == [e, a, r] {
                ensure(
                    exchange.replace(ordinal).is_none(),
                    "exchange was proposed twice",
                )?;
            }
        }
        let gold = gold.ok_or("exact gold source triple missing from Query")?;
        let exchange = exchange.ok_or("exact exchanged source triple missing from Query")?;
        packet::word(output, gold)?;
        let gold_points = triples[gold].map(|index| points[index].point);
        let aliases = triples
            .iter()
            .enumerate()
            .filter(|(ordinal, triple)| {
                *ordinal != gold && triple.map(|index| points[index].point) == gold_points
            })
            .count();
        let (owned, rival) = if row.admission == "take" {
            (a, e)
        } else {
            (e, a)
        };
        let governor_gaps = [
            row.governors.referent.gap(owned.tokens)?,
            row.governors.rival.gap(rival.tokens)?,
        ];
        Ok(json!({
            "id": row.id, "family": row.family, "admission_pair": row.admission_pair,
            "admission": row.admission, "governor_gaps": governor_gaps,
            "stratum": if governor_gaps.into_iter().all(|gap| gap < 6) { "near" } else { "distant" },
            "prompt_sha256": row.structural_prompt_sha256, "gold": gold, "exchange": exchange,
            "gold_addresses": row.native_scope, "points": addresses, "tuples": triples,
            "gold_point_aliases": aliases,
            "exchange_alias": triples[exchange].map(|index| points[index].point) == gold_points
        }))
    }
}

pub fn stage(artifact: &Path, codec: &Path, reference: &Path, out: &Path) -> Result<()> {
    fs::create_dir(out)?;
    let codec_bytes = checked_read(codec, CODEC)?;
    let codec =
        ByteBpeTokenizer::from_tokenizer_json_bytes(&codec_bytes).ok_or("invalid tokenizer")?;
    let model = IntegerDiscreteModel::from_bytes(&checked_read(artifact, ARTIFACT)?)?;
    ensure(
        model.tokenizer_sha256() == Some(CODEC),
        "artifact tokenizer binding changed",
    )?;
    let rows: Vec<Row> = serde_json::from_slice(&checked_read(reference, RESERVE)?)?;
    ensure(rows.len() == PAIRS * 2, "reserve endpoint census changed")?;
    let source = Source::new(&model, &codec)?;
    let mut bytes = Vec::new();
    packet::word(&mut bytes, packet::VERSION)?;
    packet::word(&mut bytes, PAIRS)?;
    let mut families = BTreeMap::new();
    let mut seen_pairs = BTreeSet::new();
    let mut seen_rows = BTreeSet::new();
    let mut address_rows = Vec::with_capacity(rows.len());
    for (pair, peers) in rows.chunks_exact(2).enumerate() {
        let a = &peers[0];
        let b = &peers[1];
        ensure(
            a.family == b.family
                && a.admission_pair == b.admission_pair
                && seen_pairs.insert(a.admission_pair.as_str())
                && seen_rows.insert(a.id.as_str())
                && seen_rows.insert(b.id.as_str()),
            "reserve pair identity changed",
        )?;
        let ordered = match (a.admission.as_str(), b.admission.as_str()) {
            ("take", "defer") => [a, b],
            ("defer", "take") => [b, a],
            _ => return Err("reserve pair does not have opposite admission".into()),
        };
        let next_family = families.len();
        let (family, within_family) = families
            .entry(a.family.as_str())
            .or_insert((next_family, 0));
        let bucket = 2 * *family + *within_family / (PAIRS_PER_FAMILY / 2);
        *within_family += 1;
        packet::word(&mut bytes, bucket)?;
        for (side, row) in ordered.into_iter().enumerate() {
            let mut addresses = source
                .point_packet(row, &mut bytes)
                .map_err(|error| format!("reserve row ordinal {pair}/{side}: {error}"))?;
            addresses["pair"] = pair.into();
            addresses["side"] = side.into();
            addresses["bucket"] = bucket.into();
            address_rows.push(addresses);
        }
    }
    ensure(
        families.len() == 4
            && families
                .values()
                .all(|&(_, count)| count == PAIRS_PER_FAMILY),
        "incorrect authored family census",
    )?;
    let mut addresses = Vec::new();
    for row in &address_rows {
        serde_json::to_writer(&mut addresses, row)?;
        addresses.push(b'\n');
    }
    write_new(&out.join("reserve-v2.bin"), &bytes)?;
    write_new(&out.join("addresses.jsonl"), &addresses)?;
    let manifest = format!(
        "{}  reserve-v2.bin\n{}  addresses.jsonl\n",
        sha(&bytes),
        sha(&addresses)
    );
    write_new(&out.join("SHA256SUMS"), manifest.as_bytes())
}
