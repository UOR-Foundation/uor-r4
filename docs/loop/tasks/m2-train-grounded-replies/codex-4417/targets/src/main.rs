#![forbid(unsafe_code)]

use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    env,
    error::Error,
    fs,
    io::{BufRead, BufReader, Write},
    ops::Range,
    path::{Path, PathBuf},
};
use uor_r4_tokenizer::{
    dialogue::{DialogueEncoder, DialogueProtocol, Message},
    ByteBpeTokenizer,
};

const CONTEXT: usize = 2048;
const CAP: usize = 32;
const TOKENIZER_SHA256: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Deserialize)]
struct UserMessage {
    role: String,
    content: String,
}

#[derive(Deserialize)]
struct RoleInput {
    id: String,
    messages: Vec<UserMessage>,
}

#[derive(Deserialize)]
struct RoleTruth {
    id: String,
    split: String,
    origin: String,
    source_article_group_sha256: String,
    licensed_requested_fact: bool,
    source_stance: String,
    site: Option<RoleSite>,
    prompt_ids: Vec<u32>,
    ordinary_reference: Reference,
}

#[derive(Deserialize)]
struct RoleSite {
    tokens: Option<[usize; 2]>,
    original_ids: Option<Vec<u32>>,
}

#[derive(Deserialize)]
struct Reference {
    text: String,
    ids_with_eos: Vec<u32>,
    origin: String,
}

#[derive(Deserialize)]
struct NaturalInput {
    case_id: String,
    text: String,
}

#[derive(Deserialize)]
struct NaturalTruth {
    case_id: String,
    article: String,
    expected_ids: Option<Vec<u32>>,
    source_ids: Option<Vec<u32>>,
    span_text: Option<String>,
    response_lexical_offset: Option<usize>,
}

#[derive(Deserialize)]
struct NaturalOpening {
    case_id: String,
    ids: Vec<u32>,
    user: [usize; 2],
}

#[derive(Deserialize)]
struct NaturalGold {
    case_id: String,
    start: Option<usize>,
    end: Option<usize>,
}

#[derive(Deserialize)]
struct ProposedRoster {
    case_id: String,
    article: String,
    supported: bool,
    prompt: String,
}

#[derive(Deserialize)]
struct ProposedText {
    id: usize,
    reply: String,
}

struct Codec<'a> {
    tokenizer: &'a ByteBpeTokenizer,
    protocol: &'a DialogueProtocol,
    encoder: DialogueEncoder<'a>,
}

struct Prefix {
    ids: Vec<u32>,
    user: Range<usize>,
}

#[derive(Default, Serialize)]
struct Counts {
    rows: usize,
    exact_prompt_rows: usize,
    licensed_source_rows: usize,
    physical_site_rows: usize,
    omitted_target_rows: usize,
    targets: usize,
    nonempty_substantive_targets: usize,
    sole_terminal_eos: usize,
    targets_within_cap: usize,
    encoded_document_prefix_and_mask: usize,
    exact_encoded_reply_suffix: usize,
    decoded_text_matches_reference: usize,
    original_id_round_trip: usize,
    all_reply_checks: usize,
    novel_id_rows: usize,
    novel_alphanumeric_id_rows: usize,
    target_id_positions: usize,
    novel_id_positions: usize,
    maximum_prompt_ids: usize,
    maximum_target_ids: usize,
    target_length_histogram: BTreeMap<usize, usize>,
}

fn require(condition: bool, reason: &str) -> Result<()> {
    if condition {
        Ok(())
    } else {
        Err(reason.into())
    }
}

fn json_file<T: DeserializeOwned>(path: &Path) -> Result<T> {
    Ok(serde_json::from_reader(fs::File::open(path)?)?)
}

fn json_lines<T: DeserializeOwned>(path: &Path) -> Result<Vec<T>> {
    BufReader::new(fs::File::open(path)?)
        .lines()
        .map(|line| Ok(serde_json::from_str(&line?)?))
        .collect()
}

fn by_id<T, F>(rows: &[T], key: F) -> Result<BTreeMap<&str, &T>>
where
    F: Fn(&T) -> &str,
{
    let map: BTreeMap<_, _> = rows.iter().map(|row| (key(row), row)).collect();
    require(map.len() == rows.len(), "duplicate input identity")?;
    Ok(map)
}

fn normalize(text: &str) -> String {
    text.replace("\r\n", "\n")
        .replace('\r', "\n")
        .trim()
        .to_owned()
}

impl Codec<'_> {
    fn prefix(&self, text: &str, saved: &[u32]) -> Result<Prefix> {
        let opening = self.encoder.encode_assistant_prefix(&[Message {
            role: "user",
            content: text,
        }]);
        let ranged = self
            .encoder
            .encode_single_user_opening(text)
            .ok_or("invalid literal user message")?;
        let user = ranged.user_range();
        require(
            opening.emitted_turns == 1
                && opening.special_token_occurrences == 0
                && opening.response_mask.iter().all(|&bit| bit == 0)
                && opening.tokens == saved
                && ranged.tokens() == saved
                && saved.first() == Some(&self.protocol.bos_id)
                && saved.len() + CAP <= CONTEXT
                && self.tokenizer.decode_bytes(&saved[user.clone()])
                    == format!(" {}", normalize(text)).as_bytes(),
            "saved prefix or decoded user differs from ordinary protocol-2 input",
        )?;
        Ok(Prefix {
            ids: opening.tokens,
            user,
        })
    }

    fn target(
        &self,
        input: &str,
        prefix: &Prefix,
        text: &str,
        stored: &[u32],
        counts: &mut Counts,
    ) {
        counts.targets += 1;
        counts.target_id_positions += stored.len();
        counts.maximum_target_ids = counts.maximum_target_ids.max(stored.len());
        *counts
            .target_length_histogram
            .entry(stored.len())
            .or_default() += 1;
        let within_cap = stored.len() <= CAP;
        counts.targets_within_cap += usize::from(within_cap);
        let normalized = normalize(text);
        let substantive = normalized.chars().any(char::is_alphanumeric);
        counts.nonempty_substantive_targets += usize::from(substantive);
        let Some(body) = suffix_body(stored, self.protocol.eos_id, self.tokenizer.vocab_size())
        else {
            return;
        };
        counts.sole_terminal_eos += 1;
        let encoded = self.encoder.encode_document(&[
            Message {
                role: "user",
                content: input,
            },
            Message {
                role: "assistant",
                content: text,
            },
        ]);
        let suffix = encoded.tokens.strip_prefix(prefix.ids.as_slice());
        let mask_matches = encoded.emitted_turns == 2
            && encoded.special_token_occurrences == 0
            && encoded.response_mask.len() == encoded.tokens.len()
            && encoded
                .response_mask
                .iter()
                .enumerate()
                .all(|(index, &bit)| bit == u8::from(index >= prefix.ids.len()));
        let prefix_mask = suffix.is_some() && mask_matches;
        let suffix_exact = suffix == Some(stored);
        counts.encoded_document_prefix_and_mask += usize::from(prefix_mask);
        counts.exact_encoded_reply_suffix += usize::from(suffix_exact);
        let decoded = self.tokenizer.decode_bytes(body);
        let same_text = decoded == format!(" {normalized}").as_bytes();
        counts.decoded_text_matches_reference += usize::from(same_text);
        let round_trip = std::str::from_utf8(&decoded)
            .is_ok_and(|decoded| self.tokenizer.encode(decoded) == body);
        counts.original_id_round_trip += usize::from(round_trip);
        counts.all_reply_checks += usize::from(
            substantive && within_cap && prefix_mask && suffix_exact && same_text && round_trip,
        );
        let novel: Vec<u32> = body
            .iter()
            .copied()
            .filter(|id| !prefix.ids.contains(id))
            .collect();
        counts.novel_id_rows += usize::from(!novel.is_empty());
        counts.novel_id_positions += novel.len();
        counts.novel_alphanumeric_id_rows += usize::from(novel.iter().any(|&id| {
            std::str::from_utf8(&self.tokenizer.decode_bytes(&[id]))
                .is_ok_and(|piece| piece.chars().any(char::is_alphanumeric))
        }));
    }
}

fn suffix_body(ids: &[u32], eos: u32, vocabulary: usize) -> Option<&[u32]> {
    let body = ids.strip_suffix(&[eos])?;
    (!body.is_empty() && body.iter().all(|&id| id >= 3 && (id as usize) < vocabulary))
        .then_some(body)
}

fn source_matches(prefix: &Prefix, [start, end]: [usize; 2], ids: &[u32]) -> bool {
    prefix.user.start <= start
        && start < end
        && end <= prefix.user.end
        && prefix.ids.get(start..end) == Some(ids)
}

impl Counts {
    fn observe_prefix(&mut self, prefix: &Prefix, licensed: bool, physical: bool) {
        self.rows += 1;
        self.exact_prompt_rows += 1;
        self.licensed_source_rows += usize::from(licensed);
        self.physical_site_rows += usize::from(physical);
        self.maximum_prompt_ids = self.maximum_prompt_ids.max(prefix.ids.len());
    }
}

fn verify_roles(codec: &Codec<'_>, directories: [&Path; 2], total: &mut Counts) -> Result<Value> {
    let mut all_ids = BTreeSet::new();
    let mut all_articles = BTreeSet::new();
    let mut statuses: BTreeMap<(String, bool), Counts> = BTreeMap::new();
    let mut packets = Vec::new();
    for (directory, expected) in directories.into_iter().zip([28, 22]) {
        let inputs: Vec<RoleInput> = json_file(&directory.join("blind.json"))?;
        let truths: Vec<RoleTruth> = json_file(&directory.join("truth.json"))?;
        let truth = by_id(&truths, |row| row.id.as_str())?;
        require(
            inputs.len() == expected && truth.len() == expected,
            "role roster cardinality differs",
        )?;
        let mut packet = Counts::default();
        let mut articles = BTreeSet::new();
        let mut authentic = 0;
        for input in inputs {
            let row = truth.get(input.id.as_str()).ok_or("unjoined role row")?;
            require(
                all_ids.insert(input.id)
                    && row.split == "opened_train_only"
                    && row.ordinary_reference.origin
                        == "single_reader_constructed_semantic_rendering",
                "duplicate role row or changed reply provenance",
            )?;
            let [user] = input.messages.as_slice() else {
                return Err("expected exactly one released user message".into());
            };
            require(
                user.role == "user",
                "role input does not end in a user turn",
            )?;
            let prefix = codec.prefix(&user.content, &row.prompt_ids)?;
            let physical = match &row.site {
                Some(site) => match (&site.tokens, &site.original_ids) {
                    (Some(bounds), Some(ids)) => {
                        require(source_matches(&prefix, *bounds, ids), "changed role site")?;
                        true
                    }
                    (None, None) => false,
                    _ => return Err("incomplete original role site".into()),
                },
                None => false,
            };
            require(
                !row.licensed_requested_fact || physical,
                "licensed role address missing",
            )?;
            authentic += usize::from(row.origin == "authentic_opened_train");
            articles.insert(row.source_article_group_sha256.clone());
            let counts = statuses
                .entry((row.source_stance.clone(), row.licensed_requested_fact))
                .or_default();
            for section in [&mut packet, &mut *total, counts] {
                section.observe_prefix(&prefix, row.licensed_requested_fact, physical);
                codec.target(
                    &user.content,
                    &prefix,
                    &row.ordinary_reference.text,
                    &row.ordinary_reference.ids_with_eos,
                    section,
                );
            }
        }
        require(
            articles.is_disjoint(&all_articles),
            "role packet article reused",
        )?;
        packets.push(json!({
            "articles": articles.len(),
            "unchanged_natural_prompts": authentic,
            "constructed_prompts": expected - authentic,
            "counts": packet,
        }));
        all_articles.extend(articles);
    }
    Ok(json!({
        "articles": all_articles.len(),
        "packets": packets,
        "by_stance_and_license": statuses.into_iter().map(|((stance, licensed), counts)|
            json!({"stance":stance,"licensed":licensed,"counts":counts})
        ).collect::<Vec<_>>(),
    }))
}

fn verify_natural(codec: &Codec<'_>, directory: &Path, count: &mut Counts) -> Result<Value> {
    let inputs: Vec<NaturalInput> = json_lines(&directory.join("train-input.jsonl"))?;
    let truths: Vec<NaturalTruth> = json_lines(&directory.join("train-truth.jsonl"))?;
    let openings: Vec<NaturalOpening> = json_lines(&directory.join("train.openings.jsonl"))?;
    let gold: Vec<NaturalGold> = json_lines(&directory.join("train-gold.jsonl"))?;
    let truth = by_id(&truths, |row| row.case_id.as_str())?;
    let opened = by_id(&openings, |row| row.case_id.as_str())?;
    let spans = by_id(&gold, |row| row.case_id.as_str())?;
    require(
        inputs.len() == 294 && truth.len() == 294 && spans.len() == 294 && opened.len() == 302,
        "natural roster cardinality differs",
    )?;
    let mut natural_ids = BTreeSet::new();
    let mut articles = BTreeSet::new();
    let mut formatting_first = 0;
    let mut exact_source_body = 0;
    for input in inputs {
        let id = input.case_id.as_str();
        let row = truth.get(id).ok_or("unjoined natural truth")?;
        let opening = opened.get(id).ok_or("unjoined natural opening")?;
        let span = spans.get(id).ok_or("unjoined natural source bounds")?;
        require(
            natural_ids.insert(input.case_id.clone()),
            "duplicate natural row",
        )?;
        let prefix = codec.prefix(&input.text, &opening.ids)?;
        require(
            prefix.user == (opening.user[0]..opening.user[1]),
            "saved natural user range differs",
        )?;
        articles.insert(row.article.as_str());
        match (span.start, span.end, &row.source_ids, &row.span_text) {
            (Some(start), Some(end), Some(ids), Some(text)) => {
                require(
                    source_matches(&prefix, [start, end], ids),
                    "changed natural site",
                )?;
                let offset = row
                    .response_lexical_offset
                    .ok_or("missing natural span offset")?;
                let expected = row
                    .expected_ids
                    .as_deref()
                    .ok_or("missing supported reference")?;
                let body = suffix_body(
                    expected,
                    codec.protocol.eos_id,
                    codec.tokenizer.vocab_size(),
                )
                .ok_or("invalid natural response IDs")?;
                require(
                    offset <= 1 && body.get(offset..) == Some(ids.as_slice()),
                    "natural source differs from its detached reply interval",
                )?;
                formatting_first += usize::from(offset == 1);
                exact_source_body += usize::from(offset == 0);
                count.observe_prefix(&prefix, true, true);
                codec.target(&input.text, &prefix, text, expected, count);
            }
            (None, None, None, None) => {
                require(
                    row.expected_ids.as_ref().is_none_or(Vec::is_empty),
                    "unexpected target for unanswered natural row",
                )?;
                count.observe_prefix(&prefix, false, false);
                count.omitted_target_rows += 1;
            }
            _ => return Err("incomplete or inconsistent natural supervision".into()),
        }
    }
    Ok(json!({
        "articles": articles.len(),
        "additional_openings_without_admitted_labels": opened.len() - natural_ids.len(),
        "stored_source_body_exact": exact_source_body,
        "stored_body_starts_with_formatting_before_source": formatting_first,
        "counts": count,
    }))
}

fn verify_proposals(
    codec: &Codec<'_>,
    natural: &Path,
    proposals: &Path,
    output: &Path,
) -> Result<Value> {
    let roster: Vec<ProposedRoster> = json_file(&proposals.join("roster.json"))?;
    let replies: Vec<ProposedText> = json_file(&proposals.join("proposed.json"))?;
    let natural_inputs: Vec<NaturalInput> = json_lines(&natural.join("train-input.jsonl"))?;
    let natural_truths: Vec<NaturalTruth> = json_lines(&natural.join("train-truth.jsonl"))?;
    let natural_openings: Vec<NaturalOpening> = json_lines(&natural.join("train.openings.jsonl"))?;
    let inputs = by_id(&natural_inputs, |row| row.case_id.as_str())?;
    let truths = by_id(&natural_truths, |row| row.case_id.as_str())?;
    let openings = by_id(&natural_openings, |row| row.case_id.as_str())?;
    require(
        roster.len() == 38 && replies.len() == 38,
        "unexpected proposal roster",
    )?;
    let mut seen = BTreeSet::new();
    let mut ids = BTreeSet::new();
    let mut articles = BTreeMap::<&str, [usize; 2]>::new();
    let mut counts = [Counts::default(), Counts::default()];
    let mut derivatives = Vec::with_capacity(roster.len());
    for reply in replies {
        require(ids.insert(reply.id), "duplicate proposal number")?;
        let row = reply
            .id
            .checked_sub(1)
            .and_then(|index| roster.get(index))
            .ok_or("proposal ID is not an ordinal of the sealed roster")?;
        let key = row.case_id.as_str();
        let input = inputs
            .get(key)
            .ok_or("proposal user row is not in opened TRAIN")?;
        let truth = truths
            .get(key)
            .ok_or("proposal truth is not in opened TRAIN")?;
        let opening = openings
            .get(key)
            .ok_or("proposal opening is not in opened TRAIN")?;
        require(
            seen.insert(key)
                && row.prompt == input.text
                && row.article == truth.article
                && row.supported == truth.source_ids.is_some(),
            "proposal roster differs from sealed natural provenance",
        )?;
        let prefix = codec.prefix(&input.text, &opening.ids)?;
        require(
            prefix.user == (opening.user[0]..opening.user[1]),
            "changed proposal user bounds",
        )?;
        let document = codec.encoder.encode_document(&[
            Message {
                role: "user",
                content: &input.text,
            },
            Message {
                role: "assistant",
                content: &reply.reply,
            },
        ]);
        let target = document
            .tokens
            .strip_prefix(prefix.ids.as_slice())
            .ok_or("proposed reply changes the ordinary prompt prefix")?;
        let stratum = usize::from(row.supported);
        let count = &mut counts[stratum];
        let checks_before = count.all_reply_checks;
        count.observe_prefix(&prefix, row.supported, row.supported);
        codec.target(&input.text, &prefix, &reply.reply, target, count);
        articles.entry(row.article.as_str()).or_default()[stratum] += 1;
        let prefix_bytes = prefix
            .ids
            .iter()
            .flat_map(|id| id.to_le_bytes())
            .collect::<Vec<_>>();
        derivatives.push(json!({
            "id": reply.id,
            "case_id": key,
            "supported": row.supported,
            "prefix_sha256": hex::encode(Sha256::digest(prefix_bytes)),
            "prefix_ids": prefix.ids,
            "user_bounds": [prefix.user.start, prefix.user.end],
            "target_ids": target,
            "mechanically_admitted": count.all_reply_checks == checks_before + 1,
        }));
    }
    require(
        articles.len() == 19 && articles.values().all(|&counts| counts == [1, 1]),
        "expected one supported and one unsupported proposal per article",
    )?;
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(output)?;
    for row in derivatives {
        serde_json::to_writer(&mut file, &row)?;
        writeln!(file)?;
    }
    Ok(json!({
        "reference_provenance": "newly-authored renderings of already-opened natural cases",
        "semantic_admission_in_this_verifier": false,
        "articles_with_one_supported_and_one_unsupported_proposal": articles.len(),
        "proposed_supported": counts[1],
        "proposed_unsupported": counts[0],
    }))
}

fn main() -> Result<()> {
    let args: Vec<PathBuf> = env::args_os().skip(1).map(PathBuf::from).collect();
    let [tokenizer, role_first, role_second, natural, proposals, private_targets] = args.as_slice()
    else {
        return Err("expected TOKENIZER ROLE_FIRST_SLICE ROLE_SECOND_SLICE NATURAL_DIR PROPOSALS_DIR PRIVATE_TARGETS".into());
    };
    let bytes = fs::read(tokenizer)?;
    require(
        hex::encode(Sha256::digest(&bytes)) == TOKENIZER_SHA256,
        "unexpected tokenizer identity",
    )?;
    let tokenizer =
        ByteBpeTokenizer::from_tokenizer_json_bytes(&bytes).ok_or("invalid tokenizer")?;
    let protocol = DialogueProtocol::literal_roles_v2(&tokenizer)?;
    let codec = Codec {
        tokenizer: &tokenizer,
        protocol: &protocol,
        encoder: protocol.bind(&tokenizer)?,
    };
    require(
        protocol.bos_id == 0
            && protocol.eos_id == 1
            && protocol.unk_id == 2
            && tokenizer.vocab_size() == 4096,
        "unexpected P4 original-ID vocabulary",
    )?;
    let mut role_counts = Counts::default();
    let role = verify_roles(&codec, [role_first, role_second], &mut role_counts)?;
    let natural_result = verify_natural(&codec, natural, &mut Counts::default())?;
    let proposals = verify_proposals(&codec, natural, proposals, private_targets)?;
    println!(
        "{}",
        serde_json::to_string_pretty(&json!({
            "schema": "uor-r4.p4-full-reply-admission/1",
            "scope": "already-opened TRAIN; tokenizer and detached source-address checks only",
            "protocol": protocol.schema,
            "tokenizer_sha256": TOKENIZER_SHA256,
            "cap_including_eos": CAP,
            "role": role,
            "role_total": role_counts,
            "natural": natural_result,
            "proposals": proposals,
            "model_calls": 0,
            "gpu_calls": 0,
            "fresh_rows": 0,
        }))?
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terminal_is_a_single_eos_after_original_vocab_body() {
        assert_eq!(
            suffix_body(&[223, 4095, 1], 1, 4096),
            Some(&[223, 4095][..])
        );
        for malformed in [
            &[1][..],
            &[223, 1, 1],
            &[223, 1, 9],
            &[1, 9, 1],
            &[0, 1],
            &[2, 1],
            &[4096, 1],
            &[223],
        ] {
            assert_eq!(suffix_body(malformed, 1, 4096), None);
        }
    }

    #[test]
    fn original_source_range_cannot_escape_user_or_change_ids() {
        let prefix = Prefix {
            ids: vec![0, 11, 12, 17, 18],
            user: 1..4,
        };
        assert!(source_matches(&prefix, [1, 3], &[11, 12]));
        assert!(!source_matches(&prefix, [0, 2], &[0, 11]));
        assert!(!source_matches(&prefix, [3, 5], &[17, 18]));
        assert!(!source_matches(&prefix, [1, 3], &[12, 11]));
    }
}
