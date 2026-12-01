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
const CHECKPOINT: &str = "2189f4baf2bb03d8ec7f36aff449bfb51606ea3ce81ea0504c687bdc0f876820";
const TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const CUBIN: &str = "1fe03bac04c8b3b07e506c4e212a6cc70534a7ec1f5f619eeabcec14fac49df5";
const STOCK: &str = "d1e4492d2e004bf1e742e34dc17821b594be38d10700e4a08f4723b11d5de7c0";
const ARMS: [&str; 6] = [
    "aligned",
    "exchanged",
    "frozen",
    "correct",
    "partner",
    "absent",
];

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

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Release {
    schema: String,
    client: Pin,
    chat: Pin,
    checkpoint: Pin,
    tokenizer: Pin,
    cubin: Pin,
    stock_capture: Pin,
    blind: Pin,
    grade: Pin,
    aligned: Pin,
    exchanged: Pin,
    frozen: Pin,
    messages_dir: PathBuf,
    gpu_uuid: String,
}

#[derive(Deserialize)]
struct Row {
    id: usize,
    prefix: Vec<u16>,
    messages: String,
    messages_sha256: String,
    sites: Vec<Site>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
struct Site {
    token_index: usize,
    token_id: u16,
    byte_start: usize,
    byte_end: usize,
    segment: usize,
}

#[derive(Deserialize)]
struct Selection {
    id: usize,
    strict: bool,
    token_index: Option<usize>,
    token_id: Option<u16>,
    byte_start: Option<usize>,
    byte_end: Option<usize>,
    segment: Option<usize>,
}

impl Selection {
    fn site(&self, row: &Row) -> Result<Option<Site>> {
        require(self.id == row.id, "learned row ID does not match prompt")?;
        match (
            self.strict,
            self.token_index,
            self.token_id,
            self.byte_start,
            self.byte_end,
            &self.segment,
        ) {
            (false, None, None, None, None, None) => Ok(None),
            (
                true,
                Some(token_index),
                Some(token_id),
                Some(byte_start),
                Some(byte_end),
                Some(segment),
            ) => {
                let site = Site {
                    token_index,
                    token_id,
                    byte_start,
                    byte_end,
                    segment: *segment,
                };
                require(
                    row.sites.contains(&site),
                    "learned source is not an admitted original site",
                )?;
                Ok(Some(site))
            }
            _ => Err("inconsistent learned selection".into()),
        }
    }
}

#[derive(Deserialize)]
struct Occurrence {
    token_start: Option<usize>,
}

#[derive(Deserialize)]
struct GradeRow {
    id: usize,
    gold: Occurrence,
    partner: Occurrence,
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

impl Address {
    fn from_site(row: &Row, site: &Site) -> Result<Self> {
        require(
            row.prefix.get(site.token_index) == Some(&site.token_id)
                && site.token_id > 1
                && site.byte_start < site.byte_end,
            "original source does not match encoded prompt",
        )?;
        Ok(Self {
            messages_sha256: row.messages_sha256.clone(),
            prefix_u16le_sha256: prefix_hash(&row.prefix),
            token_index: site.token_index,
            token_id: site.token_id,
            byte_start: site.byte_start,
            byte_end: site.byte_end,
        })
    }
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
    vocabulary_proposal: u16,
    copy_source: Option<Address>,
    #[serde(flatten)]
    core: Core,
}

#[derive(Deserialize)]
struct StockCapture {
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

struct Plan {
    release: Release,
    rows: Vec<Row>,
    addresses: BTreeMap<&'static str, Vec<Option<Address>>>,
    tokenizer: ByteBpeTokenizer,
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

fn message_path(release: &Release, row: &Row) -> PathBuf {
    release.messages_dir.join(&row.messages)
}

impl Plan {
    fn load(release: Release) -> Result<Self> {
        require(
            release.schema == "uor-r4.4400-copy-release/1"
                && release.checkpoint.sha256 == CHECKPOINT
                && release.tokenizer.sha256 == TOKENIZER
                && release.cubin.sha256 == CUBIN
                && release.stock_capture.sha256 == STOCK
                && release.gpu_uuid == "GPU-7c813ad0-2151-bb1d-5efb-a3340b9a6a41",
            "wrong intervention release",
        )?;
        pinned(&std::env::current_exe()?, &release.client.sha256)?;
        let rows: Vec<Row> = jsonl(&release.blind.bytes()?)?;
        require(rows.len() == ROWS, "wrong blind row count")?;
        for (index, row) in rows.iter().enumerate() {
            require(
                row.id == index
                    && row.messages == format!("{index:03}.json")
                    && row.prefix.first() == Some(&0)
                    && (2..=4096 - CAP - 1).contains(&row.prefix.len())
                    && row.prefix[1..].iter().all(|id| (1..4096).contains(id)),
                "invalid blind row identity",
            )?;
            pinned(&message_path(&release, row), &row.messages_sha256)?;
        }
        let mut addresses = BTreeMap::new();
        for (arm, pin) in [
            ("aligned", &release.aligned),
            ("exchanged", &release.exchanged),
            ("frozen", &release.frozen),
        ] {
            let selections: Vec<Selection> = jsonl(&pin.bytes()?)?;
            require(selections.len() == rows.len(), "wrong learned row count")?;
            let choices = selections
                .iter()
                .zip(&rows)
                .map(|(selection, row)| {
                    selection
                        .site(row)?
                        .as_ref()
                        .map(|site| Address::from_site(row, site))
                        .transpose()
                })
                .collect::<Result<Vec<_>>>()?;
            addresses.insert(arm, choices);
        }
        let grades: Vec<GradeRow> = jsonl(&release.grade.bytes()?)?;
        require(grades.len() == rows.len(), "wrong grade row count")?;
        for arm in ["correct", "partner"] {
            let choices = grades
                .iter()
                .zip(&rows)
                .map(|(grade, row)| {
                    require(grade.id == row.id, "wrong grade row ID")?;
                    let occurrence = if arm == "correct" {
                        &grade.gold
                    } else {
                        &grade.partner
                    };
                    occurrence
                        .token_start
                        .and_then(|index| row.sites.iter().find(|site| site.token_index == index))
                        .map(|site| Address::from_site(row, site))
                        .transpose()
                })
                .collect::<Result<Vec<_>>>()?;
            addresses.insert(arm, choices);
        }
        addresses.insert("absent", vec![None; rows.len()]);
        let tokenizer = ByteBpeTokenizer::from_tokenizer_json_bytes(&release.tokenizer.bytes()?)
            .ok_or("invalid bound tokenizer")?;
        Ok(Self {
            release,
            rows,
            addresses,
            tokenizer,
        })
    }

    fn capture(
        &self,
        arm: &str,
        row: &Row,
        core: Core,
        vocabulary_proposal: u16,
    ) -> Result<Capture> {
        core.check(row.prefix.len())?;
        let copy_source = self.addresses[arm][row.id].clone();
        let first = copy_source
            .as_ref()
            .map_or(vocabulary_proposal, |a| a.token_id);
        require(
            core.emitted.first() == Some(&first) && vocabulary_proposal < 4096,
            "wrong first emitted proposal",
        )?;
        let source_action = match (copy_source.is_some(), arm) {
            (true, _) => "copy",
            (false, "absent") => "absent",
            (false, "correct" | "partner") => "unmappable_fallback",
            (false, _) => "abstained_fallback",
        };
        Ok(Capture {
            id: row.id,
            prefix_u16le_sha256: prefix_hash(&row.prefix),
            response_bytes: core.decode(&self.tokenizer),
            core,
            vocabulary_proposal,
            copy_source,
            source_action: source_action.into(),
        })
    }

    fn check_stock(&self, observed: &[Capture]) -> Result<()> {
        let stock: StockCapture = serde_json::from_slice(&self.release.stock_capture.bytes()?)?;
        require(
            stock.rows.len() == observed.len(),
            "wrong sealed absent control length",
        )?;
        for (prior, current) in stock.rows.iter().zip(observed) {
            require(
                prior.id == current.id
                    && prior.prefix_u16le_sha256 == current.prefix_u16le_sha256
                    && prior.response_bytes == current.response_bytes
                    && prior.core == current.core,
                &format!("sealed 4398 absent trace diverged at row {}", current.id),
            )?;
        }
        Ok(())
    }

    fn ordinary(&self, output: &Path) -> Result<()> {
        self.release.chat.bytes()?;
        self.release.checkpoint.bytes()?;
        fs::create_dir(output)?;
        let manifest = serde_json::to_vec(&serde_json::json!({
            "schema": "uor-r4.butterfly-v4-chat/1",
            "checkpoint_sha256": CHECKPOINT,
            "tokenizer_sha256": TOKENIZER,
            "dialogue_protocol": 2,
            "vocab_size": 4096,
            "bos_id": 0,
            "eos_id": 1,
        }))?;
        let manifest_pin = digest(&manifest);
        let manifest_path = output.join("manifest.json");
        create(&manifest_path)?.write_all(&manifest)?;
        for arm in ARMS {
            let details = output.join(arm);
            fs::create_dir(&details)?;
            let mut captures = Vec::new();
            for row in &self.rows {
                let address = &self.addresses[arm][row.id];
                let copy_path = details.join(format!("{}.address.json", row.id));
                let mut writer = create(&copy_path)?;
                serde_json::to_writer(&mut writer, address)?;
                writer.flush()?;
                let trace_path = details.join(format!("{}.trace.json", row.id));
                let result = Command::new(&self.release.chat.path)
                    .arg("--butterfly-v4")
                    .arg(&manifest_path)
                    .arg(&manifest_pin)
                    .arg(&self.release.checkpoint.path)
                    .arg(&self.release.tokenizer.path)
                    .arg(message_path(&self.release, row))
                    .arg(CAP.to_string())
                    .arg("--trace")
                    .arg(&trace_path)
                    .arg("--copy-source")
                    .arg(copy_path)
                    .output()?;
                let (code, stderr) = (result.status.code(), result.stderr.as_slice());
                let trace: ChatTrace =
                    serde_json::from_slice(&fs::read(&trace_path).map_err(|err| {
                        format!(
                            "{arm}/{}: {err}; {}",
                            row.id,
                            String::from_utf8_lossy(stderr)
                        )
                    })?)?;
                let termination = match trace.core.stop {
                    Stop::Eos => (Some(0), b"stop=eos\n".as_slice()),
                    Stop::Cap => (Some(0), b"stop=cap\n".as_slice()),
                    Stop::InvalidBos => (Some(1), b"stop=invalid_bos\n".as_slice()),
                };
                require(
                    (code, stderr) == termination
                        && trace.prefix == row.prefix
                        && trace.prefix_u16le_sha256 == prefix_hash(&row.prefix)
                        && trace.checkpoint_sha256 == CHECKPOINT
                        && trace.manifest_sha256 == manifest_pin
                        && trace.tokenizer_sha256 == TOKENIZER
                        && trace.max_tokens == CAP
                        && (trace.vocab_size, trace.bos_id, trace.eos_id) == (4096, 0, 1)
                        && &trace.copy_source == address,
                    "ordinary provenance, source action or process stop mismatch",
                )?;
                let capture = self.capture(arm, row, trace.core, trace.vocabulary_proposal)?;
                require(
                    capture.response_bytes == result.stdout,
                    "ordinary stdout disagrees with emitted IDs",
                )?;
                captures.push(capture);
            }
            if arm == "absent" {
                self.check_stock(&captures)?;
            }
            write_arm(&output.join(format!("{arm}.jsonl")), &captures)?;
        }
        Ok(())
    }
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [mode, release, pin, output, rest @ ..] = args.as_slice() else {
        return Err("expected MODE RELEASE RELEASE_SHA256 OUTPUT [ORDINARY_OUT]".into());
    };
    let release: Release = serde_json::from_slice(&pinned(Path::new(release), pin)?)?;
    let plan = Plan::load(release)?;
    let output = Path::new(output);
    match (mode.as_str(), rest) {
        ("preflight", []) => {
            plan.release.chat.bytes()?;
            plan.release.checkpoint.bytes()?;
            plan.release.cubin.bytes()?;
            plan.release.stock_capture.bytes()?;
            let counts = plan
                .addresses
                .iter()
                .map(|(arm, addresses)| {
                    (
                        *arm,
                        addresses.iter().filter(|address| address.is_some()).count(),
                    )
                })
                .collect::<BTreeMap<_, _>>();
            let mut writer = create(output)?;
            serde_json::to_writer_pretty(&mut writer, &counts)?;
            writeln!(writer)?;
            writer.flush()?;
            Ok(())
        }
        ("ordinary", []) => plan.ordinary(output),
        #[cfg(feature = "physical")]
        ("physical", [ordinary]) => plan.physical(output, Path::new(ordinary)),
        _ => Err("unsupported client execution mode".into()),
    }
}
