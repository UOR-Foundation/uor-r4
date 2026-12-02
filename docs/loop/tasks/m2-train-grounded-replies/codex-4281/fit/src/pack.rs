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
    checked_read, publish, read_word, registration, sha, stage, write_new, Result, Source,
    BASELINE_SHA256, CODEC_SHA256, FULL, PARENT_SHA256, SEED, TEACHER_SHA256,
};

const FROZEN_MODELS: &str = include_str!("../../../codex-4278/fit/measured/models.jsonl");
const FIT_VERSION: u32 = 1;
const SCOPE_HEADS: usize = 3;

#[derive(Deserialize)]
pub(super) struct FrozenFold {
    fold: usize,
    bytes: usize,
    sha256: String,
    reader_sha256: String,
    nested_reader_sha256: String,
    config_sha256: String,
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

fn fold_path(root: &Path, fold: usize) -> PathBuf {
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

#[derive(Clone, Eq, PartialEq)]
struct Slot {
    origin: u32,
    point: Point,
}

pub(super) struct Fit {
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

pub(super) fn read_fit(bytes: &[u8]) -> Result<Vec<Fit>> {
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

fn wire_sections(bytes: &[u8]) -> Result<(&[u8], &[u8])> {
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

fn nested(reader: &[u8]) -> Result<(&[u8], &[u8])> {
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

pub(super) fn verify_folds(root: &Path, folds: &[FrozenFold], fits: &[Fit]) -> Result<String> {
    let mut sums = String::new();
    for (fold, fit) in folds.iter().zip(fits) {
        let bytes = read_artifact(root, fold)?;
        let reader_file = checked_read(
            &fold_path(root, fold.fold).join("ordered-all.reader"),
            &fold.reader_sha256,
        )?;
        let (wire_reader, parent) = wire_sections(&bytes)?;
        let (act04, state_bytes) = nested(wire_reader)?;
        let mut native = state_bytes;
        let state = Learned::read(&mut native)?;
        if wire_reader != reader_file
            || sha(parent) != PARENT_SHA256
            || sha(act04) != fold.nested_reader_sha256
            || !native.is_empty()
            || state != fit.state
        {
            return Err(format!("baseline fold {} lost original D11 state", fold.fold).into());
        }
        writeln!(
            &mut sums,
            "{}  fold-{}/ordered-all.d11",
            fold.sha256, fold.fold
        )?;
        writeln!(
            &mut sums,
            "{}  fold-{}/ordered-all.reader",
            fold.reader_sha256, fold.fold
        )?;
    }
    Ok(sums)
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
    let [root, codec, teacher, train, primary, repeat, config, config_sha, output] = args else {
        return Err("pack requires ACT05_ROOT CODEC TEACHER TRAIN_STAGE PRIMARY_WORDS REPEAT_WORDS FIT_CONFIG FIT_CONFIG_SHA256 OUTPUT".into());
    };
    let root = Path::new(root);
    let train = Path::new(train);
    let folds = frozen_folds()?;
    let baseline = checked_read(&train.join("baseline.words"), BASELINE_SHA256)?;
    let baseline = read_fit(&baseline)?;
    let physical = fs::read(primary)?;
    if fs::read(repeat)? != physical {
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
    let fold_receipt = verify_folds(root, &folds, &baseline)?;
    let source_bytes = read_artifact(root, &folds[FULL])?;
    let source = Source::read(&source_bytes, Path::new(codec))?;
    let census = stage::verify_train(train, Path::new(teacher), &source, &fold_receipt)?;
    drop(source);
    drop(source_bytes);
    let registered = registration::verify(
        Path::new(config),
        config_sha,
        census["packet_sha256"]
            .as_str()
            .ok_or("TRAIN packet has no identity")?,
    )?;
    let stage_receipt_sha256 = sha(&fs::read(train.join("stage.json"))?);

    publish(Path::new(output), |output| {
        let mut manifest = Vec::new();
        let mut model_hashes = String::new();
        let mut hashes = String::new();
        for (authority, fit) in folds.iter().zip(&fit) {
            let fold = authority.fold;
            let bytes = read_artifact(root, authority)?;
            let (old_reader, parent) = wire_sections(&bytes)?;
            let (act04, _) = nested(old_reader)?;
            let old = IntegerDiscreteModel::from_bytes(&bytes)?;
            let old_role = old.role_action().ok_or("baseline lacks matched reader")?;
            if old_role.rows().len() != 376
                || old_role.bound_instruction() != Some(&baseline[fold].state)
            {
                return Err(
                    format!("baseline fold {fold} lost frozen writer or native state").into(),
                );
            }
            let binding = serde_json::json!({
                "study": "codex-4281", "fold": fold, "excluded_families": if fold == FULL { vec![] } else { vec![fold] },
                "train_rows": if fold == FULL { 4096 } else { 3584 },
                "teacher_sha256": TEACHER_SHA256, "codec_sha256": CODEC_SHA256, "parent_sha256": PARENT_SHA256,
                "baseline_model_sha256": authority.sha256, "baseline_config_sha256": authority.config_sha256,
                "baseline_reader_sha256": authority.reader_sha256, "act04_sha256": authority.nested_reader_sha256,
                "baseline_fit_sha256": BASELINE_SHA256, "baseline_folds_sha256": census["folds_sha256"],
                "stage_receipt_sha256": stage_receipt_sha256, "packet_sha256": census["packet_sha256"],
                "annotations_sha256": census["annotations_sha256"], "registration_sha256": config_sha,
                "registered_input_sha256": registered,
                "primary_physical_sha256": physical_hash, "repeat_physical_sha256": physical_hash,
                "slots_per_bank": fit.banks.each_ref().map(Vec::len), "changed_scope_slots": changed[fold],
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
                    train_sha256: TEACHER_SHA256.to_owned(),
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
                || recorded.train_sha256 != TEACHER_SHA256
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
