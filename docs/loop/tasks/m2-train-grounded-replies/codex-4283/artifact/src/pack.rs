use std::{
    fmt::Write as _,
    fs,
    io::{Cursor, Read},
    path::{Path, PathBuf},
};

use serde::Deserialize;
use uor_r4_integer::{
    discrete_d11::{pack_role_action, IntegerDiscreteModel, RoleActionBinding},
    role_action::instruction::learned::{Learned, Point, HEADS, MAX_PROTOTYPES},
};

use super::{
    checked_read,
    provenance::{self, Ledger},
    publish, read_word, sha, write_new, Result, BASELINE_SHA256, CODEC_SHA256, FULL, PARENT_SHA256,
    SEED, TEACHER_SHA256,
};

pub(super) const FROZEN_MODELS: &str =
    include_str!("../../../codex-4278/fit/measured/models.jsonl");
const FIT_VERSION: u32 = 1;
const SCOPE_HEADS: usize = 3;
const WRITER_ROWS: usize = 376;

#[derive(Deserialize)]
pub(super) struct FrozenFold {
    pub fold: usize,
    pub bytes: usize,
    pub sha256: String,
    pub reader_sha256: String,
    pub nested_reader_sha256: String,
    pub config_sha256: String,
}

pub(super) fn frozen_folds() -> Result<Vec<FrozenFold>> {
    let folds: Vec<FrozenFold> = FROZEN_MODELS
        .lines()
        .map(serde_json::from_str)
        .collect::<std::result::Result<_, _>>()?;
    if folds.len() != FULL + 1 || folds.iter().enumerate().any(|(i, f)| i != f.fold) {
        return Err("frozen ACT05 authority must cover exactly folds 0 through 8".into());
    }
    Ok(folds)
}

pub(super) fn fold_path(root: &Path, fold: usize) -> PathBuf {
    root.join(format!("fold-{fold}"))
}

pub(super) fn read_artifact(root: &Path, fold: &FrozenFold) -> Result<Vec<u8>> {
    let path = fold_path(root, fold.fold).join("ordered-all.d11");
    let bytes = checked_read(&path, &fold.sha256)?;
    if bytes.len() != fold.bytes {
        return Err(format!("frozen fold {} has unexpected artifact length", fold.fold).into());
    }
    Ok(bytes)
}

// The native physical ABI carries the original TRAIN slot index in addition to the point.
#[derive(Clone, Eq, PartialEq)]
struct Slot {
    origin: u32,
    point: Point,
}

struct Fit {
    banks: [Vec<Slot>; HEADS],
    state: Learned,
}

fn read_point(input: &mut impl Read) -> Result<Point> {
    let mut point = [[0; 32]; 3];
    for coord in point.iter_mut().flatten() {
        let mut bytes = [0; 2];
        input.read_exact(&mut bytes)?;
        *coord = i16::from_le_bytes(bytes);
    }
    Ok(point)
}

fn read_fit(bytes: &[u8]) -> Result<Vec<Fit>> {
    let mut input = Cursor::new(bytes);
    if read_word(&mut input)? != FIT_VERSION {
        return Err("unexpected physical fit layout".into());
    }
    let mut fits = Vec::with_capacity(FULL + 1);
    for fold in 0..=FULL {
        let mut banks: [Vec<Slot>; HEADS] = std::array::from_fn(|_| Vec::new());
        for (head, bank) in banks.iter_mut().enumerate() {
            let n = usize::try_from(read_word(&mut input)?)?;
            if !(1..=MAX_PROTOTYPES).contains(&n) {
                return Err(format!("fold {fold} head {head} has invalid slot count {n}").into());
            }
            for _ in 0..n {
                bank.push(Slot {
                    origin: read_word(&mut input)?,
                    point: read_point(&mut input)?,
                });
            }
        }
        // Shared serving checks enforce scope ±24, action ±64, and unique points per bank.
        let state = Learned::new(std::array::from_fn(|head| {
            banks[head].iter().map(|slot| slot.point).collect()
        }))?;
        fits.push(Fit { banks, state });
    }
    if input.position() != u64::try_from(bytes.len())? {
        return Err("trailing physical fit bytes".into());
    }
    Ok(fits)
}

pub(super) fn wire_sections(bytes: &[u8]) -> Result<(&[u8], &[u8])> {
    if !bytes.starts_with(b"UORLUT01") {
        return Err("expected UORLUT01 envelope".into());
    }
    let header_len = usize::try_from(u64::from_le_bytes(
        bytes.get(8..16).ok_or("truncated D11 prefix")?.try_into()?,
    ))?;
    let rest = bytes.get(16..).ok_or("truncated D11 body")?;
    let (header, body) = rest
        .split_at_checked(header_len)
        .ok_or("truncated D11 header")?;
    let value: serde_json::Value = serde_json::from_slice(header)?;
    let reader_len = usize::try_from(
        value["reader_bytes"]
            .as_u64()
            .ok_or("missing reader size")?,
    )?;
    body.split_at_checked(reader_len)
        .ok_or("truncated D11 reader".into())
}

pub(super) fn nested(reader: &[u8]) -> Result<(&[u8], &[u8])> {
    if !reader.starts_with(b"UORACT05") {
        return Err("expected UORACT05 reader".into());
    }
    let n = usize::try_from(u32::from_le_bytes(
        reader
            .get(8..12)
            .ok_or("truncated ACT05 prefix")?
            .try_into()?,
    ))?;
    let (base, state) = reader
        .get(12..)
        .and_then(|rest| rest.split_at_checked(n))
        .ok_or("truncated ACT05 reader")?;
    if !base.starts_with(b"UORACT04") {
        return Err("ACT05 reader embeds wrong native writer layout".into());
    }
    Ok((base, state))
}

fn validate_update(fold: usize, before: &Fit, after: &Fit) -> Result<[usize; SCOPE_HEADS]> {
    let mut changed = [0; SCOPE_HEADS];
    for (head, (a, b)) in before.banks.iter().zip(&after.banks).enumerate() {
        if a.len() != b.len() {
            return Err(format!("fold {fold} head {head} changed serialized bank size").into());
        }
        for (old, new) in a.iter().zip(b) {
            if old.origin != new.origin {
                return Err(format!("fold {fold} head {head} replaced a baseline slot").into());
            }
            if old.point != new.point {
                if head >= SCOPE_HEADS {
                    return Err(format!("fold {fold} changed a frozen action bank").into());
                }
                changed[head] += 1;
            }
        }
    }
    Ok(changed)
}

pub(super) fn run(args: &[String]) -> Result<()> {
    let [root, codec, baseline, primary, repeat, gpu_ledger, gpu_sha, config, config_sha, output] =
        args
    else {
        return Err("pack requires ACT05_ROOT CODEC BASELINE_WORDS PRIMARY_WORDS REPEAT_WORDS GPU_FIT_SHA256_FILE GPU_FIT_SHA256 FIT_CONFIG FIT_CONFIG_SHA256 OUTPUT".into());
    };
    let root = Path::new(root);
    let folds = frozen_folds()?;
    let config = Ledger::read(Path::new(config), config_sha)?;
    let stage = provenance::verify_train(&config, &folds[FULL].sha256)?;
    config.matches_bytes("manifest.jsonl", FROZEN_MODELS.as_bytes())?;
    let codec = checked_read(Path::new(codec), CODEC_SHA256)?;
    config.matches_bytes("tokenizer.json", &codec)?;
    let baseline_bytes = checked_read(Path::new(baseline), BASELINE_SHA256)?;
    let baseline = read_fit(&baseline_bytes)?;

    let gpu_receipt = Ledger::read(Path::new(gpu_ledger), gpu_sha)?;
    gpu_receipt.verify_all()?;
    let physical = checked_read(Path::new(primary), gpu_receipt.digest("primary.words")?)?;
    let repeat = checked_read(Path::new(repeat), gpu_receipt.digest("repeat.words")?)?;
    if repeat != physical {
        return Err("independent physical fit outputs disagree".into());
    }
    let physical_hash = sha(&physical);
    let fit = read_fit(&physical)?;
    let changed = baseline
        .iter()
        .zip(&fit)
        .enumerate()
        .map(|(fold, (before, after))| validate_update(fold, before, after))
        .collect::<Result<Vec<_>>>()?;
    provenance::verify_fit(&gpu_receipt, &changed)?;

    publish(Path::new(output), |output| {
        let mut manifest = Vec::new();
        let mut model_hashes = String::new();
        let mut hashes = String::new();
        for (authority, fit) in folds.iter().zip(&fit) {
            let fold = authority.fold;
            let bytes = read_artifact(root, authority)?;
            let (old_reader, parent) = wire_sections(&bytes)?;
            let (act04, old_state) = nested(old_reader)?;
            let old = IntegerDiscreteModel::from_bytes(&bytes)?;
            let old_role = old.role_action().ok_or("baseline lacks matched reader")?;
            let old_binding = old
                .role_action_binding()
                .ok_or("baseline lacks fit binding")?;
            let old_reader_file = fold_path(root, fold).join("ordered-all.reader");
            let mut baseline_native = Vec::new();
            baseline[fold].state.write(&mut baseline_native);
            if old_role.rows().len() != WRITER_ROWS
                || old_role.bound_instruction() != Some(&baseline[fold].state)
                || old_state != baseline_native
                || old_reader != checked_read(&old_reader_file, &authority.reader_sha256)?
                || sha(parent) != PARENT_SHA256
                || sha(act04) != authority.nested_reader_sha256
                || old_binding.train_sha256 != TEACHER_SHA256
                || old_binding.fit_config_sha256 != authority.config_sha256
                || old.tokenizer_sha256() != Some(CODEC_SHA256)
            {
                return Err(format!(
                    "baseline fold {fold} lost frozen writer, binding or native words"
                )
                .into());
            }
            let binding = serde_json::json!({
                "study": "codex-4283",
                "fold": fold,
                "excluded_families": if fold == FULL { vec![] } else { vec![fold] },
                "train_rows": 2 * provenance::fold_pairs(fold),
                "seed": SEED,
                "teacher_sha256": stage.teacher_sha256,
                "codec_sha256": CODEC_SHA256,
                "parent_sha256": PARENT_SHA256,
                "baseline_model_sha256": authority.sha256,
                "baseline_config_sha256": authority.config_sha256,
                "baseline_reader_sha256": authority.reader_sha256,
                "nested_reader_sha256": authority.nested_reader_sha256,
                "baseline_fit_sha256": BASELINE_SHA256,
                "baseline_manifest_sha256": sha(FROZEN_MODELS.as_bytes()),
                "stage_receipt_sha256": config.digest("stage.json")?,
                "packet_sha256": stage.packet_sha256,
                "annotations_sha256": stage.annotations_sha256,
                "registration_sha256": config_sha,
                "registered_input_sha256": config.digests(),
                "gpu_fit_receipt_sha256": gpu_sha,
                "primary_physical_sha256": physical_hash,
                "repeat_physical_sha256": physical_hash,
                "slots_per_bank": fit.banks.each_ref().map(Vec::len),
                "changed_scope_slots": changed[fold],
            });
            let binding_bytes = serde_json::to_vec_pretty(&binding)?;
            let config_sha256 = sha(&binding_bytes);
            let reader = old_role
                .clone()
                .with_bound_instruction(fit.state.clone())?
                .to_bytes();
            let (packed_act04, packed_state) = nested(&reader)?;
            let mut native = Vec::new();
            fit.state.write(&mut native);
            if packed_act04 != act04 || packed_state != native || reader.len() != old_reader.len() {
                return Err(format!("fold {fold} altered ACT04 or native packing").into());
            }
            let artifact = pack_role_action(
                parent,
                &reader,
                &RoleActionBinding {
                    train_sha256: stage.packet_sha256.clone(),
                    fit_config_sha256: config_sha256.clone(),
                    seed: SEED,
                },
            )?;
            let (wire_reader, wire_parent) = wire_sections(&artifact)?;
            let loaded = IntegerDiscreteModel::from_bytes(&artifact)?;
            let checked = loaded.role_action().ok_or("packed reader missing")?;
            let recorded = loaded
                .role_action_binding()
                .ok_or("packed fit binding missing")?;
            if artifact.len() != bytes.len()
                || wire_parent != parent
                || wire_reader != reader
                || checked.to_bytes() != reader
                || checked.bound_instruction() != Some(&fit.state)
                || loaded.tokenizer_sha256() != Some(CODEC_SHA256)
                || recorded.train_sha256 != stage.packet_sha256
                || recorded.fit_config_sha256 != config_sha256
                || recorded.seed != SEED
            {
                return Err(
                    format!("fold {fold} failed D11 length, binding or exact readback").into(),
                );
            }

            let fold_dir = fold_path(output, fold);
            fs::create_dir(&fold_dir)?;
            write_new(&fold_dir.join("ordered-all.d11"), &artifact)?;
            write_new(&fold_dir.join("ordered-all.reader"), &reader)?;
            write_new(&fold_dir.join("binding.json"), &binding_bytes)?;
            let artifact_sha256 = loaded.artifact_sha256();
            let reader_sha256 = sha(&reader);
            writeln!(
                &mut model_hashes,
                "{artifact_sha256}  fold-{fold}/ordered-all.d11"
            )?;
            for (digest, file) in [
                (artifact_sha256, "ordered-all.d11"),
                (&reader_sha256, "ordered-all.reader"),
                (&config_sha256, "binding.json"),
            ] {
                writeln!(&mut hashes, "{digest}  fold-{fold}/{file}")?;
            }
            let mut entry = binding;
            entry["sha256"] = serde_json::json!(artifact_sha256);
            entry["reader_sha256"] = serde_json::json!(reader_sha256);
            entry["bytes"] = serde_json::json!(artifact.len());
            entry["baseline_bytes"] = serde_json::json!(bytes.len());
            entry["config_sha256"] = serde_json::json!(config_sha256);
            serde_json::to_writer(&mut manifest, &entry)?;
            manifest.push(b'\n');
        }
        write_new(&output.join("manifest.jsonl"), &manifest)?;
        write_new(&output.join("models.sha256"), model_hashes.as_bytes())?;
        writeln!(&mut hashes, "{}  manifest.jsonl", sha(&manifest))?;
        writeln!(
            &mut hashes,
            "{}  models.sha256",
            sha(model_hashes.as_bytes())
        )?;
        write_new(&output.join("PACK.sha256"), hashes.as_bytes())?;
        Ok(())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{write_point, write_word};

    // One slot per head. Vary an individual slot's coordinate or origin.
    fn words(change: Option<(usize, u32, i16)>) -> Result<Vec<u8>> {
        let mut wire = Vec::new();
        write_word(&mut wire, FIT_VERSION)?;
        for _ in 0..=FULL {
            for head in 0..HEADS {
                let (_, origin, coordinate) = change
                    .filter(|&(changed_head, _, _)| changed_head == head)
                    .unwrap_or((head, 0, 0));
                let mut point = [[0; 32]; 3];
                point[0][0] = coordinate;
                write_word(&mut wire, 1)?;
                write_word(&mut wire, origin)?;
                write_point(&mut wire, &point)?;
            }
        }
        Ok(wire)
    }

    #[test]
    fn only_bounded_scope_words_may_change() -> Result<()> {
        let baseline = read_fit(&words(None)?)?;
        let scope = read_fit(&words(Some((2, 0, 24)))?)?;
        assert_eq!(validate_update(0, &baseline[0], &scope[0])?, [0, 0, 1]);
        let replaced = read_fit(&words(Some((2, 1, 24)))?)?;
        assert!(validate_update(0, &baseline[0], &replaced[0]).is_err());
        let action = read_fit(&words(Some((3, 0, 1)))?)?;
        assert!(validate_update(0, &baseline[0], &action[0]).is_err());
        assert!(read_fit(&words(Some((2, 0, -25)))?).is_err());
        Ok(())
    }
}
