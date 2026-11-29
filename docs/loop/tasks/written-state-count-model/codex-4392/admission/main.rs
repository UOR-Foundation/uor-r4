#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    env,
    error::Error,
    fs,
    ops::Range,
    path::Path,
};
use uor_r4_integer::{
    discrete_d11::ROLE_COPY_STOPS,
    ordered_role::{RoleFraming, RoleSites},
    paired_role::ROLE_VOCAB,
};
use uor_r4_tokenizer::{ByteBpeTokenizer, dialogue::DialogueProtocol};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const ARTIFACT: &str = "b78c4ddc9dfca0b0c0f7f6fcab84ad6c09bdcb3c9c404a817dda7fa2548b3c33";
const SITES: &str = "f011a0e7823f8f62634597fa0a5ce9947c0e6400080a4bb53a24847a7241634d";
const TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const STOCK_CAP: usize = 8;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Blind {
    messages: [Message; 1],
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Message {
    role: String,
    content: String,
}

#[derive(Deserialize)]
struct PanelReceipt {
    schema: String,
    split: String,
    dialogue_protocol: u32,
    tokenizer_sha256: String,
    blind_sha256: String,
    grade_sha256: String,
    rows: usize,
    eligible_rows: usize,
}
#[derive(Deserialize)]
struct Grade {
    category: String,
    prefix: Vec<u32>,
    mentions: Vec<Mention>,
    facts: Vec<Fact>,
    eligible_sources: Vec<Source>,
}
#[derive(Deserialize)]
struct Mention {
    entity: String,
    fact: String,
    role: String,
    tokens: [usize; 2],
}
#[derive(Deserialize)]
struct Fact {
    entity: String,
    fact: String,
    value: String,
    assertion: String,
    value_span: Option<Span>,
}
#[derive(Deserialize)]
struct Span {
    tokens: [usize; 2],
}
#[derive(Deserialize)]
struct Source {
    entity: String,
    fact: String,
    value: String,
    tokens: [usize; 2],
}

#[derive(Default, Serialize)]
struct Counts {
    mentions: usize,
    exact_candidate: usize,
    same_start_shorter_candidate: usize,
    same_start_longer_candidate: usize,
    no_candidate_at_start: usize,
    positive_sources: usize,
    positive_token_lengths: BTreeMap<usize, usize>,
    positive_within_7: usize,
    positive_within_8: usize,
    positive_within_9: usize,
    positive_stock_delimiter_completion_from_gold_start: usize,
}

fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn pinned(path: &Path, digest: &str) -> Result<Vec<u8>> {
    let bytes = fs::read(path)?;
    if sha(&bytes) != digest {
        return Err(format!("SHA-256 mismatch for {}", path.display()).into());
    }
    Ok(bytes)
}

fn checked_span<'a>(
    ids: &'a [u32],
    content: &Range<usize>,
    [start, end]: [usize; 2],
) -> Result<&'a [u32]> {
    if start < content.start || end > content.end || start >= end {
        return Err("graded span outside actual protocol-2 user content".into());
    }
    Ok(&ids[start..end])
}

fn words(bytes: &[u8]) -> Result<(Vec<u32>, Vec<u32>)> {
    // D24 panel/main.rs emitted 4096 pairs of LE u32 root/class words,
    // followed by 128 orbit coordinate bytes and 512 signed-axis bytes.
    if bytes.len() != ROLE_VOCAB * 8 + 128 + 512 {
        return Err("wrong D24 exported site table length".into());
    }
    let (roots, classes) = bytes[..ROLE_VOCAB * 8]
        .chunks_exact(8)
        .map(|record| {
            let (root, class) = record.split_at(4);
            Ok((
                u32::from_le_bytes(root.try_into()?),
                u32::from_le_bytes(class.try_into()?),
            ))
        })
        .collect::<Result<Vec<_>>>()?
        .into_iter()
        .unzip();
    Ok((roots, classes))
}

fn observe(
    counts: &mut Counts,
    offsets: [usize; 2],
    candidates: &BTreeMap<usize, usize>,
    source: Option<(usize, bool)>,
) {
    counts.mentions += 1;
    match candidates.get(&offsets[0]).copied() {
        Some(end) if end == offsets[1] => counts.exact_candidate += 1,
        Some(end) if end < offsets[1] => counts.same_start_shorter_candidate += 1,
        Some(_) => counts.same_start_longer_candidate += 1,
        None => counts.no_candidate_at_start += 1,
    }
    if let Some((length, delimiter)) = source {
        counts.positive_sources += 1;
        *counts.positive_token_lengths.entry(length).or_default() += 1;
        counts.positive_within_7 += usize::from(length <= 7);
        counts.positive_within_8 += usize::from(length <= STOCK_CAP);
        counts.positive_within_9 += usize::from(length <= 9);
        counts.positive_stock_delimiter_completion_from_gold_start += usize::from(delimiter);
    }
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let [tok, tables, panel, receipt_pin] = args.as_slice() else {
        return Err(
            "usage: audit-role-admission TOKENIZER D24_SEED1_TABLES PANEL_DIR PANEL_RECEIPT_SHA256"
                .into(),
        );
    };
    let receipt_pin = receipt_pin
        .to_str()
        .ok_or("panel receipt pin must be ASCII")?;
    let panel = Path::new(panel);
    let receipt: PanelReceipt =
        serde_json::from_slice(&pinned(&panel.join("receipt.json"), receipt_pin)?)?;
    if receipt.schema != "uor-r4.4392-train-role-assertion-panel/1"
        || receipt.split != "train"
        || receipt.dialogue_protocol != 2
        || receipt.tokenizer_sha256 != TOKENIZER
        || receipt.rows == 0
    {
        return Err("wrong 4392 TRAIN panel receipt".into());
    }
    let blind: Vec<Blind> =
        serde_json::from_slice(&pinned(&panel.join("blind.json"), &receipt.blind_sha256)?)?;
    let grade: Vec<Grade> =
        serde_json::from_slice(&pinned(&panel.join("grade.json"), &receipt.grade_sha256)?)?;
    if blind.len() != receipt.rows
        || grade.len() != receipt.rows
        || grade
            .iter()
            .filter(|row| !row.eligible_sources.is_empty())
            .count()
            != receipt.eligible_rows
    {
        return Err("wrong 4392 TRAIN panel row counts".into());
    }
    let tokenizer =
        ByteBpeTokenizer::from_tokenizer_json_bytes(&pinned(Path::new(tok), TOKENIZER)?)
            .ok_or("malformed seed1 tokenizer")?;
    let protocol = DialogueProtocol::literal_roles_v2(&tokenizer)?;
    let encoder = protocol.bind(&tokenizer)?;
    let framing = RoleFraming::from_tokenizer(&tokenizer)?;
    let (roots, classes) = words(&pinned(Path::new(tables), SITES)?)?;
    let sites = RoleSites::new(&roots, &classes)?;
    let mut totals = Counts::default();
    let mut by_role_truth: BTreeMap<String, BTreeMap<String, Counts>> = BTreeMap::new();
    let mut all_exact_candidates_rows = 0;
    let mut longest_prefix = 0;
    let mut blind_texts = BTreeSet::new();
    for (index, (blind, grade)) in blind.into_iter().zip(grade).enumerate() {
        let [message] = blind.messages;
        if message.role != "user" || !blind_texts.insert(message.content.clone()) {
            return Err(format!("invalid or duplicate blind input at row {index}").into());
        }
        let opening = encoder
            .encode_single_user_opening(&message.content)
            .ok_or("blind input cannot form a protocol-2 opening")?;
        let ids = opening.tokens();
        let content = framing.content(ids)?;
        if content != opening.user_range() {
            return Err("D24 framing and ordinary encoder disagree on content".into());
        }
        // The stock enumerator sees only the recreated blind original-token prefix.
        let candidates: BTreeMap<_, _> = sites
            .prompt(ids, content.clone())?
            .candidates()
            .map(|span| (span.start, span.end))
            .collect();
        if ids != grade.prefix || grade.mentions.len() != 2 || grade.eligible_sources.len() > 1 {
            return Err(format!("blind and detached grade disagree at row {index}").into());
        }
        longest_prefix = longest_prefix.max(ids.len());
        let mut mentioned_endpoints = BTreeSet::new();
        let mut found_sources = 0;
        for mention in &grade.mentions {
            let mention_ids = checked_span(ids, &content, mention.tokens)?;
            if tokenizer.decode(mention_ids).trim_start() != mention.entity
                || !mentioned_endpoints.insert(mention.tokens)
            {
                return Err(format!("invalid exact query occurrence at row {index}").into());
            }
            let facts: Vec<_> = grade
                .facts
                .iter()
                .filter(|fact| fact.entity == mention.entity && fact.fact == mention.fact)
                .collect();
            let truth = match facts.as_slice() {
                [fact] => fact.assertion.as_str(),
                [_, _] if grade.category == "conflict" => "conflict",
                [_, _] if grade.category == "corrective" => "corrective",
                _ => return Err(format!("unexpected truth multiplicity at row {index}").into()),
            };
            let source = grade
                .eligible_sources
                .iter()
                .find(|s| s.entity == mention.entity && s.fact == mention.fact);
            let details = if let Some(source) = source {
                let valid = facts.iter().any(|fact| {
                    fact.assertion == "direct"
                        && fact.value == source.value
                        && fact
                            .value_span
                            .as_ref()
                            .is_some_and(|span| span.tokens == source.tokens)
                });
                let value_ids = checked_span(ids, &content, source.tokens)?;
                if !valid
                    || mention.role != "requested"
                    || tokenizer.decode(value_ids).trim_start() != source.value
                {
                    return Err(format!("invalid positive source at row {index}").into());
                }
                found_sources += 1;
                // The original writer gives the cap priority over a delimiter
                // on the next step. Count delimiter completion separately.
                let delimiter = value_ids.len() < STOCK_CAP
                    && !value_ids.iter().any(|id| ROLE_COPY_STOPS.contains(id))
                    && ids
                        .get(source.tokens[1])
                        .is_some_and(|id| ROLE_COPY_STOPS.contains(id));
                Some((value_ids.len(), delimiter))
            } else {
                None
            };
            observe(&mut totals, mention.tokens, &candidates, details);
            let counts = by_role_truth
                .entry(mention.role.clone())
                .or_default()
                .entry(truth.to_owned())
                .or_default();
            observe(counts, mention.tokens, &candidates, details);
        }
        if found_sources != grade.eligible_sources.len() {
            return Err(format!("unbound positive source at row {index}").into());
        }
        all_exact_candidates_rows += usize::from(
            grade
                .mentions
                .iter()
                .all(|m| candidates.get(&m.tokens[0]) == Some(&m.tokens[1])),
        );
    }
    let summary = json!({
        "schema":"uor-r4.4392-d24-static-admission/1",
        "split":"train", "panel_receipt_sha256":receipt_pin,
        "blind_sha256":receipt.blind_sha256,"detached_grade_sha256":receipt.grade_sha256,
        "tokenizer_sha256":TOKENIZER, "d24_seed1_paired_d11_source_sha256":ARTIFACT,
        "d24_seed1_sites_export_sha256":SITES,
        "site_provenance":"D24 original checksum-pinned panel export, exact ordered_role_sites packed roots and word classes",
        "candidate_operator":"RolePrompt::candidates on the full original protocol-2 user range",
        "eligible_source_policy":"detached TRAIN grade, direct value of requested entity",
        "stock_copy_token_limit":STOCK_CAP,"comparison_token_limits":[7,8,9],
        "rows":receipt.rows,"all_exact_candidates_rows":all_exact_candidates_rows,
        "longest_original_prefix_ids":longest_prefix,
        "all":totals,"by_role_and_truth":by_role_truth,
    });
    println!("{}", serde_json::to_string_pretty(&summary)?);
    Ok(())
}
