use std::{
    collections::BTreeMap,
    env, fs,
    path::{Path, PathBuf},
};

use serde::Deserialize;

use super::{checked_read, read_word, sha, Result, BASELINE_SHA256, CODEC_SHA256, FULL, SEED};

const PAIRS_PER_FAMILY: usize = 32;
const TRAIN_PAIRS: usize = FULL * PAIRS_PER_FAMILY;

pub(super) fn fold_pairs(fold: usize) -> usize {
    if fold == FULL {
        TRAIN_PAIRS
    } else {
        TRAIN_PAIRS - PAIRS_PER_FAMILY
    }
}

struct Entry {
    path: PathBuf,
    digest: String,
}

pub(super) struct Ledger {
    entries: BTreeMap<String, Entry>,
}

impl Ledger {
    pub(super) fn read(path: &Path, expected_sha256: &str) -> Result<Self> {
        let bytes = checked_read(path, expected_sha256)?;
        let directory = path
            .parent()
            .ok_or("digest ledger has no parent directory")?;
        let mut entries = BTreeMap::new();
        for line in std::str::from_utf8(&bytes)?.lines() {
            let (digest, file) = line
                .split_once("  ")
                .ok_or("expected SHA-256 and file name")?;
            if digest.len() != 64
                || !digest
                    .bytes()
                    .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
            {
                return Err("invalid SHA-256 in ledger".into());
            }
            let path = directory.join(file);
            let name = path
                .file_name()
                .and_then(|s| s.to_str())
                .ok_or("missing ledger file name")?;
            if entries.contains_key(name) {
                return Err(format!("digest ledger repeats file name {name}").into());
            }
            entries.insert(
                name.to_owned(),
                Entry {
                    path,
                    digest: digest.to_owned(),
                },
            );
        }
        Ok(Self { entries })
    }

    fn entry(&self, name: &str) -> Result<&Entry> {
        self.entries
            .get(name)
            .ok_or_else(|| format!("digest ledger missing {name}").into())
    }

    pub(super) fn verified_bytes(&self, name: &str) -> Result<Vec<u8>> {
        let entry = self.entry(name)?;
        checked_read(&entry.path, &entry.digest)
    }

    pub(super) fn digest(&self, name: &str) -> Result<&str> {
        Ok(&self.entry(name)?.digest)
    }

    pub(super) fn digests(&self) -> BTreeMap<&str, &str> {
        self.entries
            .iter()
            .map(|(name, entry)| (name.as_str(), entry.digest.as_str()))
            .collect()
    }

    pub(super) fn matches_bytes(&self, name: &str, bytes: &[u8]) -> Result<()> {
        if sha(bytes) != self.digest(name)? {
            return Err(
                format!("supplied {name} disagrees with its independently pinned digest").into(),
            );
        }
        Ok(())
    }

    pub(super) fn verify_all(&self) -> Result<()> {
        for name in self.entries.keys() {
            self.verified_bytes(name)?;
        }
        Ok(())
    }
}

#[derive(Deserialize)]
pub(super) struct TrainStage {
    schema: String,
    packet_version: u32,
    pub packet_sha256: String,
    pub annotations_sha256: String,
    pub teacher_sha256: String,
    baseline_sha256: String,
    artifact_sha256: String,
    codec_sha256: String,
}

pub(super) fn verify_train(config: &Ledger, artifact_sha256: &str) -> Result<TrainStage> {
    config.verify_all()?;
    for name in [
        "scope-margin-device-aot",
        "device.cu",
        "governing-source-train",
        "FIT.md",
        "PRE-RUN.md",
    ] {
        config.entry(name)?;
    }
    config.matches_bytes("governing-scope-artifact", &fs::read(env::current_exe()?)?)?;
    let stage: TrainStage = serde_json::from_slice(&config.verified_bytes("stage.json")?)?;
    let packet = config.verified_bytes("scope-pairs.bin")?;
    let mut header = packet.as_slice();
    let version = read_word(&mut header)?;
    let pairs = usize::try_from(read_word(&mut header)?)?;
    if stage.schema != "uor-r4.governing-source-train/1"
        || stage.packet_version != 2
        || version != stage.packet_version
        || pairs != TRAIN_PAIRS
        || stage.packet_sha256 != config.digest("scope-pairs.bin")?
        || stage.annotations_sha256 != config.digest("annotations.jsonl")?
        || stage.teacher_sha256 != config.digest("teacher.jsonl")?
        || stage.baseline_sha256 != config.digest("baseline.words")?
        || stage.baseline_sha256 != BASELINE_SHA256
        || stage.artifact_sha256 != artifact_sha256
        || stage.codec_sha256 != CODEC_SHA256
    {
        return Err(
            "registered TRAIN receipt disagrees with the packet, annotations, baseline or codec"
                .into(),
        );
    }
    Ok(stage)
}

#[derive(Deserialize)]
struct FitRow {
    seed: u64,
    fold: usize,
    pairs: usize,
    changed_slots: [usize; 3],
}

pub(super) fn verify_fit(ledger: &Ledger, changed: &[[usize; 3]]) -> Result<()> {
    let primary = ledger.verified_bytes("primary.jsonl")?;
    if primary != ledger.verified_bytes("repeat.jsonl")? {
        return Err("independent physical fit traces disagree".into());
    }
    let rows: Vec<FitRow> = std::str::from_utf8(&primary)?
        .lines()
        .map(serde_json::from_str)
        .collect::<std::result::Result<_, _>>()?;
    if rows.len() != FULL + 1 {
        return Err("physical fit trace lacks all nine folds".into());
    }
    for (fold, (row, changed_slots)) in rows.iter().zip(changed).enumerate() {
        if row.seed != SEED
            || row.fold != fold
            || row.pairs != fold_pairs(fold)
            || row.changed_slots != *changed_slots
        {
            return Err(format!("physical fit trace disagrees with registered fold {fold}").into());
        }
    }
    Ok(())
}
