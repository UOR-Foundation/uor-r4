use crate::{
    intake::{sha, Pair, PAIRS, PARENT},
    stage::{ensure, Result},
    witness::words_sha,
};
use serde_json::{json, Value};
use std::{
    fs::{self, File, OpenOptions},
    io::{BufWriter, Write},
    os::unix::fs::{DirBuilderExt, OpenOptionsExt},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};
use uor_r4_native_vector::butterfly_rotor_v3::ButterflyV3Model;

pub(crate) const PARAMS: usize = 15_130_880;
pub(crate) const MODEL_BYTES: usize = 30_270_020;
pub(crate) const START: u64 = 3333;

pub(crate) struct Saved {
    pub index: usize,
    pub model: ButterflyV3Model,
    pub m: Vec<i32>,
    pub v: Vec<u64>,
    pub model_sha: String,
}

pub(crate) struct Store {
    root: PathBuf,
    _lock: File,
}

fn directory(path: &Path) -> Result<()> {
    fs::DirBuilder::new().mode(0o700).create(path)?;
    Ok(())
}

fn sync_dir(path: &Path) -> Result<()> {
    File::open(path)?.sync_all()?;
    Ok(())
}

fn temp_name(prefix: &str) -> Result<String> {
    Ok(format!(
        "{prefix}-{}-{}",
        std::process::id(),
        SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()
    ))
}

fn new_file(path: &Path) -> Result<File> {
    Ok(OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)?)
}

fn write_file(path: &Path, data: &[u8]) -> Result<()> {
    let mut file = new_file(path)?;
    file.write_all(data)?;
    file.sync_all()?;
    Ok(())
}

fn write_words<const N: usize>(path: &Path, words: impl Iterator<Item = [u8; N]>) -> Result<()> {
    let mut file = BufWriter::with_capacity(1024 * 1024, new_file(path)?);
    for word in words {
        file.write_all(&word)?;
    }
    file.flush()?;
    file.get_ref().sync_all()?;
    Ok(())
}

fn compare_or_write(path: &Path, data: &[u8]) -> Result<()> {
    if path.exists() {
        ensure(
            fs::read(path)? == data,
            "deterministic run or step receipt differs from retained bytes",
        )
    } else {
        let parent = path.parent().ok_or("receipt path has no parent")?;
        let temporary = parent.join(temp_name(".partial")?);
        write_file(&temporary, data)?;
        fs::rename(temporary, path)?;
        sync_dir(parent)
    }
}

fn snapshot_due(index: usize) -> bool {
    index == 1 || index % 16 == 0 || index == PAIRS
}

impl Store {
    pub(crate) fn open(path: &Path, identity: &Value) -> Result<Self> {
        if !path.exists() {
            directory(path)?;
            let parent = path
                .parent()
                .filter(|p| !p.as_os_str().is_empty())
                .unwrap_or(Path::new("."));
            sync_dir(parent)?;
        }
        let lock = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .mode(0o600)
            .open(path.join("LOCK"))?;
        lock.try_lock()?;
        for folder in ["steps", "receipts"] {
            let dir = path.join(folder);
            if !dir.exists() {
                directory(&dir)?;
            }
        }
        compare_or_write(&path.join("run.json"), &serde_json::to_vec(identity)?)?;
        sync_dir(path)?;
        Ok(Self {
            root: path.to_owned(),
            _lock: lock,
        })
    }

    fn receipt_path(&self, index: usize) -> PathBuf {
        self.root.join("receipts").join(format!("{index:04}.json"))
    }

    fn step_path(&self, index: usize) -> PathBuf {
        self.root.join("steps").join(format!("{index:04}"))
    }

    pub(crate) fn receipt(&self, index: usize) -> Result<Value> {
        Ok(serde_json::from_slice(&fs::read(
            self.receipt_path(index),
        )?)?)
    }

    pub(crate) fn prior_snapshot(&self, pairs: &[Pair], arm: &str) -> Result<Option<Saved>> {
        let mut previous_sha = PARENT.to_owned();
        let mut latest = None;
        let mut ended = false;
        let mut labels = 0;
        let mut transitions = 0;
        for (position, pair) in pairs.iter().enumerate() {
            let index = position + 1;
            let path = self.receipt_path(index);
            if !path.exists() {
                ended = true;
                ensure(
                    !self.step_path(index).exists(),
                    "snapshot has no matching receipt",
                )?;
                continue;
            }
            ensure(!ended, "receipt chain has a missing step")?;
            let receipt = self.receipt(index)?;
            labels += pair.count;
            transitions += pair.transitions;
            ensure(
                receipt["index"] == index
                    && receipt["step"] == START + index as u64
                    && receipt["arm"] == arm
                    && receipt["pair"] == pair.id
                    && receipt["input_model_sha256"] == previous_sha
                    && receipt["supervised_labels"] == labels
                    && receipt["causal_transitions"] == transitions,
                "retained receipt chain differs from planned arm, source or exposure",
            )?;
            previous_sha = receipt["model_sha256"]
                .as_str()
                .ok_or("missing model digest")?
                .to_owned();
            let snapshot = self.step_path(index);
            if snapshot.exists() {
                ensure(snapshot_due(index), "unexpected snapshot position")?;
                ensure(
                    fs::read(snapshot.join("receipt.json"))? == fs::read(path)?,
                    "snapshot receipt differs",
                )?;
                latest = Some((index, receipt));
            }
        }
        if self.root.join("LATEST").exists() {
            let raw = fs::read_to_string(self.root.join("LATEST"))?;
            let index = raw.trim_end_matches('\n').parse::<usize>()?;
            ensure(
                raw == format!("{index:04}\n")
                    && latest.as_ref().is_some_and(|(last, _)| index <= *last)
                    && snapshot_due(index)
                    && self.step_path(index).is_dir(),
                "latest marker is inconsistent",
            )?;
        }
        if let Some((index, receipt)) = latest {
            let saved = self.read_snapshot(index, &receipt)?;
            self.mark_latest(index)?;
            Ok(Some(saved))
        } else {
            Ok(None)
        }
    }

    fn read_snapshot(&self, index: usize, receipt: &Value) -> Result<Saved> {
        let dir = self.step_path(index);
        let model_bytes = fs::read(dir.join("model.uorbfy03"))?;
        let model_sha = sha(&model_bytes);
        ensure(
            model_bytes.len() == MODEL_BYTES
                && receipt["model_bytes"] == MODEL_BYTES
                && receipt["model_sha256"] == model_sha,
            "snapshot model pin mismatch",
        )?;
        let model = ButterflyV3Model::from_bytes(&model_bytes)?;
        ensure(
            model.step == START + index as u64 && model.to_bytes() == model_bytes,
            "snapshot model roundtrip mismatch",
        )?;
        let m_bytes = fs::read(dir.join("adam-m.i32le"))?;
        let v_bytes = fs::read(dir.join("adam-v.u64le"))?;
        ensure(
            m_bytes.len() == PARAMS * 4
                && v_bytes.len() == PARAMS * 8
                && receipt["adam_m_sha256"] == sha(&m_bytes)
                && receipt["adam_v_sha256"] == sha(&v_bytes),
            "snapshot optimizer moment pin mismatch",
        )?;
        let m = m_bytes
            .chunks_exact(4)
            .map(|bytes| i32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
            .collect();
        let v = v_bytes
            .chunks_exact(8)
            .map(|bytes| {
                u64::from_le_bytes([
                    bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
                ])
            })
            .collect();
        Ok(Saved {
            index,
            model,
            m,
            v,
            model_sha,
        })
    }

    fn mark_latest(&self, index: usize) -> Result<()> {
        let temporary = self.root.join(temp_name(".latest")?);
        write_file(&temporary, format!("{index:04}\n").as_bytes())?;
        fs::rename(temporary, self.root.join("LATEST"))?;
        sync_dir(&self.root)
    }

    pub(crate) fn commit(
        &self,
        index: usize,
        receipt: &Value,
        model: &[u8],
        m: &[i32],
        v: &[u64],
    ) -> Result<()> {
        ensure(
            model.len() == MODEL_BYTES && m.len() == PARAMS && v.len() == PARAMS,
            "unexpected checkpoint size",
        )?;
        let receipt = serde_json::to_vec(receipt)?;
        compare_or_write(&self.receipt_path(index), &receipt)?;
        if snapshot_due(index) {
            let steps = self.root.join("steps");
            let target = self.step_path(index);
            ensure(!target.exists(), "refusing to replace checkpoint")?;
            let new = steps.join(temp_name(".partial")?);
            directory(&new)?;
            write_file(&new.join("model.uorbfy03"), model)?;
            write_words(
                &new.join("adam-m.i32le"),
                m.iter().map(|word| word.to_le_bytes()),
            )?;
            write_words(
                &new.join("adam-v.u64le"),
                v.iter().map(|word| word.to_le_bytes()),
            )?;
            write_file(&new.join("receipt.json"), &receipt)?;
            sync_dir(&new)?;
            fs::rename(new, target)?;
            sync_dir(&steps)?;
            self.mark_latest(index)?;
        }
        Ok(())
    }

    pub(crate) fn endpoint(&self, arm: &str, receipt: &Value) -> Result<Value> {
        let saved = self.read_snapshot(PAIRS, receipt)?;
        let endpoint = json!({
            "protocol":"uor-matched-human-weights-endpoint/1","verdict":"PASS","arm":arm,
            "optimizer_updates":PAIRS,"supervised_labels":receipt["supervised_labels"],
            "causal_transitions":receipt["causal_transitions"],"step":saved.model.step,
            "model_sha256":saved.model_sha,"model_bytes":MODEL_BYTES,"relative_model_path":"steps/0089/model.uorbfy03",
            "adam_m_sha256":words_sha(saved.m.iter().map(|w| w.to_le_bytes())),
            "adam_v_sha256":words_sha(saved.v.iter().map(|w| w.to_le_bytes())),
        });
        compare_or_write(
            &self.root.join("endpoint.json"),
            &serde_json::to_vec(&endpoint)?,
        )?;
        Ok(endpoint)
    }
}
