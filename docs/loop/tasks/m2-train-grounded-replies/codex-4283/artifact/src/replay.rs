// Use the predecessor's complete typed query builder and 29-word/four-arm wire
// writer unchanged. This study supplies its own checked manifest and cohort.
#![allow(dead_code)]
include!("../../../codex-4281/fit/src/replay.rs");

use std::collections::{BTreeMap, BTreeSet};

const HELD_ROWS: usize = 256;

#[derive(Deserialize)]
struct HeldFold {
    #[serde(flatten)]
    artifact: ManifestRow,
    bytes: usize,
    parent_sha256: String,
    nested_reader_sha256: String,
    #[serde(default)]
    packet_sha256: Option<String>,
}

fn candidate_binding(
    directory: &Path,
    value: &serde_json::Value,
    entry: &HeldFold,
    baseline: &pack::FrozenFold,
) -> Result<String> {
    let binding = checked_read(
        &directory.join("binding.json"),
        &entry.artifact.config_sha256,
    )?;
    let binding: serde_json::Value = serde_json::from_slice(&binding)?;
    let mut manifest_binding = value.clone();
    let fields = manifest_binding
        .as_object_mut()
        .ok_or("manifest row is not an object")?;
    for field in [
        "sha256",
        "reader_sha256",
        "bytes",
        "baseline_bytes",
        "config_sha256",
    ] {
        fields.remove(field);
    }
    if manifest_binding != binding
        || binding["study"] != "codex-4283"
        || binding["baseline_model_sha256"] != baseline.sha256
        || binding["baseline_manifest_sha256"] != sha(pack::FROZEN_MODELS.as_bytes())
        || binding["baseline_reader_sha256"] != baseline.reader_sha256
        || binding["baseline_config_sha256"] != baseline.config_sha256
        || binding["baseline_fit_sha256"] != super::BASELINE_SHA256
        || binding["seed"] != super::SEED
        || value["baseline_bytes"] != baseline.bytes
    {
        return Err(format!(
            "candidate fold {} manifest disagrees with its bound study",
            baseline.fold
        )
        .into());
    }
    entry
        .packet_sha256
        .clone()
        .ok_or_else(|| "candidate manifest lacks actual TRAIN packet identity".into())
}

fn load_held_models(
    models: &Path,
    manifest_bytes: &[u8],
) -> Result<(IntegerDiscreteModel, Learned, bool)> {
    let is_baseline = manifest_bytes == pack::FROZEN_MODELS.as_bytes();
    let manifest: Vec<serde_json::Value> = std::str::from_utf8(manifest_bytes)?
        .lines()
        .map(serde_json::from_str)
        .collect::<std::result::Result<_, _>>()?;
    if manifest.len() != FULL + 1 {
        return Err("model manifest lacks all nine folds".into());
    }
    let folds = pack::frozen_folds()?;
    let mut enrolled = None;
    let mut common_packet = None;
    for (baseline, value) in folds.iter().zip(&manifest) {
        let fold = baseline.fold;
        let entry: HeldFold = serde_json::from_value(value.clone())?;
        let artifact = &entry.artifact;
        if artifact.fold != fold || entry.bytes != baseline.bytes {
            return Err(format!("model manifest fold {fold} lost order or fixed size").into());
        }
        let directory = pack::fold_path(models, fold);
        let bytes = checked_read(&directory.join("ordered-all.d11"), &artifact.sha256)?;
        let (wire_reader, parent) = pack::wire_sections(&bytes)?;
        let (nested, _) = pack::nested(wire_reader)?;
        let model = IntegerDiscreteModel::from_bytes(&bytes)?;
        let reader = model.role_action().ok_or("model lacks ACT05 reader")?;
        let binding = model
            .role_action_binding()
            .ok_or("model lacks fit binding")?;
        let train_sha = if is_baseline {
            TEACHER_SHA256.to_owned()
        } else {
            let packet = candidate_binding(&directory, value, &entry, baseline)?;
            if common_packet
                .as_ref()
                .is_some_and(|registered| registered != &packet)
            {
                return Err("candidate folds bind different TRAIN packets".into());
            }
            common_packet = Some(packet.clone());
            if binding.seed != super::SEED {
                return Err(format!("candidate fold {fold} has an unexpected seed").into());
            }
            packet
        };
        if bytes.len() != baseline.bytes
            || sha(parent) != super::PARENT_SHA256
            || entry.parent_sha256 != super::PARENT_SHA256
            || sha(nested) != baseline.nested_reader_sha256
            || entry.nested_reader_sha256 != baseline.nested_reader_sha256
            || reader.to_bytes() != wire_reader
            || wire_reader
                != checked_read(
                    &directory.join("ordered-all.reader"),
                    &artifact.reader_sha256,
                )?
            || model.tokenizer_sha256() != Some(CODEC_SHA256)
            || model.role_action_sha256() != Some(artifact.reader_sha256.as_str())
            || binding.fit_config_sha256 != artifact.config_sha256
            || binding.train_sha256 != train_sha
        {
            return Err(
                format!("fold {fold} lacks the exact declared reader, parent or binding").into(),
            );
        }
        if fold == FULL {
            let state = reader
                .bound_instruction()
                .ok_or("artifact is missing learned state")?
                .clone();
            enrolled = Some((model, state, is_baseline));
        }
    }
    enrolled.ok_or_else(|| "manifest has no pooled fold".into())
}

pub(super) fn run_held(args: &[String]) -> Result<()> {
    let [base, codec, models, manifest_sha, reference, reference_sha, output] = args else {
        return Err("replay requires ACT05_ROOT CODEC MODELS MODEL_MANIFEST_SHA256 REFERENCE REFERENCE_SHA256 OUTPUT".into());
    };
    checked_read(
        &Path::new(base).join("manifest.jsonl"),
        &sha(pack::FROZEN_MODELS.as_bytes()),
    )?;
    let reference = checked_read(Path::new(reference), reference_sha)?;
    let rows: Vec<Row> = serde_json::from_slice(&reference)?;
    let mut ids = BTreeSet::new();
    if rows.len() != HELD_ROWS
        || rows.iter().any(|row| {
            row.cohort != "fresh" || row.fold != FULL || row.id.is_empty() || !ids.insert(&row.id)
        })
    {
        return Err("replay requires 256 unique fresh reference rows all bound to fold 8".into());
    }

    let models = Path::new(models);
    let manifest = checked_read(&models.join("manifest.jsonl"), manifest_sha)?;
    let (model, state, baseline) = load_held_models(models, &manifest)?;
    let source = Source::from_model(model, Path::new(codec))?;
    let binding = source
        .model
        .role_action_binding()
        .ok_or("missing pooled fit binding")?;
    let output = Path::new(output);
    publish(output, |output| {
        let mut device = new_output(&output.join("queries.bin"))?;
        let mut expected = new_output(&output.join("rust.words"))?;
        let mut details = new_output(&output.join("rust.jsonl"))?;
        let mut inspection = Some(new_output(&output.join("source-inventory.jsonl"))?);
        write_word(&mut device, TRAIN_SCHEMA)?;
        write_word(&mut device, u32::try_from(rows.len())?)?;
        let mut counts = [[0; 12]; 4];
        for row in &rows {
            run_row(
                row,
                &source,
                &state,
                &mut device,
                &mut expected,
                &mut details,
                &mut counts,
                &mut inspection,
            )?;
        }
        device.flush()?;
        expected.flush()?;
        details.flush()?;
        if let Some(output) = &mut inspection {
            output.flush()?;
        }
        let mut summary = new_output(&output.join("rust.json"))?;
        serde_json::to_writer_pretty(
            &mut summary,
            &serde_json::json!({
                "reference_sha256":reference_sha,
                "models_manifest_sha256":manifest_sha,
                "artifact_sha256":source.model.artifact_sha256(),
                "artifact_role":if baseline { "baseline" } else { "candidate" },
                "artifact_fit":binding,
                "fold":FULL,
                "cases":HELD_ROWS,
                "fields":["enrolled","structural","complete","exact_scope_addresses","correct_scope_polarity","false_take",
                          "correct_first_role","correct_pending","role_source_overlap","pending_source_overlap","tied","no_witness"],
                "arms":ARMS.into_iter().zip(counts).collect::<BTreeMap<_,_>>(),
            }),
        )?;
        summary.flush()?;
        Ok(())
    })
}
