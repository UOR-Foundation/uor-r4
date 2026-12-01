#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    env,
    error::Error,
    fs::{self, File},
    io::{BufWriter, Write},
    path::Path,
};
use uor_r4_integer::{
    ordered_role::{
        ROLE_DIMENSIONS, ROLE_LIMIT, RoleFraming, RoleMode, RoleSites, orbit_action_digest,
    },
    paired_role::{ROLE_VOCAB, RoleSpan},
    span_selector::{CONT, START},
};
use uor_r4_tokenizer::{ByteBpeTokenizer, dialogue::DialogueProtocol};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
type Feature = [i16; ROLE_DIMENSIONS];

const SITES_SHA256: &str = "f011a0e7823f8f62634597fa0a5ce9947c0e6400080a4bb53a24847a7241634d";
const TOKENIZER_SHA256: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const BLIND_SHA256: &str = "d4ba4771faa2ae269b669b2700fd4aed59f1e262fcb1871e0115660fe7d6cea4";
const BLIND_ROWS: usize = 3648;
const SITE_BYTES: usize = ROLE_VOCAB * 8;
const ORBIT_ACTION_BYTES: usize = 128 + 512;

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

#[derive(Serialize)]
struct Candidate {
    span: [usize; 2],
    positional: Feature,
    identity: Feature,
}

#[derive(Serialize)]
struct ProjectedRow<'a> {
    index: usize,
    prefix: &'a [u32],
    content: [usize; 2],
    candidates: Vec<Candidate>,
}

#[derive(Serialize)]
struct FiniteControl {
    original: [u32; 7],
    swapped: [u32; 7],
    candidate: [usize; 2],
    positional_changed_words: usize,
    identity_changed_words: usize,
    malformed_tape_rejected: bool,
    incomplete_span_rejected: bool,
}

fn pinned(path: &Path, digest: &str, name: &str) -> Result<Vec<u8>> {
    let bytes = fs::read(path)?;
    if format!("{:x}", Sha256::digest(&bytes)) != digest {
        return Err(format!("{name} SHA-256 mismatch").into());
    }
    Ok(bytes)
}

fn unpack_sites(bytes: &[u8]) -> Result<(Vec<u32>, Vec<u32>)> {
    if bytes.len() != SITE_BYTES + ORBIT_ACTION_BYTES {
        return Err("wrong D24 tables export length".into());
    }
    if Sha256::digest(&bytes[SITE_BYTES..])[..] != orbit_action_digest() {
        return Err("D24 orbit and signed axes differ from the shipping tables".into());
    }
    let records = bytes[..SITE_BYTES]
        .chunks_exact(8)
        .map(|record| {
            let (root, class) = record.split_at(4);
            Ok((
                u32::from_le_bytes(root.try_into()?),
                u32::from_le_bytes(class.try_into()?),
            ))
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(records.into_iter().unzip())
}

fn check_finite_operator() -> Result<FiniteControl> {
    // Identical surrounding root multiset with the left and right roots
    // swapped. The complete two-token original candidate remains at [3,5).
    let mut roots = [0; ROLE_VOCAB];
    roots[6] = 0x1234;
    roots[7] = 0x5678;
    let mut classes = [0; ROLE_VOCAB];
    classes[3] = START;
    classes[4] = CONT;
    let sites = RoleSites::new(&roots, &classes)?;
    let original = [0, 5, 6, 3, 4, 7, 5];
    let swapped = [0, 5, 7, 3, 4, 6, 5];
    let base = sites.prompt(&original, 2..6)?;
    let exchange = sites.prompt(&swapped, 2..6)?;
    let span = RoleSpan { start: 3, end: 5 };
    let region = 0..original.len();
    let mut expected_positions = [None; 2 * uor_r4_integer::ordered_role::ROLE_RADIUS];
    expected_positions[0] = Some(2);
    expected_positions[uor_r4_integer::ordered_role::ROLE_RADIUS] = Some(5);
    if !base.candidates().eq([span])
        || !exchange.candidates().eq([span])
        || base.feature_positions(span, region.clone())? != expected_positions
        || exchange.feature_positions(span, region.clone())? != expected_positions
    {
        return Err("finite original span or structural mask diverged".into());
    }
    let count_changes = |mode| -> Result<usize> {
        let left = base.feature(mode, span, region.clone())?;
        let right = exchange.feature(mode, span, region.clone())?;
        Ok(left.into_iter().zip(right).filter(|(a, b)| a != b).count())
    };
    let positional_changed_words = count_changes(RoleMode::Positional)?;
    let identity_changed_words = count_changes(RoleMode::Identity)?;
    let mut malformed = original;
    malformed[2] = ROLE_VOCAB as u32;
    let malformed_tape_rejected = sites.prompt(&malformed, 2..6).is_err();
    let incomplete_span_rejected = base
        .feature(RoleMode::Positional, RoleSpan { start: 3, end: 4 }, region)
        .is_err();
    if positional_changed_words == 0
        || identity_changed_words != 0
        || !malformed_tape_rejected
        || !incomplete_span_rejected
    {
        return Err("finite role projection controls failed".into());
    }
    Ok(FiniteControl {
        original,
        swapped,
        candidate: [span.start, span.end],
        positional_changed_words,
        identity_changed_words,
        malformed_tape_rejected,
        incomplete_span_rejected,
    })
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let [tokenizer, d24_tables, blind, out] = args.as_slice() else {
        return Err("usage: project-d24-role TOKENIZER D24_SEED1_TABLES BLIND_JSON OUT_DIR".into());
    };
    let tokenizer = ByteBpeTokenizer::from_tokenizer_json_bytes(&pinned(
        Path::new(tokenizer),
        TOKENIZER_SHA256,
        "tokenizer",
    )?)
    .ok_or("invalid pinned tokenizer")?;
    let (roots, classes) =
        unpack_sites(&pinned(Path::new(d24_tables), SITES_SHA256, "site table")?)?;
    let blind: Vec<Blind> = serde_json::from_slice(&pinned(
        Path::new(blind),
        BLIND_SHA256,
        "blind TRAIN input",
    )?)?;
    if blind.len() != BLIND_ROWS {
        return Err("wrong 4392 blind TRAIN row count".into());
    }
    let sites = RoleSites::new(&roots, &classes)?;
    let protocol = DialogueProtocol::literal_roles_v2(&tokenizer)?;
    let encoder = protocol.bind(&tokenizer)?;
    let framing = RoleFraming::from_tokenizer(&tokenizer)?;
    let finite = check_finite_operator()?;

    let out = Path::new(out);
    fs::create_dir(out)?;
    let mut raw = BufWriter::new(File::create(out.join("features.jsonl"))?);
    let mut digest = Sha256::new();
    let mut emitted_bytes = 0;
    let mut emitted_candidates = 0;
    let mut longest_prefix = 0;
    let mut distinct_prefixes = BTreeSet::new();
    for (index, row) in blind.into_iter().enumerate() {
        let [message] = row.messages;
        if message.role != "user" {
            return Err(format!("expected one user message at row {index}").into());
        }
        let opening = encoder
            .encode_single_user_opening(&message.content)
            .ok_or_else(|| format!("invalid ordinary prefix at row {index}"))?;
        let prefix = opening.tokens();
        if !distinct_prefixes.insert(prefix.to_vec()) {
            return Err(format!("duplicate ordinary prefix at row {index}").into());
        }
        let content = framing.content(prefix)?;
        if content != opening.user_range() {
            return Err(format!("ordered-role framing disagrees at row {index}").into());
        }
        let prompt = sites.prompt(prefix, content.clone())?;
        // The ordinary paired-copy ordered arm supplies the full prefix bounds.
        // RolePrompt masks structural tokens and the candidate itself.
        let region = 0..prefix.len();
        let candidates = prompt
            .candidates()
            .map(|span| {
                let positional = prompt.feature(RoleMode::Positional, span, region.clone())?;
                let identity = prompt.feature(RoleMode::Identity, span, region.clone())?;
                if positional
                    .iter()
                    .chain(&identity)
                    .any(|&word| !(-ROLE_LIMIT..=ROLE_LIMIT).contains(&word))
                {
                    return Err(format!("out-of-range stock feature at row {index}").into());
                }
                Ok(Candidate {
                    span: [span.start, span.end],
                    positional,
                    identity,
                })
            })
            .collect::<Result<Vec<_>>>()?;
        emitted_candidates += candidates.len();
        longest_prefix = longest_prefix.max(prefix.len());
        let mut line = serde_json::to_vec(&ProjectedRow {
            index,
            prefix,
            content: [content.start, content.end],
            candidates,
        })?;
        line.push(b'\n');
        raw.write_all(&line)?;
        digest.update(&line);
        emitted_bytes += line.len();
    }
    raw.flush()?;
    raw.get_ref().sync_all()?;
    let receipt = json!({
        "schema": "uor-r4.4393-d24-stock-feature-words/1",
        "split": "train",
        "blind_sha256": BLIND_SHA256,
        "tokenizer_sha256": TOKENIZER_SHA256,
        "d24_seed1_tables_sha256": SITES_SHA256,
        "shipping_orbit_action_sha256": hex_digest(orbit_action_digest()),
        "framing_operator_sha256": hex_digest(framing.operator_digest()),
        "eligibility_region": "0..prefix.len()",
        "feature_content_mask": "literal protocol-2 user content",
        "words_per_candidate_per_mode": ROLE_DIMENSIONS,
        "rows": distinct_prefixes.len(),
        "candidates": emitted_candidates,
        "longest_prefix_ids": longest_prefix,
        "raw_bytes": emitted_bytes,
        "raw_sha256": format!("{:x}", digest.finalize()),
        "finite_control": finite,
    });
    let mut rendered = serde_json::to_vec_pretty(&receipt)?;
    rendered.push(b'\n');
    fs::write(out.join("receipt.json"), rendered)?;
    Ok(())
}

fn hex_digest(digest: [u8; 32]) -> String {
    digest
        .into_iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}
