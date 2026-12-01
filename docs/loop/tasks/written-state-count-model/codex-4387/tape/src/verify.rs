use super::{Result, Sha256, DIGEST_FIELDS};
use serde_json::Value;
use sha2::Digest;
use std::{fs::File, io::BufReader, path::Path};

fn fields(value: &Value, key: &str) -> Result<u64> {
    value[key]
        .as_u64()
        .ok_or_else(|| format!("missing integer {key}").into())
}

fn list<'a>(value: &'a Value, key: &str) -> Result<&'a [Value]> {
    value[key]
        .as_array()
        .map(Vec::as_slice)
        .ok_or_else(|| format!("missing array {key}").into())
}

pub fn verify(tape: &Path, oracle: &Path, coordinates: &Path) -> Result<()> {
    let tape: Value = serde_json::from_reader(BufReader::new(File::open(tape)?))?;
    let oracle: Value = serde_json::from_reader(BufReader::new(File::open(oracle)?))?;
    let coordinates: Value = serde_json::from_reader(BufReader::new(File::open(coordinates)?))?;
    let coordinates = list(&coordinates, "stages")?;
    let stages = list(&tape, "stages")?;
    let witnesses = list(&oracle, "stages")?;
    if coordinates.len() != stages.len()
        || stages.len() != 3
        || witnesses.len() != stages.len()
        || tape["train_tokens"]["sha256"] != oracle["train_tokens_file_sha256"]
        || tape["train_mask"]["sha256"] != oracle["train_mask_file_sha256"]
    {
        return Err("TRAIN pins or stage count disagree with oracle".into());
    }
    let mut lane_count = 0;
    for ((stage, witness), coordinate) in stages.iter().zip(witnesses).zip(coordinates) {
        let stage_no = fields(stage, "stage")?;
        let lanes = list(stage, "lanes")?;
        let expected_lanes = list(witness, "lanes")?;
        if stage["stage"] != coordinate["stage"]
            || stage["stage"] != witness["stage"]
            || stage["phase"] != witness["phase"]
            || lanes.len() != super::BATCH
            || expected_lanes.len() != lanes.len()
        {
            return Err(format!("stage {stage_no}: lane count or identity mismatch").into());
        }
        for (actual, expected, metric) in [
            (&stage["steps"], &witness["steps_in_stage"], "steps"),
            (
                &stage["steps_total"],
                &witness["steps_total"],
                "steps_total",
            ),
            (
                &stage["planned_dialogues"],
                &witness["dialogues_in_stage"],
                "dialogues",
            ),
            (
                &stage["census"]["input_positions"],
                &witness["tokens_seen"],
                "inputs",
            ),
            (
                &stage["census"]["supervised_targets"],
                &witness["supervised_targets"],
                "targets",
            ),
            (
                &stage["census"]["supervised_eos_targets"],
                &witness["eos_targets"],
                "EOS targets",
            ),
            (
                &stage["census"]["weighted_target_units"],
                &witness["nominal_weighted_target_count"],
                "weighted target units",
            ),
            (
                &stage["census"]["cross_window_supervised_targets"],
                &witness["supervised_window_end_targets"],
                "window end targets",
            ),
        ] {
            if !actual.is_u64() || actual != expected {
                return Err(format!(
                    "stage {stage_no} {metric}: got {actual}, expected {expected}"
                )
                .into());
            }
        }
        let mut stage_hash = Sha256::new();
        let mut extent_count = 0u64;
        for (index, (lane, expected)) in lanes.iter().zip(expected_lanes).enumerate() {
            if fields(lane, "lane")? != index as u64
                || lane["lane"] != expected["lane"]
                || lane["planned_positions"] != expected["scheduled_positions"]
            {
                return Err(format!("stage {stage_no} lane {index}: schedule mismatch").into());
            }
            for key in DIGEST_FIELDS {
                if !lane[key].is_string() || lane[key] != expected[key] {
                    return Err(format!("stage {stage_no} lane {index}: {key} mismatch").into());
                }
            }
            let mut lane_hash = Sha256::new();
            let mut next = 0;
            for span in list(lane, "spans")? {
                let coords = span.as_array().ok_or("span is not an array")?;
                if coords.len() != 3 {
                    return Err("span needs logical start, source start and length".into());
                }
                let (logical, source, len) = (
                    coords[0].as_u64().ok_or("invalid span logical start")?,
                    coords[1].as_u64().ok_or("invalid span source start")?,
                    coords[2].as_u64().ok_or("invalid span length")?,
                );
                if logical != next || len == 0 {
                    return Err(format!(
                        "stage {stage_no} lane {index}: noncontiguous/empty span at {logical}"
                    )
                    .into());
                }
                next = logical.checked_add(len).ok_or("span length overflow")?;
                for coord in [logical, source, len] {
                    lane_hash.update(coord.to_le_bytes());
                }
                extent_count += 1;
            }
            if next != fields(expected, "prefix_positions")? {
                return Err(
                    format!("stage {stage_no} lane {index}: wrong lane prefix length").into(),
                );
            }
            stage_hash.update(lane_hash.finalize());
            lane_count += 1;
        }
        let digest = format!("{:x}", stage_hash.finalize());
        if coordinate["coordinates"]["sha256"].as_str() != Some(&digest)
            || fields(&coordinate["coordinates"], "consumed_extents")? != extent_count
        {
            return Err(format!(
                "stage {stage_no}: coordinate mismatch ({extent_count} extents, {digest})"
            )
            .into());
        }
        println!("stage {stage_no} coordinates {extent_count} {digest}");
    }
    println!("Verified {lane_count} lanes against the frozen-trainer oracle");
    Ok(())
}
