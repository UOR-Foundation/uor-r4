use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{
    cmp::Ordering,
    collections::{BTreeMap, BTreeSet},
    env, fs,
    io::{BufWriter, Write},
    path::Path,
};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const VOCAB: usize = 4096;
const EOS: u16 = 1;
const TOKENIZER_SHA: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";

#[derive(Deserialize)]
struct Document<T> {
    schema: String,
    #[serde(default)]
    tokenizer_sha256: String,
    #[serde(default)]
    projection_sha256: String,
    rows: Vec<T>,
}

#[derive(Deserialize)]
struct Prompt {
    id: usize,
    messages: Vec<Turn>,
    prefix: Vec<u16>,
}

#[derive(Deserialize)]
struct Turn {
    role: String,
    content: String,
}

#[derive(Deserialize)]
struct Reference {
    id: usize,
    pair: usize,
    partner_id: usize,
    cohort: String,
    domain: String,
    prefix_u16le_sha256: String,
    original: Vec<u16>,
    exchanged: Vec<u16>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum Site {
    Opening,
    Divergence,
}

#[derive(Deserialize, Serialize)]
struct Probe {
    id: usize,
    history_id: usize,
    pair: usize,
    partner_id: usize,
    cohort: String,
    domain: String,
    site: Site,
    offset: usize,
    prefix_u16le_sha256: String,
    own: u16,
    rival: u16,
}

#[derive(Deserialize, Serialize)]
struct Plan {
    schema: String,
    projection_sha256: String,
    truth_sha256: String,
    space: u16,
    rows: Vec<Probe>,
}

fn require(ok: bool, reason: &str) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(reason.into())
    }
}

fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn ids_sha(ids: &[u16]) -> String {
    sha(&ids
        .iter()
        .flat_map(|id| id.to_le_bytes())
        .collect::<Vec<_>>())
}

fn pinned(path: &str, expected: &str) -> Result<Vec<u8>> {
    let bytes = fs::read(path)?;
    require(sha(&bytes) == expected, &format!("hash mismatch: {path}"))?;
    Ok(bytes)
}

fn lexical(id: u16) -> bool {
    (2..VOCAB as u16).contains(&id)
}

fn target_ok(ids: &[u16]) -> bool {
    matches!(ids.split_last(), Some((&EOS, prefix)) if !prefix.is_empty() && prefix.iter().all(|&id| lexical(id)))
}

fn first_divergent(left: &[u16], right: &[u16]) -> usize {
    left.iter().zip(right).take_while(|(a, b)| a == b).count()
}

fn prepare(args: &[String]) -> Result<()> {
    let [tok, projection, projection_sha, truth, truth_sha, out] = args else {
        return Err(
            "prepare TOKENIZER PROJECTION PROJECTION_SHA TRUTH TRUTH_SHA OUT_DIRECTORY".into(),
        );
    };
    let tokenizer = ByteBpeTokenizer::from_tokenizer_json_bytes(&pinned(tok, TOKENIZER_SHA)?)
        .ok_or("invalid tokenizer")?;
    let projection: Document<Prompt> =
        serde_json::from_slice(&pinned(projection, projection_sha)?)?;
    let truth: Document<Reference> = serde_json::from_slice(&pinned(truth, truth_sha)?)?;
    require(
        projection.schema == "uor-r4.4402-natural-prefixes/1"
            && truth.schema == "uor-r4.4402-natural-truth/1"
            && projection.tokenizer_sha256 == TOKENIZER_SHA
            && truth.projection_sha256 == *projection_sha,
        "invalid projection/truth lineage",
    )?;
    let refs: BTreeMap<_, _> = truth.rows.iter().map(|row| (row.id, row)).collect();
    require(
        !refs.is_empty()
            && refs.len() == truth.rows.len()
            && refs
                .keys()
                .copied()
                .eq(projection.rows.iter().map(|row| row.id)),
        "duplicate, missing, or unsorted prompt/reference IDs",
    )?;
    let space = tokenizer.encode(" ");
    let [space] = space.as_slice() else {
        return Err("space must encode to exactly one original ID".into());
    };
    require(
        tokenizer.vocab_size() == VOCAB && lexical(*space as u16),
        "invalid vocabulary",
    )?;
    let protocol = DialogueProtocol::literal_roles_v2(&tokenizer)?;
    let encoder = protocol.bind(&tokenizer)?;
    let mut plan = Plan {
        schema: "uor-r4.4404-question-probes/1".to_owned(),
        projection_sha256: projection_sha.clone(),
        truth_sha256: truth_sha.clone(),
        space: *space as u16,
        rows: Vec::new(),
    };
    let mut boundaries = Vec::new();
    let mut pair_counts = BTreeMap::new();
    for prompt in projection.rows {
        let reference = refs[&prompt.id];
        let partner = refs.get(&reference.partner_id).ok_or("missing partner")?;
        let messages: Vec<_> = prompt
            .messages
            .iter()
            .map(|turn| Message {
                role: &turn.role,
                content: &turn.content,
            })
            .collect();
        let encoded = encoder.encode_assistant_prefix(&messages);
        require(
            reference.id != partner.id
                && partner.partner_id == reference.id
                && partner.pair == reference.pair
                && partner.domain == reference.domain
                && partner.cohort == reference.cohort
                && reference.exchanged == partner.original
                && target_ok(&reference.original)
                && target_ok(&reference.exchanged)
                && reference.original != reference.exchanged
                && reference.prefix_u16le_sha256 == ids_sha(&prompt.prefix)
                && encoded.emitted_turns == messages.len()
                && encoded.special_token_occurrences == 0
                && encoded
                    .tokens
                    .into_iter()
                    .eq(prompt.prefix.iter().copied().map(u32::from)),
            "invalid paired targets or ordinary role prefix",
        )?;
        *pair_counts.entry(reference.pair).or_insert(0_usize) += 1;
        let divergence = first_divergent(&reference.original, &reference.exchanged);
        for (site, offset) in [(Site::Opening, 0), (Site::Divergence, divergence)] {
            let own = *reference.original.get(offset).ok_or("missing own target")?;
            let rival = *reference
                .exchanged
                .get(offset)
                .ok_or("missing rival target")?;
            let mut prefix = prompt.prefix.clone();
            prefix.extend_from_slice(&reference.original[..offset]);
            let id = plan.rows.len();
            let prefix_u16le_sha256 = ids_sha(&prefix);
            boundaries.push(json!({"id":id, "prefix":prefix}));
            plan.rows.push(Probe {
                id,
                history_id: reference.id,
                pair: reference.pair,
                partner_id: partner.id,
                cohort: reference.cohort.clone(),
                domain: reference.domain.clone(),
                site,
                offset,
                prefix_u16le_sha256,
                own,
                rival,
            });
        }
    }
    require(
        pair_counts.values().all(|&count| count == 2),
        "pair has more than two histories",
    )?;
    let out = Path::new(out);
    let mut blind = BufWriter::new(fs::File::create_new(out.join("boundaries.jsonl"))?);
    for row in &boundaries {
        serde_json::to_writer(&mut blind, row)?;
        writeln!(blind)?;
    }
    blind.flush()?;
    let mut private = BufWriter::new(fs::File::create_new(out.join("probes.json"))?);
    serde_json::to_writer_pretty(&mut private, &plan)?;
    private.flush()?;
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    match args.split_first() {
        Some((mode, args)) if mode == "prepare" => prepare(args),
        Some((mode, args)) if mode == "grade" => grade(args),
        _ => Err("expected prepare or grade mode".into()),
    }
}

mod scoring;
use scoring::grade;
