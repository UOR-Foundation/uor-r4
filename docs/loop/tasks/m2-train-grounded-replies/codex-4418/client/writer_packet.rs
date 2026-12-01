//! Host ingestion for the pinned 4417 reply writer packet.
//! The internal loader has no truth argument or target path.

use serde::{de::DeserializeOwned, Deserialize};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Read,
    ops::Range,
    path::Path,
};
use uor_r4_tokenizer::{
    dialogue::{DialogueEncoder, DialogueProtocol, Message},
    ByteBpeTokenizer,
};

pub const FIT_INPUT_SHA256: &str =
    "6e15614ff0039ce788d89858c7ec6c10f85c192c04606b46b136f6bdbcf060d8";
pub const FIT_TRUTH_SHA256: &str =
    "696c59fbb0c3f0873b0b22861988e794b72bbf0d99b55e7f4007732a8dbfd9e1";
pub const INTERNAL_INPUT_SHA256: &str =
    "acc068daccf52efd6cd689223f869988d31635008eb4606d92a405562de526a8";
pub const TOKENIZER_SHA256: &str =
    "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
pub const FIT_ROWS: usize = 36;
pub const FIT_STEPS: usize = 670;
pub const INTERNAL_ROWS: usize = 8;
pub const EPOCHS: u32 = 8;
pub const SEEDS: [u32; 2] = [441600, 441601];

const VOCAB: usize = 4096;
const CONTEXT: usize = 2048;
const EOS: u16 = 1;
const CAP: usize = 32;
const MAX_FILE_BYTES: usize = 4 << 20;

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Clone, Copy)]
pub struct Pin<'a> {
    pub path: &'a Path,
    pub sha256: &'a str,
}

pub struct PacketReader<'a> {
    tokenizer: &'a ByteBpeTokenizer,
    encoder: DialogueEncoder<'a>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct InputTape {
    pub rows: Vec<InputRow>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct InputRow {
    pub id: String,
    pub prefix: Vec<u16>,
    pub user: Range<usize>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct FitTape {
    pub input: InputTape,
    pub truth: Vec<FitTruth>,
    pub steps: Vec<FitStep>,
}

#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct FitTruth {
    pub case_id: String,
    pub id: String,
    pub pair: usize,
    pub supported: bool,
    pub target_ids: Vec<u16>,
    pub variant: Variant,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd)]
#[serde(rename_all = "snake_case")]
pub enum Variant {
    Original,
    ConstructedEdit,
}

impl Variant {
    fn label(self) -> &'static str {
        match self {
            Self::Original => "original",
            Self::ConstructedEdit => "constructed_edit",
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct FitStep {
    pub row_index: usize,
    pub prefix: Vec<u16>,
    pub target: u16,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Blind {
    id: String,
    messages: Vec<LiteralMessage>,
    prefix_ids: Vec<u16>,
    prefix_sha256: String,
    user_bounds: [usize; 2],
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LiteralMessage {
    role: String,
    content: String,
}

impl<'a> PacketReader<'a> {
    pub fn new(tokenizer: &'a ByteBpeTokenizer) -> Result<Self> {
        let protocol = DialogueProtocol::literal_roles_v2(tokenizer)?;
        require(
            [protocol.bos_id, protocol.eos_id, protocol.unk_id] == [0, 1, 2]
                && tokenizer.vocab_size() == VOCAB,
            "wrong protocol-2 original-ID vocabulary",
        )?;
        let encoder = protocol.bind(tokenizer)?;
        Ok(Self { tokenizer, encoder })
    }

    pub fn load_fit(&self, input_pin: Pin<'_>, truth_pin: Pin<'_>) -> Result<FitTape> {
        let input_bytes = read_pin(input_pin, FIT_INPUT_SHA256)?;
        let truth_bytes = read_pin(truth_pin, FIT_TRUTH_SHA256)?;
        let (input, messages) = self.parse_input(&input_bytes, FIT_ROWS)?;
        let truth = self.join_truth(&input, &messages, &truth_bytes)?;
        let mut steps = Vec::with_capacity(FIT_STEPS);
        for (row_index, (blind, labels)) in input.rows.iter().zip(&truth).enumerate() {
            let mut prefix = blind.prefix.clone();
            for &target in &labels.target_ids {
                steps.push(FitStep {
                    row_index,
                    prefix: prefix.clone(),
                    target,
                });
                prefix.push(target);
            }
        }
        require(
            steps.len() == FIT_STEPS
                && steps.iter().filter(|step| step.target == EOS).count() == FIT_ROWS,
            "fit target and terminal count does not match the seal",
        )?;
        Ok(FitTape {
            input,
            truth,
            steps,
        })
    }

    pub fn load_internal_input(&self, input_pin: Pin<'_>) -> Result<InputTape> {
        let bytes = read_pin(input_pin, INTERNAL_INPUT_SHA256)?;
        self.parse_input(&bytes, INTERNAL_ROWS)
            .map(|(tape, _)| tape)
    }

    fn parse_input(
        &self,
        bytes: &[u8],
        expected: usize,
    ) -> Result<(InputTape, Vec<LiteralMessage>)> {
        let rows: Vec<Blind> = json_lines(bytes)?;
        require(rows.len() == expected, "unexpected blind row count")?;
        let mut dedup = BTreeSet::new();
        let mut input = Vec::with_capacity(rows.len());
        let mut messages = Vec::with_capacity(rows.len());
        for row in rows {
            require(
                canonical_digest(&row.id) && dedup.insert(row.id.clone()),
                "bad or duplicate blind ID",
            )?;
            require(
                row.prefix_ids.first() == Some(&0)
                    && row.prefix_ids.len() + CAP <= CONTEXT
                    && row.prefix_ids[1..]
                        .iter()
                        .all(|&id| (3..VOCAB as u16).contains(&id))
                    && row.prefix_sha256 == prefix_sha(&row.prefix_ids),
                "invalid protocol-2 prefix IDs or prefix digest",
            )?;
            let [message] = <[LiteralMessage; 1]>::try_from(row.messages)
                .map_err(|_| "expected one ordinary user message")?;
            require(message.role == "user", "expected a literal user role")?;
            let encoded = self.encoder.encode_assistant_prefix(&[Message {
                role: "user",
                content: &message.content,
            }]);
            let opening = self
                .encoder
                .encode_single_user_opening(&message.content)
                .ok_or("ordinary user message is invalid")?;
            let user = opening.user_range();
            require(
                encoded.emitted_turns == 1
                    && encoded.special_token_occurrences == 0
                    && encoded.response_mask.iter().all(|&bit| bit == 0)
                    && encoded.tokens == opening.tokens()
                    && encoded.tokens.iter().copied().eq(row
                        .prefix_ids
                        .iter()
                        .copied()
                        .map(u32::from))
                    && [user.start, user.end] == row.user_bounds,
                "literal protocol-2 re-encoding or current-user bounds differ",
            )?;
            input.push(InputRow {
                id: row.id,
                prefix: row.prefix_ids,
                user,
            });
            messages.push(message);
        }
        Ok((InputTape { rows: input }, messages))
    }

    fn join_truth(
        &self,
        input: &InputTape,
        messages: &[LiteralMessage],
        bytes: &[u8],
    ) -> Result<Vec<FitTruth>> {
        let mut labels = BTreeMap::new();
        for row in json_lines::<FitTruth>(bytes)? {
            require(
                !row.case_id.is_empty()
                    && !row.case_id.as_bytes().contains(&0)
                    && row.id == row_id(&row.case_id, row.variant)
                    && valid_target(&row.target_ids),
                "invalid fit truth identity or original-ID suffix",
            )?;
            require(
                labels.insert(row.id.clone(), row).is_none(),
                "duplicate fit truth ID",
            )?;
        }
        require(labels.len() == FIT_ROWS, "unexpected fit truth roster")?;
        let mut truth = Vec::with_capacity(FIT_ROWS);
        for (blind, message) in input.rows.iter().zip(messages) {
            let labels_row = labels
                .remove(&blind.id)
                .ok_or("missing fit target for a blind row")?;
            self.round_trip_target(message, blind, &labels_row.target_ids)?;
            truth.push(labels_row);
        }
        require(
            labels.is_empty()
                && truth.iter().filter(|row| row.supported).count() == 18
                && truth.iter().filter(|row| !row.supported).count() == 18,
            "unexpected licensed and qualified fit strata",
        )?;
        validate_pairs(&truth)?;
        Ok(truth)
    }

    fn round_trip_target(
        &self,
        message: &LiteralMessage,
        blind: &InputRow,
        ids: &[u16],
    ) -> Result<()> {
        let body: Vec<_> = ids[..ids.len() - 1]
            .iter()
            .copied()
            .map(u32::from)
            .collect();
        let bytes = self.tokenizer.decode_bytes(&body);
        let text = std::str::from_utf8(&bytes)?
            .strip_prefix(' ')
            .ok_or("response lacks protocol spacing")?;
        require(
            text.chars().any(char::is_alphanumeric),
            "empty qualified or supported response",
        )?;
        let document = self.encoder.encode_document(&[
            Message {
                role: "user",
                content: &message.content,
            },
            Message {
                role: "assistant",
                content: text,
            },
        ]);
        let split = blind.prefix.len();
        require(
            document.emitted_turns == 2
                && document.special_token_occurrences == 0
                && document.response_mask.len() == document.tokens.len()
                && document
                    .response_mask
                    .iter()
                    .enumerate()
                    .all(|(i, &bit)| bit == u8::from(i >= split))
                && document.tokens.iter().copied().eq(blind
                    .prefix
                    .iter()
                    .chain(ids)
                    .copied()
                    .map(u32::from)),
            "fit reply failed ordinary protocol-2 prefix and original-ID suffix replay",
        )
    }
}

impl FitTape {
    /// The existing 4414 schedule hashes seed, epoch and flattened target index.
    pub fn orders(&self, seed: u32) -> Result<Vec<Vec<u32>>> {
        require(
            SEEDS.contains(&seed) && self.steps.len() == FIT_STEPS,
            "unregistered writer seed or step count",
        )?;
        Ok((0..EPOCHS)
            .map(|epoch| schedule(seed, epoch, FIT_STEPS as u32))
            .collect())
    }
}

pub fn load_tokenizer(path: &Path) -> Result<ByteBpeTokenizer> {
    let bytes = read_pin(
        Pin {
            path,
            sha256: TOKENIZER_SHA256,
        },
        TOKENIZER_SHA256,
    )?;
    ByteBpeTokenizer::from_tokenizer_json_bytes(&bytes)
        .ok_or_else(|| "invalid tokenizer JSON".into())
}

fn schedule(seed: u32, epoch: u32, steps: u32) -> Vec<u32> {
    let mut indices: Vec<_> = (0..steps).collect();
    indices.sort_by_cached_key(|&index| {
        let mut sha = Sha256::new();
        for word in [seed, epoch, index] {
            sha.update(word.to_le_bytes());
        }
        (<[u8; 32]>::from(sha.finalize()), index)
    });
    indices
}

fn validate_pairs(rows: &[FitTruth]) -> Result<()> {
    let mut pairs = BTreeMap::new();
    let mut cases = BTreeMap::new();
    for row in rows {
        require(
            *cases
                .entry(row.case_id.as_str())
                .or_insert((row.pair, row.supported))
                == (row.pair, row.supported),
            "fit case crosses article pair or support status",
        )?;
        require(
            pairs
                .entry(row.pair)
                .or_insert_with(BTreeMap::new)
                .insert((row.supported, row.variant), row)
                .is_none(),
            "duplicate passage version in a fit pair",
        )?;
    }
    require(
        pairs.len() == 9 && cases.len() == 18,
        "unexpected fit pairs or underlying cases",
    )?;
    for pair in pairs.values() {
        for supported in [false, true] {
            let original = pair
                .get(&(supported, Variant::Original))
                .ok_or("missing original fit target")?;
            let edited = pair
                .get(&(supported, Variant::ConstructedEdit))
                .ok_or("missing edited fit target")?;
            require(
                original.case_id == edited.case_id
                    && (original.target_ids != edited.target_ids) == supported,
                "fit target changed under the wrong passage intervention",
            )?;
        }
    }
    Ok(())
}

fn valid_target(ids: &[u16]) -> bool {
    (2..=CAP).contains(&ids.len())
        && ids.last() == Some(&EOS)
        && ids[..ids.len() - 1]
            .iter()
            .all(|&id| (3..VOCAB as u16).contains(&id))
}

fn require(condition: bool, reason: &str) -> Result<()> {
    if condition {
        Ok(())
    } else {
        Err(reason.into())
    }
}

fn read_pin(pin: Pin<'_>, expected: &str) -> Result<Vec<u8>> {
    require(
        pin.sha256 == expected,
        "pin does not match the registered packet member",
    )?;
    let mut bytes = Vec::new();
    fs::File::open(pin.path)?
        .take((MAX_FILE_BYTES + 1) as u64)
        .read_to_end(&mut bytes)?;
    require(
        bytes.len() <= MAX_FILE_BYTES,
        "registered packet member exceeds host byte bound",
    )?;
    require(
        hex::encode(Sha256::digest(&bytes)) == expected,
        "registered packet member checksum differs",
    )?;
    Ok(bytes)
}

fn canonical_digest(text: &str) -> bool {
    text.len() == 64
        && text
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn prefix_sha(ids: &[u16]) -> String {
    let mut sha = Sha256::new();
    for &id in ids {
        sha.update(u32::from(id).to_le_bytes());
    }
    hex::encode(sha.finalize())
}

fn row_id(case: &str, variant: Variant) -> String {
    hex::encode(Sha256::digest(format!(
        "uor-r4.p4-writer-packet/1\0{case}\0{}",
        variant.label()
    )))
}

fn json_lines<T: DeserializeOwned>(bytes: &[u8]) -> Result<Vec<T>> {
    require(
        bytes.last() == Some(&b'\n'),
        "JSONL member must end in newline",
    )?;
    std::str::from_utf8(bytes)?
        .lines()
        .map(|line| Ok(serde_json::from_str(line)?))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wire_types_reject_unknown_fields_and_bad_terminals() {
        let wrong_blind = br#"{"id":"x","messages":[],"prefix_ids":[],"prefix_sha256":"x","user_bounds":[0,0],"target_ids":[]}"#;
        assert!(serde_json::from_slice::<Blind>(wrong_blind).is_err());
        let wrong_truth = br#"{"id":"x","case_id":"a","pair":0,"supported":true,"target_ids":[3,1],"variant":"original","question":"x"}"#;
        assert!(serde_json::from_slice::<FitTruth>(wrong_truth).is_err());
        let wrong_message = br#"{"role":"user","content":"x","answer":"y"}"#;
        assert!(serde_json::from_slice::<LiteralMessage>(wrong_message).is_err());
        assert!(valid_target(&[4095, 1]));
        for corrupt in [
            &[1][..],
            &[3, 1, 1],
            &[3, 1, 8],
            &[4096, 1],
            &[0, 1],
            &[2, 1],
        ] {
            assert!(!valid_target(corrupt));
        }
        assert!(!valid_target(&[3; 33]));
    }

    #[test]
    fn frozen_orders_are_deterministic_complete_and_seeded() {
        let first = schedule(SEEDS[0], 0, FIT_STEPS as u32);
        assert_eq!(first, schedule(SEEDS[0], 0, FIT_STEPS as u32));
        assert_ne!(first, schedule(SEEDS[1], 0, FIT_STEPS as u32));
        assert_ne!(first, schedule(SEEDS[0], 1, FIT_STEPS as u32));
        for seed in SEEDS {
            for epoch in 0..EPOCHS {
                let mut indices = schedule(seed, epoch, FIT_STEPS as u32);
                indices.sort_unstable();
                assert!(indices.into_iter().eq(0..FIT_STEPS as u32));
            }
        }
    }

    #[test]
    fn a_truth_pin_cannot_be_used_as_an_internal_input_pin() {
        let rejected = read_pin(
            Pin {
                path: Path::new("/dev/null"),
                sha256: FIT_TRUTH_SHA256,
            },
            INTERNAL_INPUT_SHA256,
        );
        assert!(rejected
            .unwrap_err()
            .to_string()
            .contains("registered packet member"));
    }
}
