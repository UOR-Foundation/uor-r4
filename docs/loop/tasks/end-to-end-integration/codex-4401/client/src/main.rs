#![cfg_attr(not(feature = "physical"), forbid(unsafe_code))]

#[cfg(feature = "physical")]
mod physical;

use serde::{de::DeserializeOwned, Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    error::Error,
    fs::{self, OpenOptions},
    io::{BufWriter, Write},
    path::{Path, PathBuf},
    process::Command,
};
use uor_r4_tokenizer::ByteBpeTokenizer;

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const CAP: usize = 8;
const ROWS: usize = 64;
#[derive(Deserialize)]
struct Pin {
    path: PathBuf,
    sha256: String,
}

impl Pin {
    fn bytes(&self) -> Result<Vec<u8>> {
        pinned(&self.path, &self.sha256)
    }
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
struct Address {
    messages_sha256: String,
    prefix_u16le_sha256: String,
    token_index: usize,
    token_id: u16,
    byte_start: usize,
    byte_end: usize,
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Stop {
    Eos,
    Cap,
    InvalidBos,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
struct Boundary {
    tokens_seen: usize,
    carry_i32le_sha256: String,
    shift_hist_i32le_sha256: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
struct Core {
    emitted: Vec<u16>,
    stop: Stop,
    state_boundaries: Vec<Boundary>,
}

impl Core {
    fn decode(&self, tokenizer: &ByteBpeTokenizer) -> Vec<u8> {
        let count = self.emitted.len() - usize::from(self.stop != Stop::Cap);
        tokenizer.decode_bytes(
            &self.emitted[..count]
                .iter()
                .copied()
                .map(u32::from)
                .collect::<Vec<_>>(),
        )
    }

    fn check(&self, prefix_len: usize) -> Result<()> {
        let content = match self.stop {
            Stop::Eos if self.emitted.last() == Some(&1) => {
                self.emitted.split_last().map(|(_, ids)| ids)
            }
            Stop::InvalidBos if self.emitted.last() == Some(&0) => {
                self.emitted.split_last().map(|(_, ids)| ids)
            }
            Stop::Cap if self.emitted.len() == CAP => Some(self.emitted.as_slice()),
            _ => None,
        };
        require(
            self.emitted.len() <= CAP
                && content.is_some_and(|ids| {
                    ids.iter().all(|id| (2..4096).contains(id))
                        && self
                            .state_boundaries
                            .iter()
                            .map(|b| b.tokens_seen)
                            .eq(prefix_len..=prefix_len + ids.len())
                }),
            "invalid emission or recurrent trace",
        )
    }
}

#[derive(Debug, Deserialize, Eq, PartialEq, Serialize)]
struct Capture {
    pair_id: Option<usize>,
    first_self_fed_next_token: Option<u16>,
    id: usize,
    prefix_u16le_sha256: String,
    #[serde(flatten)]
    core: Core,
    response_bytes: Vec<u8>,
    vocabulary_proposal: u16,
    copy_source: Option<Address>,
    source_action: String,
}

#[derive(Deserialize)]
struct ChatTrace {
    prefix: Vec<u16>,
    prefix_u16le_sha256: String,
    checkpoint_sha256: String,
    manifest_sha256: String,
    tokenizer_sha256: String,
    max_tokens: usize,
    vocab_size: usize,
    bos_id: u16,
    eos_id: u16,
    vocabulary_proposal: Option<u16>,
    copy_source: Option<Address>,
    #[serde(flatten)]
    core: Core,
}

impl ChatTrace {
    fn opening_proposal(&self, supplied: bool) -> Result<u16> {
        match (supplied, self.vocabulary_proposal) {
            (true, Some(proposal)) => Ok(proposal),
            // The ordinary CLI omits the copy-specific tap. Its first
            // emitted proposal is the original stock proposal.
            (false, None) => self
                .core
                .emitted
                .first()
                .copied()
                .ok_or_else(|| "stock trace has no first proposal".into()),
            _ => Err("trace proposal tap disagrees with copy action".into()),
        }
    }
}

fn require(condition: bool, reason: &str) -> Result<()> {
    if condition {
        Ok(())
    } else {
        Err(reason.into())
    }
}

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn prefix_hash(prefix: &[u16]) -> String {
    let mut hash = Sha256::new();
    for id in prefix {
        hash.update(id.to_le_bytes());
    }
    format!("{:x}", hash.finalize())
}

fn pinned(path: &Path, sha: &str) -> Result<Vec<u8>> {
    let bytes = fs::read(path)?;
    require(
        digest(&bytes) == sha,
        &format!("SHA-256 mismatch for {}", path.display()),
    )?;
    Ok(bytes)
}

fn jsonl<T: DeserializeOwned>(bytes: &[u8]) -> Result<Vec<T>> {
    Ok(std::str::from_utf8(bytes)?
        .lines()
        .map(serde_json::from_str)
        .collect::<std::result::Result<_, _>>()?)
}

fn create(path: &Path) -> Result<BufWriter<fs::File>> {
    Ok(BufWriter::new(
        OpenOptions::new().create_new(true).write(true).open(path)?,
    ))
}

fn write_arm(path: &Path, captures: &[Capture]) -> Result<()> {
    let mut writer = create(path)?;
    for capture in captures {
        serde_json::to_writer(&mut writer, capture)?;
        writeln!(writer)?;
    }
    writer.flush()?;
    Ok(())
}

const TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const CUBIN: &str = "1fe03bac04c8b3b07e506c4e212a6cc70534a7ec1f5f619eeabcec14fac49df5";
const CHAT: &str = "5c6ea7a4f7213a278ff2160bd748365a2154a9794f98b6718830a89aa172ee8f";
const PARENT: &str = "2189f4baf2bb03d8ec7f36aff449bfb51606ea3ce81ea0504c687bdc0f876820";
const GPU: &str = "GPU-7c813ad0-2151-bb1d-5efb-a3340b9a6a41";
const MODELS: [&str; 3] = ["frozen", "true", "exchanged"];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Release {
    schema: String,
    client: Pin,
    chat: Pin,
    tokenizer: Pin,
    cubin: Pin,
    checkpoints: BTreeMap<String, Pin>,
    fit: Split,
    dev: Split,
    guard_projection: Pin,
    guard_messages_dir: PathBuf,
    guard_ordinary: Pin,
    guard_physical: Pin,
    gpu_uuid: String,
}

#[derive(Deserialize)]
struct Split {
    blind: Pin,
    truth: Pin,
}

#[derive(Deserialize)]
struct BlindRow {
    case_id: usize,
    pair_id: usize,
    messages: Vec<Turn>,
}

#[derive(Serialize, Deserialize)]
struct Turn {
    role: String,
    content: String,
}

#[derive(Deserialize)]
struct Truth {
    case_id: usize,
    pair_id: usize,
    source_message: usize,
    source_token_start: usize,
    source_token_end: usize,
    source_byte_start: usize,
    source_byte_end: usize,
    opening_ids: Vec<u16>,
}

#[derive(Deserialize)]
struct GuardRow {
    id: usize,
    prefix: Vec<u16>,
    messages: String,
    messages_sha256: String,
}

#[derive(Deserialize)]
struct StockTape {
    rows: Vec<StockRow>,
}

#[derive(Deserialize)]
struct StockRow {
    id: usize,
    prefix_u16le_sha256: String,
    response_bytes: Vec<u8>,
    #[serde(flatten)]
    core: Core,
}

struct Row {
    id: usize,
    pair_id: Option<usize>,
    messages: Vec<u8>,
    prefix: Vec<u16>,
    address: Option<Address>,
}

impl Row {
    fn capture(
        &self,
        core: Core,
        proposal: u16,
        address: Option<Address>,
        tok: &ByteBpeTokenizer,
    ) -> Result<Capture> {
        core.check(self.prefix.len())?;
        let first = address.as_ref().map_or(proposal, |copy| copy.token_id);
        require(
            core.emitted.first() == Some(&first) && proposal < 4096,
            "invalid opening proposal",
        )?;
        Ok(Capture {
            id: self.id,
            pair_id: self.pair_id,
            prefix_u16le_sha256: prefix_hash(&self.prefix),
            response_bytes: core.decode(tok),
            vocabulary_proposal: proposal,
            first_self_fed_next_token: core.emitted.get(1).copied(),
            source_action: if address.is_some() { "copy" } else { "absent" }.into(),
            copy_source: address,
            core,
        })
    }
}

struct Plan {
    release: Release,
    tokenizer: ByteBpeTokenizer,
    cohorts: [(&'static str, Vec<Row>); 3],
}

fn encode(
    encoder: &uor_r4_tokenizer::dialogue::DialogueEncoder<'_>,
    turns: &[Turn],
) -> Result<(Vec<u16>, std::ops::Range<usize>)> {
    use uor_r4_tokenizer::dialogue::Message;
    require(
        !turns.is_empty()
            && turns.len() % 2 == 1
            && turns.iter().enumerate().all(|(index, turn)| {
                turn.role == if index % 2 == 0 { "user" } else { "assistant" }
            }),
        "invalid literal user/assistant history",
    )?;
    let messages = turns
        .iter()
        .map(|turn| Message {
            role: &turn.role,
            content: &turn.content,
        })
        .collect::<Vec<_>>();
    let (encoded, user_range) = encoder.encode_assistant_prefix_with_user_range(&messages);
    require(
        encoded.emitted_turns == turns.len()
            && encoded.special_token_occurrences == 0
            && (2..=4096 - CAP - 1).contains(&encoded.tokens.len())
            && encoded.tokens.first() == Some(&0)
            && encoded.tokens[1..].iter().all(|id| (1..4096).contains(id)),
        "invalid V2 prefix",
    )?;
    Ok((
        encoded.tokens.into_iter().map(|id| id as u16).collect(),
        user_range.ok_or("missing current user token range")?,
    ))
}

fn split(
    split: &Split,
    encoder: &uor_r4_tokenizer::dialogue::DialogueEncoder<'_>,
    tokenizer: &ByteBpeTokenizer,
) -> Result<Vec<Row>> {
    let blind: Vec<BlindRow> = jsonl(&split.blind.bytes()?)?;
    let truth: Vec<Truth> = jsonl(&split.truth.bytes()?)?;
    let choices: BTreeMap<_, _> = truth.iter().map(|row| (row.case_id, row)).collect();
    let mut seen = std::collections::BTreeSet::new();
    require(
        !blind.is_empty() && blind.len() == truth.len() && truth.len() == choices.len(),
        "invalid new roster count",
    )?;
    blind
        .into_iter()
        .map(|blind| {
            let gold = choices.get(&blind.case_id).ok_or("unpaired truth row")?;
            let (prefix, user_range) = encode(encoder, &blind.messages)?;
            let messages = serde_json::to_vec(&blind.messages)?;
            let [token_id] = gold.opening_ids.as_slice() else {
                return Err("supplied opening must be exactly one original token".into());
            };
            require(
                seen.insert(blind.case_id)
                    && blind.pair_id == gold.pair_id
                    && gold.source_message == blind.messages.len() - 1
                    && user_range.contains(&gold.source_token_start)
                    && gold.source_token_start.checked_add(1) == Some(gold.source_token_end)
                    && prefix.get(gold.source_token_start) == Some(token_id)
                    && *token_id > 1
                    && gold.source_byte_start < gold.source_byte_end
                    && gold.source_byte_end <= blind.messages[gold.source_message].content.len(),
                &format!("wrong source/roster identity for {}", blind.case_id),
            )?;
            let user = blind.messages[gold.source_message].content.as_bytes();
            let framed = tokenizer.decode_bytes(
                &prefix[user_range.start..user_range.end]
                    .iter()
                    .copied()
                    .map(u32::from)
                    .collect::<Vec<_>>(),
            );
            let framed_start = tokenizer
                .decode_bytes(
                    &prefix[user_range.start..gold.source_token_start]
                        .iter()
                        .copied()
                        .map(u32::from)
                        .collect::<Vec<_>>(),
                )
                .len();
            let framed_end = framed_start + tokenizer.decode_bytes(&[u32::from(*token_id)]).len();
            require(
                framed.strip_prefix(b" ") == Some(user)
                    && gold.source_byte_start == framed_start.saturating_sub(1)
                    && gold.source_byte_end == framed_end.saturating_sub(1),
                &format!("wrong original byte span for {}", blind.case_id),
            )?;
            let address = Address {
                messages_sha256: digest(&messages),
                prefix_u16le_sha256: prefix_hash(&prefix),
                token_index: gold.source_token_start,
                token_id: *token_id,
                byte_start: gold.source_byte_start,
                byte_end: gold.source_byte_end,
            };
            Ok(Row {
                id: blind.case_id,
                pair_id: Some(blind.pair_id),
                messages,
                prefix,
                address: Some(address),
            })
        })
        .collect()
}

impl Plan {
    fn load(release: Release) -> Result<Self> {
        require(
            release.schema == "uor-r4.4401-client/1"
                && release.chat.sha256 == CHAT
                && release.cubin.sha256 == CUBIN
                && release.tokenizer.sha256 == TOKENIZER
                && release.gpu_uuid == GPU
                && release.checkpoints.len() == MODELS.len()
                && MODELS
                    .iter()
                    .all(|arm| release.checkpoints.contains_key(*arm))
                && release.checkpoints["frozen"].sha256 == PARENT
                && release.guard_projection.sha256
                    == "da4d9a70d20fa510cb06e11c0e0f02f728e64dea6dd1faae4ac181fceb0585d8"
                && release.guard_ordinary.sha256
                    == "d1e4492d2e004bf1e742e34dc17821b594be38d10700e4a08f4723b11d5de7c0"
                && release.guard_physical.sha256
                    == "97510d877eb75464e3316262d236949f677f3b37a225fc64c7e5f68e213a3f7f",
            "wrong finality client release",
        )?;
        pinned(&std::env::current_exe()?, &release.client.sha256)?;
        release.chat.bytes()?;
        release.cubin.bytes()?;
        let tokenizer = ByteBpeTokenizer::from_tokenizer_json_bytes(&release.tokenizer.bytes()?)
            .ok_or("invalid pinned tokenizer")?;
        let protocol = uor_r4_tokenizer::dialogue::DialogueProtocol::literal_roles_v2(&tokenizer)?;
        let encoder = protocol.bind(&tokenizer)?;
        let fit = split(&release.fit, &encoder, &tokenizer)?;
        let dev = split(&release.dev, &encoder, &tokenizer)?;
        let fit_ids: std::collections::BTreeSet<_> = fit.iter().map(|row| row.id).collect();
        require(
            dev.iter().all(|row| !fit_ids.contains(&row.id)),
            "overlapping fit and dev row IDs",
        )?;
        let guard_rows: Vec<GuardRow> = jsonl(&release.guard_projection.bytes()?)?;
        require(guard_rows.len() == ROWS, "wrong archived guard count")?;
        let guard = guard_rows
            .into_iter()
            .enumerate()
            .map(|(index, row)| {
                require(
                    index == row.id && row.messages == format!("{index:03}.json"),
                    "invalid archived guard row identity",
                )?;
                let messages = pinned(
                    &release.guard_messages_dir.join(row.messages),
                    &row.messages_sha256,
                )?;
                require(
                    encode(&encoder, &serde_json::from_slice::<Vec<Turn>>(&messages)?)?.0
                        == row.prefix,
                    "archived guard prefix changed",
                )?;
                Ok(Row {
                    id: row.id,
                    pair_id: None,
                    messages,
                    prefix: row.prefix,
                    address: None,
                })
            })
            .collect::<Result<Vec<_>>>()?;
        Ok(Self {
            release,
            tokenizer,
            cohorts: [("fit", fit), ("dev", dev), ("guard", guard)],
        })
    }

    fn check_guard(pin: &Pin, observed: &[Capture]) -> Result<()> {
        let stock: StockTape = serde_json::from_slice(&pin.bytes()?)?;
        require(
            stock.rows.len() == observed.len(),
            "wrong archived guard tape length",
        )?;
        for (prior, current) in stock.rows.iter().zip(observed) {
            require(
                prior.id == current.id
                    && prior.prefix_u16le_sha256 == current.prefix_u16le_sha256
                    && prior.response_bytes == current.response_bytes
                    && prior.core == current.core,
                &format!("archived 4398 true guard differs at {}", current.id),
            )?;
        }
        Ok(())
    }

    fn ordinary(&self, output: &Path) -> Result<()> {
        fs::create_dir(output)?;
        for arm in MODELS {
            let checkpoint = &self.release.checkpoints[arm];
            checkpoint.bytes()?;
            let manifest = serde_json::to_vec(&serde_json::json!({
                "schema": "uor-r4.butterfly-v4-chat/1",
                "checkpoint_sha256": checkpoint.sha256,
                "tokenizer_sha256": TOKENIZER,
                "dialogue_protocol": 2,
                "vocab_size": 4096,
                "bos_id": 0,
                "eos_id": 1,
            }))?;
            let manifest_pin = digest(&manifest);
            let manifest_path = output.join(format!("{arm}-manifest.json"));
            fs::write(&manifest_path, manifest)?;
            for (cohort, rows) in &self.cohorts {
                for action in actions(cohort) {
                    let stem = format!("{arm}-{cohort}-{action}");
                    let details = output.join(&stem);
                    fs::create_dir(&details)?;
                    let mut captures = Vec::with_capacity(rows.len());
                    for row in rows {
                        let message_path = details.join(format!("{}.messages.json", row.id));
                        fs::write(&message_path, &row.messages)?;
                        let trace_path = details.join(format!("{}.trace.json", row.id));
                        let mut command = Command::new(&self.release.chat.path);
                        command
                            .arg("--butterfly-v4")
                            .arg(&manifest_path)
                            .arg(&manifest_pin)
                            .arg(&checkpoint.path)
                            .arg(&self.release.tokenizer.path)
                            .arg(message_path)
                            .arg(CAP.to_string())
                            .arg("--trace")
                            .arg(&trace_path);
                        let address = if *action == "supplied" {
                            let address = row.address.as_ref().ok_or("supplied opening missing")?;
                            let copy_path = details.join(format!("{}.address.json", row.id));
                            fs::write(&copy_path, serde_json::to_vec(address)?)?;
                            command.arg("--copy-source").arg(copy_path);
                            Some(address.clone())
                        } else {
                            None
                        };
                        let result = command.output()?;
                        let trace: ChatTrace =
                            serde_json::from_slice(&fs::read(&trace_path).map_err(|err| {
                                format!(
                                    "{stem}/{}: {err}; {}",
                                    row.id,
                                    String::from_utf8_lossy(&result.stderr)
                                )
                            })?)?;
                        let termination = match trace.core.stop {
                            Stop::Eos => (Some(0), b"stop=eos\n".as_slice()),
                            Stop::Cap => (Some(0), b"stop=cap\n".as_slice()),
                            Stop::InvalidBos => (Some(1), b"stop=invalid_bos\n".as_slice()),
                        };
                        require(
                            (result.status.code(), result.stderr.as_slice()) == termination
                                && trace.prefix == row.prefix
                                && trace.prefix_u16le_sha256 == prefix_hash(&row.prefix)
                                && trace.checkpoint_sha256 == checkpoint.sha256
                                && trace.manifest_sha256 == manifest_pin
                                && trace.tokenizer_sha256 == TOKENIZER
                                && trace.max_tokens == CAP
                                && (trace.vocab_size, trace.bos_id, trace.eos_id) == (4096, 0, 1)
                                && trace.copy_source == address,
                            &format!(
                                "ordinary provenance, source action or stop differs for {stem}/{}",
                                row.id
                            ),
                        )?;
                        let proposal = trace
                            .opening_proposal(address.is_some())
                            .map_err(|error| format!("{stem}/{}: {error}", row.id))?;
                        let capture =
                            row.capture(trace.core, proposal, address, &self.tokenizer)?;
                        require(
                            capture.response_bytes == result.stdout,
                            "CLI stdout disagrees with original IDs",
                        )?;
                        captures.push(capture);
                    }
                    if arm == "frozen" && *cohort == "guard" {
                        Self::check_guard(&self.release.guard_ordinary, &captures)?;
                    }
                    write_arm(&output.join(format!("{stem}.jsonl")), &captures)?;
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stock_and_supplied_trace_taps() -> Result<()> {
        let mut value = serde_json::json!({
            "prefix": [0, 2],
            "prefix_u16le_sha256": "",
            "checkpoint_sha256": "",
            "manifest_sha256": "",
            "tokenizer_sha256": "",
            "max_tokens": 8,
            "vocab_size": 4096,
            "bos_id": 0,
            "eos_id": 1,
            "emitted": [677, 1],
            "stop": "eos",
            "state_boundaries": [],
        });
        let stock: ChatTrace = serde_json::from_value(value.clone())?;
        assert_eq!(stock.opening_proposal(false)?, 677);
        assert!(stock.opening_proposal(true).is_err());
        value["vocabulary_proposal"] = 924.into();
        let supplied: ChatTrace = serde_json::from_value(value)?;
        assert_eq!(supplied.opening_proposal(true)?, 924);
        assert!(supplied.opening_proposal(false).is_err());
        Ok(())
    }
}

fn actions(cohort: &str) -> &[&str] {
    if cohort == "guard" {
        &["unassisted"]
    } else {
        &["unassisted", "supplied"]
    }
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [mode, release, sha, output, rest @ ..] = args.as_slice() else {
        return Err("expected MODE RELEASE RELEASE_SHA256 OUTPUT [ORDINARY]".into());
    };
    let plan = Plan::load(serde_json::from_slice(&pinned(Path::new(release), sha)?)?)?;
    let output = Path::new(output);
    match (mode.as_str(), rest) {
        ("preflight", []) => {
            for checkpoint in plan.release.checkpoints.values() {
                checkpoint.bytes()?;
            }
            plan.release.guard_ordinary.bytes()?;
            plan.release.guard_physical.bytes()?;
            let counts: BTreeMap<_, _> = plan
                .cohorts
                .iter()
                .map(|(name, rows)| (*name, rows.len()))
                .collect();
            let mut writer = create(output)?;
            serde_json::to_writer_pretty(&mut writer, &counts)?;
            writeln!(writer)?;
            writer.flush()?;
            Ok(())
        }
        ("ordinary", []) => plan.ordinary(output),
        #[cfg(feature = "physical")]
        ("physical", [ordinary]) => plan.physical(output, Path::new(ordinary)),
        _ => Err("invalid mode or argument count".into()),
    }
}
