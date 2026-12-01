mod grade;
mod packet;

use serde::{de::DeserializeOwned, Serialize};
use sha2::{Digest, Sha256};
use std::{env, error::Error, fs, io, path::Path};
use uor_r4_tokenizer::ByteBpeTokenizer;

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const PARENT: &str = "0bccf4b9d1c3d1e6e9994153114121e81f83ac95e3882d711de48a47f93d138b";
const CAP: usize = 32;
const TRAIN: usize = 24;
const TRANSFER: usize = 50;
const TRUTH: &str = "uor-r4.4411-recurrent-transfer-truth/1";
const GRADE: &str = "uor-r4.4411-recurrent-transfer-grade/1";
const PROJECTION: &str = "uor-r4.4402-natural-prefixes/1";

fn need(ok: bool, message: &str) -> Result<()> {
    if !ok {
        return Err(io::Error::new(io::ErrorKind::InvalidData, message).into());
    }
    Ok(())
}

fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn ids_sha(ids: &[u16]) -> String {
    let mut hash = Sha256::new();
    for id in ids {
        hash.update(id.to_le_bytes());
    }
    format!("{:x}", hash.finalize())
}

fn is_sha(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn pinned(path: &Path, pin: &str) -> Result<Vec<u8>> {
    let bytes = fs::read(path)?;
    need(
        sha(&bytes) == pin,
        &format!("digest mismatch for {}", path.display()),
    )?;
    Ok(bytes)
}

fn read<T: DeserializeOwned>(bytes: &[u8]) -> Result<T> {
    Ok(serde_json::from_slice(bytes)?)
}

fn lines<T: DeserializeOwned>(bytes: &[u8]) -> Result<Vec<T>> {
    Ok(std::str::from_utf8(bytes)?
        .lines()
        .map(serde_json::from_str)
        .collect::<std::result::Result<_, _>>()?)
}

fn json<T: Serialize>(value: &T) -> Result<Vec<u8>> {
    let mut bytes = serde_json::to_vec_pretty(value)?;
    bytes.push(b'\n');
    Ok(bytes)
}

fn jsonl<T: Serialize>(values: &[T]) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    for value in values {
        serde_json::to_writer(&mut bytes, value)?;
        bytes.push(b'\n');
    }
    Ok(bytes)
}

fn create(path: &Path, bytes: &[u8]) -> Result<()> {
    use std::io::Write;
    fs::File::create_new(path)?.write_all(bytes)?;
    Ok(())
}

fn tokenizer(path: &str) -> Result<ByteBpeTokenizer> {
    let bytes = pinned(Path::new(path), TOKENIZER)?;
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&bytes).ok_or("invalid tokenizer")?;
    need(tok.vocab_size() == 4096, "unexpected vocabulary size")?;
    Ok(tok)
}

fn main() -> Result<()> {
    let argv: Vec<_> = env::args().skip(1).collect();
    match argv.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["build-train", tok, source, source_sha, out] => {
            let tok = tokenizer(tok)?;
            let bytes = pinned(Path::new(source), source_sha)?;
            packet::build(&tok, &bytes, "train", TRAIN, None, None, Path::new(out))
        }
        ["build-transfer", tok, train, train_grade, grade_sha, source, source_sha, out] => {
            let tok = tokenizer(tok)?;
            let (_, truth, _) = packet::load(Path::new(train), "train", TRAIN, &tok)?;
            let bytes = pinned(Path::new(train_grade), grade_sha)?;
            let release = grade::preflight_transfer(&bytes, &truth, Path::new(train))?;
            let bytes = pinned(Path::new(source), source_sha)?;
            packet::build(&tok, &bytes, "transfer", TRANSFER, Some(&truth), Some(&release), Path::new(out))
        }
        ["grade", tok, cohort, packet, frozen, write, query, joint, exchanged, out] => {
            let tok = tokenizer(tok)?;
            let groups = match *cohort {
                "train" => TRAIN,
                "transfer" => TRANSFER,
                _ => return Err("expected train or transfer grading cohort".into()),
            };
            grade::run(&tok, cohort, groups, Path::new(packet),
                [frozen, write, query, joint, exchanged].map(Path::new), Path::new(out), PARENT)
        }
        ["controls", tok, out] => grade::controls(&tokenizer(tok)?, Path::new(out)),
        _ => Err("usage: v4-recurrent-transfer-panel build-train TOKENIZER SOURCE_JSONL SHA NEW_PACKET | build-transfer TOKENIZER SEALED_TRAIN TRAIN_GRADE GRADE_SHA SOURCE_JSONL SHA NEW_PACKET | grade TOKENIZER train|transfer PACKET FROZEN WRITE QUERY JOINT EXCHANGED NEW_GRADE | controls TOKENIZER NEW_DIRECTORY".into()),
    }
}
