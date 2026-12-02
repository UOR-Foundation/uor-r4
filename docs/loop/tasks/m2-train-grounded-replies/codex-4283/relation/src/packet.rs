use crate::{read_json, require, write_json, Result, DIMENSIONS, MAX_POINTS, MAX_TRIPLES, POOL};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    fs::{self, File},
    io::{BufRead, BufReader, BufWriter, Read, Write},
    path::Path,
};
use uor_r4_tokenizer::{dialogue::DialogueProtocol, ByteBpeTokenizer};

pub type Point = [i16; DIMENSIONS];
pub type Tuple = [u32; 3];

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub struct Span {
    pub start: u32,
    pub end: u32,
}

#[derive(Clone, Deserialize)]
struct Scope {
    affirmed: Span,
    excluded: Span,
    referenced: Span,
}

impl Scope {
    fn ordered(&self) -> [Span; 3] {
        [self.affirmed, self.excluded, self.referenced]
    }
}

#[derive(Deserialize)]
struct Occurrence {
    bytes: Span,
    tokens: Span,
}

#[derive(Deserialize)]
struct TrainingRow {
    id: String,
    pair: String,
    family: u32,
    family_name: String,
    admission: String,
    side: u32,
    status: String,
    gold_candidate: usize,
    gold_binding: Scope,
    gold_occurrences: [Occurrence; 3],
    point_count: usize,
    candidate_count: usize,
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
struct HeldRow {
    id: String,
    cohort: String,
    family: String,
    admission_pair: String,
    admission: String,
    fold: u32,
    turns: [String; 2],
    stock: Stock,
    gold_binding: Scope,
}

#[derive(Clone, Deserialize, Serialize)]
pub struct Label {
    pub id: String,
    pub pair: String,
    pub family: String,
    pub take: bool,
    pub gold: usize,
    pub exchange: usize,
    pub authored_bytes: [Span; 3],
    pub exact_tokens: [Span; 3],
}

pub struct Row {
    pub addresses: Vec<Span>,
    pub points: Vec<Point>,
    pub tuples: Vec<Tuple>,
}

impl Row {
    pub fn addresses(&self, ordinal: usize) -> [Span; 3] {
        self.tuples[ordinal].map(|i| self.addresses[i as usize])
    }

    pub fn geometry(&self, ordinal: usize) -> [Point; 3] {
        self.tuples[ordinal].map(|i| self.points[i as usize])
    }

    fn find(&self, addresses: [Span; 3]) -> Result<usize> {
        self.tuples
            .iter()
            .enumerate()
            .find(|(i, _)| self.addresses(*i) == addresses)
            .map(|(i, _)| i)
            .ok_or_else(|| {
                format!("registered ordered addresses {addresses:?} absent from proposer").into()
            })
    }
}

pub fn word(input: &mut impl Read) -> Result<u32> {
    let mut bytes = [0; 4];
    input.read_exact(&mut bytes)?;
    Ok(u32::from_le_bytes(bytes))
}

pub fn write_word(output: &mut impl Write, value: u32) -> Result<()> {
    output.write_all(&value.to_le_bytes())?;
    Ok(())
}

fn bytes_left(input: &mut impl Read) -> Result<()> {
    require(
        input.read(&mut [0; 1])? == 0,
        "unexpected trailing ABI bytes",
    )
}

fn read_row(input: &mut impl Read, total: &mut u32) -> Result<Row> {
    let count = word(input)?;
    require(
        (3..=MAX_POINTS).contains(&count),
        "point count outside bounded proposer",
    )?;
    let mut addresses = Vec::with_capacity(count as usize);
    let mut points = Vec::with_capacity(count as usize);
    let mut original_addresses = BTreeSet::new();
    for _ in 0..count {
        let span = Span {
            start: word(input)?,
            end: word(input)?,
        };
        require(
            span.start < span.end && original_addresses.insert(span),
            "invalid or duplicate occurrence address",
        )?;
        let mut point = [0; DIMENSIONS];
        for coordinate in &mut point {
            let mut bytes = [0; 2];
            input.read_exact(&mut bytes)?;
            *coordinate = i16::from_le_bytes(bytes);
            require(
                (-24..=24).contains(coordinate),
                "point outside native scope bound",
            )?;
        }
        addresses.push(span);
        points.push(point);
    }
    let tuple_count = word(input)?;
    require(
        (2..=MAX_TRIPLES - *total).contains(&tuple_count),
        "tuple count outside bounded proposer",
    )?;
    *total += tuple_count;
    let mut tuples = Vec::with_capacity(tuple_count as usize);
    let mut unique = BTreeSet::new();
    for _ in 0..tuple_count {
        let tuple = [word(input)?, word(input)?, word(input)?];
        let [a, e, r] = tuple;
        require(
            a < count
                && e < count
                && r < count
                && a != e
                && a != r
                && e != r
                && unique.insert(tuple),
            "invalid or duplicate ordered proposal",
        )?;
        tuples.push(tuple);
    }
    Ok(Row {
        addresses,
        points,
        tuples,
    })
}

fn held_tokens(row: &HeldRow, codec: &ByteBpeTokenizer) -> Result<[Span; 3]> {
    let protocol = DialogueProtocol::literal_roles_v2(codec)?;
    let encoder = protocol.bind(codec)?;
    let (suffix, range) = encoder.encode_user_prefix_with_range(&row.turns[1], true);
    let range = range.ok_or("held tape is missing the framed user range")?;
    let history = &row.stock.earlier;
    let start = history.prompt.len() + history.ids.len();
    require(
        history.ids.last() == Some(&protocol.eos_id)
            && row.stock.prompt.iter().eq(history
                .prompt
                .iter()
                .chain(&history.ids)
                .chain(&suffix.tokens)),
        "held stock prompt is not the genuine EOS-terminated history plus exact current frame",
    )?;
    let ids = &suffix.tokens[range.clone()];
    let mut text = Vec::with_capacity(row.turns[1].len() + 1);
    text.push(b' ');
    text.extend_from_slice(row.turns[1].as_bytes());
    require(
        codec.decode_bytes(ids) == text,
        "held authored user bytes differ from native tape",
    )?;
    let mut boundaries = vec![0];
    for &id in ids {
        let len = codec
            .token_byte_len(id)
            .ok_or("held ID has no source bytes")?;
        boundaries.push(boundaries.last().copied().unwrap_or(0) + len);
    }
    let mut addresses = Vec::with_capacity(3);
    for span in row.gold_binding.ordered() {
        let low = span.start as usize + 1;
        let high = span.end as usize + 1;
        require(
            low < high
                && high <= text.len()
                && row.turns[1]
                    .get(span.start as usize..span.end as usize)
                    .is_some(),
            "invalid original held source bytes",
        )?;
        let first = boundaries.partition_point(|&byte| byte <= low) - 1;
        let end = boundaries.partition_point(|&byte| byte < high);
        let outside = [
            text[boundaries[first]..low].as_ref(),
            text[high..boundaries[end]].as_ref(),
        ]
        .concat();
        require(
            !std::str::from_utf8(&outside)?
                .chars()
                .any(char::is_alphanumeric),
            "held token address envelops a different lexeme",
        )?;
        addresses.push(Span {
            start: u32::try_from(start + range.start + first)?,
            end: u32::try_from(start + range.start + end)?,
        });
    }
    addresses
        .try_into()
        .map_err(|_| "invalid held source count".into())
}

fn admission(value: &str) -> Result<bool> {
    match value {
        "take" => Ok(true),
        "defer" => Ok(false),
        _ => Err(format!("unknown sealed admission {value}").into()),
    }
}

fn exchange([a, e, r]: [Span; 3]) -> [Span; 3] {
    [e, a, r]
}

fn omit_actions(input: &mut impl Read, groups: usize) -> Result<()> {
    for _ in 0..=groups {
        let n = word(input)?;
        require(n <= MAX_POINTS, "oversized unused action group")?;
        for _ in 0..n {
            input.read_exact(&mut [0; 8 + 2 * DIMENSIONS])?;
        }
    }
    Ok(())
}

pub fn prepare_train(packet: &str, annotations: &str, out: &Path) -> Result<()> {
    let mut input = BufReader::new(File::open(packet)?);
    require(
        word(&mut input)? == 2 && word(&mut input)? == 256,
        "expected complete TRAIN ABI v2",
    )?;
    let mut annotation_lines = BufReader::new(File::open(annotations)?).lines();
    let mut records = Vec::with_capacity(512);
    let mut total = 0;
    for pair in 0..256 {
        let family = word(&mut input)?;
        require(family == pair / 32, "unexpected TRAIN family order")?;
        for side in 0..2 {
            let row = read_row(&mut input, &mut total)?;
            let gold = word(&mut input)? as usize;
            let annotation: TrainingRow = serde_json::from_str(
                &annotation_lines
                    .next()
                    .ok_or("missing TRAIN annotation")??,
            )?;
            let bytes = annotation.gold_binding.ordered();
            require(
                annotation.status == "staged"
                    && annotation.family == family
                    && annotation.side == side
                    && admission(&annotation.admission)? == (side == 0)
                    && gold == annotation.gold_candidate
                    && annotation.point_count == row.points.len()
                    && annotation.candidate_count == row.tuples.len()
                    && gold < row.tuples.len(),
                "TRAIN native ordinal or annotation enrollment mismatch",
            )?;
            let framed = bytes.map(|span| Span {
                start: span.start + 1,
                end: span.end + 1,
            });
            require(
                row.addresses(gold) == framed
                    && annotation.gold_occurrences.each_ref().map(|p| p.bytes) == framed,
                "TRAIN ordinal does not resolve to the sealed authored span",
            )?;
            let exchanged = row.find(exchange(framed))?;
            records.push((
                row,
                Label {
                    id: annotation.id,
                    pair: annotation.pair,
                    family: annotation.family_name,
                    take: side == 0,
                    gold,
                    exchange: exchanged,
                    authored_bytes: bytes,
                    exact_tokens: annotation.gold_occurrences.map(|p| p.tokens),
                },
            ));
        }
    }
    require(annotation_lines.next().is_none(), "extra TRAIN annotations")?;
    bytes_left(&mut input)?;
    save(out, &records)
}

pub fn prepare_held(packet: &str, reference: &str, tokenizer: &str, out: &Path) -> Result<()> {
    let mut input = BufReader::new(File::open(packet)?);
    require(
        word(&mut input)? == 1 && word(&mut input)? == 256,
        "expected complete held ABI v1",
    )?;
    let references: Vec<HeldRow> = read_json(reference)?;
    require(
        references.len() == 256,
        "held reference must contain 256 endpoints",
    )?;
    let codec = ByteBpeTokenizer::from_tokenizer_json_bytes(&fs::read(tokenizer)?)
        .ok_or("invalid signed tokenizer")?;
    let mut records = Vec::with_capacity(references.len());
    let mut total = 0;
    for reference in &references {
        require(
            word(&mut input)? == POOL
                && reference.fold == POOL
                && reference.cohort == "fresh"
                && format!("{:x}", Sha256::digest(reference.turns[1].as_bytes())) == reference.id,
            "held identity, cohort or fold mismatch",
        )?;
        let row = read_row(&mut input, &mut total)?;
        omit_actions(&mut input, row.points.len())?;
        let exact_tokens = held_tokens(reference, &codec)?;
        let gold = row.find(exact_tokens)?;
        let exchanged = row.find(exchange(exact_tokens))?;
        records.push((
            row,
            Label {
                id: reference.id.clone(),
                pair: reference.admission_pair.clone(),
                family: reference.family.clone(),
                take: admission(&reference.admission)?,
                gold,
                exchange: exchanged,
                authored_bytes: reference.gold_binding.ordered(),
                exact_tokens,
            },
        ));
    }
    bytes_left(&mut input)?;
    save(out, &records)
}

pub fn save(path: &Path, rows: &[(Row, Label)]) -> Result<()> {
    fs::create_dir(path)?;
    let mut packet = BufWriter::new(File::create_new(path.join("geometry.bin"))?);
    write_word(&mut packet, 1)?;
    write_word(&mut packet, u32::try_from(rows.len())?)?;
    for (row, _) in rows {
        write_word(&mut packet, u32::try_from(row.points.len())?)?;
        for (address, point) in row.addresses.iter().zip(&row.points) {
            write_word(&mut packet, address.start)?;
            write_word(&mut packet, address.end)?;
            for coordinate in point {
                packet.write_all(&coordinate.to_le_bytes())?;
            }
        }
        write_word(&mut packet, u32::try_from(row.tuples.len())?)?;
        for tuple in &row.tuples {
            for index in tuple {
                write_word(&mut packet, *index)?;
            }
        }
    }
    packet.flush()?;
    write_json(
        path.join("labels.json"),
        &rows.iter().map(|(_, label)| label).collect::<Vec<_>>(),
    )
}

pub fn load(path: &Path) -> Result<Vec<(Row, Label)>> {
    let mut input = BufReader::new(File::open(path.join("geometry.bin"))?);
    let labels: Vec<Label> = read_json(path.join("labels.json"))?;
    require(
        word(&mut input)? == 1 && word(&mut input)? as usize == labels.len(),
        "invalid prepared packet",
    )?;
    let mut identities = BTreeSet::new();
    let mut total = 0;
    let mut rows = Vec::with_capacity(labels.len());
    for label in labels {
        let row = read_row(&mut input, &mut total)?;
        require(
            !label.id.is_empty()
                && identities.insert(label.id.clone())
                && label.gold < row.tuples.len()
                && label.exchange < row.tuples.len()
                && row.addresses(label.exchange) == exchange(row.addresses(label.gold)),
            "invalid prepared order, identity or gold exchange",
        )?;
        rows.push((row, label));
    }
    bytes_left(&mut input)?;
    Ok(rows)
}

pub fn finish(input: &mut impl Read) -> Result<()> {
    bytes_left(input)
}
