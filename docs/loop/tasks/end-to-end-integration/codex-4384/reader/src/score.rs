use std::collections::BTreeSet;
use std::io::{self, Write};
use std::path::Path;

use serde::Serialize;
use uor_r4_native_vector::Q31FirstPickRead;
use v3_occurrence_read::{Role, Selection, CARRY_ENCODING};

use crate::contract::{
    check_pin, json_lines, pinned_bytes, Arm, Capture, Manifest, Result, CANDIDATE_POLICY,
    FIT_SCHEMA, STATE_CONVENTION, WIDTH,
};
use crate::device::Device;
use crate::probe::Candidate;

const STOCK_CUBIN_SHA256: &str = "202537a115e088a36e299fb3af4eb5f767fbb989d49bc7a07723580f16177186";

#[derive(Serialize)]
struct SelectionRow {
    kind: &'static str,
    prefix_index: usize,
    role: &'static str,
    token_id: u16,
}

#[derive(Serialize)]
struct RankRow<'a> {
    case_id: &'a str,
    arm: Arm,
    model_sha256: &'a str,
    read_sha256: &'a str,
    prefix_u16le_sha256: &'a str,
    query_prefix_index: usize,
    candidate_count: usize,
    pick: u32,
    selected: SelectionRow,
    candidates: Vec<Candidate>,
}

fn opening_device(stock: &str, stock_pin: &str, rank: &str, rank_pin: &str) -> Result<Device> {
    if stock_pin != STOCK_CUBIN_SHA256 {
        return Err("stock SHA-256 differs from the registered 4383 cubin".into());
    }
    Device::new(
        pinned_bytes(Path::new(stock), stock_pin)?,
        pinned_bytes(Path::new(rank), rank_pin)?,
    )
}

fn fit_manifest(path: &Path, pin: &str, training_image_pin: &str) -> Result<Manifest> {
    check_pin(training_image_pin)?;
    let fit: Manifest = serde_json::from_slice(&pinned_bytes(path, pin)?)?;
    check_pin(&fit.model_sha256)?;
    check_pin(&fit.tokenizer_sha256)?;
    check_pin(&fit.capture_sha256)?;
    if fit.schema != FIT_SCHEMA
        || fit.width != WIDTH
        || fit.head_bytes != 9 + 24 * WIDTH
        || fit.state_convention != STATE_CONVENTION
        || fit.carry_encoding != CARRY_ENCODING
        || fit.candidate_policy != CANDIDATE_POLICY
        || fit.native_device_image_sha256[2] != training_image_pin
    {
        return Err("frozen fit does not match the previous carry or stock read contract".into());
    }
    Ok(fit)
}

fn write_row(output: &mut impl Write, value: &impl Serialize) -> Result<()> {
    serde_json::to_writer(&mut *output, value)?;
    output.write_all(b"\n")?;
    Ok(())
}

fn score(
    device: &Device,
    captures: &[u8],
    read_bytes: &[u8],
    fit: &Manifest,
    arm: Arm,
) -> Result<()> {
    let read = Q31FirstPickRead::from_bytes(read_bytes)?;
    if read_bytes.len() != fit.head_bytes || read.to_bytes() != read_bytes {
        return Err("read artifact did not round-trip exactly".into());
    }
    let mut seen = BTreeSet::new();
    let mut trace = Vec::new();
    for capture in json_lines::<Capture>(captures) {
        let capture = capture?;
        capture.checked(&fit.model_sha256, &fit.tokenizer_sha256)?;
        if !seen.insert(capture.case_id.clone()) {
            return Err("duplicate case ID in capture".into());
        }
        let (probe, batch) = capture.probe()?;
        let device = device
            .replay(&probe, &read)
            .map_err(|error| format!("{}: {error}", capture.case_id))?;
        let portable = probe.portable(&read)?;
        let pick = probe
            .check(&device, &portable)
            .map_err(|error| format!("{}: {error}", capture.case_id))?;
        let historical_replay = batch.replay_serialized(read_bytes)?;
        if device.read != historical_replay {
            return Err(format!("4383 incremental parity differs at {}", capture.case_id).into());
        }
        let elected = &batch.elections(&historical_replay.picks)?[0];
        let candidates = probe.scored(&device);
        let chosen = &candidates[(pick - 1) as usize];
        let Selection::Source(address) = elected.selected else {
            return Err(format!("missing positive source at {}", capture.case_id).into());
        };
        if elected.pick != pick
            || elected.query.prefix_index != probe.query_prefix_index
            || elected.source_count != candidates.len()
            || address.prefix_index != chosen.prefix_index
            || address.token_id != chosen.token_id
            || address.role != Role::UserSourceContent
        {
            return Err(format!("4383 original occurrence differs at {}", capture.case_id).into());
        }
        write_row(
            &mut trace,
            &RankRow {
                case_id: &capture.case_id,
                arm,
                model_sha256: &fit.model_sha256,
                read_sha256: fit.gates.for_arm(arm),
                prefix_u16le_sha256: &capture.prefix_u16le_sha256,
                query_prefix_index: probe.query_prefix_index,
                candidate_count: candidates.len(),
                pick,
                selected: SelectionRow {
                    kind: "source",
                    prefix_index: chosen.prefix_index,
                    role: chosen.role,
                    token_id: chosen.token_id,
                },
                candidates,
            },
        )?;
    }
    io::stdout().lock().write_all(&trace)?;
    Ok(())
}

pub fn dispatch() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [command, stock, stock_pin, rank, rank_pin] if command == "finite" => {
            let device = opening_device(stock, stock_pin, rank, rank_pin)?;
            write_row(
                &mut io::stdout().lock(),
                &crate::finite::controls(|probe, read| device.replay(probe, read))?,
            )
        }
        [command, stock, stock_pin, rank, rank_pin, capture, capture_pin, fit, fit_pin, arm, extra @ ..]
            if (command == "score" && extra.is_empty())
                || (command == "score-reloaded" && extra.len() == 1) =>
        {
            // A different training image can produce the same lossless gate format.
            // The scorer still loads only the original registered stock serving image.
            let training_image_pin = extra.first().unwrap_or(stock_pin);
            let fit_path = Path::new(fit);
            let fit = fit_manifest(fit_path, fit_pin, training_image_pin)?;
            if fit.capture_sha256 != *capture_pin {
                return Err("capture SHA-256 differs from the frozen 4383 fit capture".into());
            }
            let captures = pinned_bytes(Path::new(capture), capture_pin)?;
            let arm = Arm::parse(arm)?;
            let read = pinned_bytes(&fit_path.with_file_name(arm.head_file()), fit.gates.for_arm(arm))?;
            let device = opening_device(stock, stock_pin, rank, rank_pin)?;
            score(&device, &captures, &read, &fit, arm)
        }
        _ => Err(
            "usage: source-rank finite STOCK_CUBIN STOCK_SHA RANK_CUBIN RANK_SHA | score STOCK_CUBIN STOCK_SHA RANK_CUBIN RANK_SHA CAPTURE CAPTURE_SHA FIT_JSON FIT_SHA ARM | score-reloaded <same score arguments> TRAINING_CUBIN_SHA".into(),
        ),
    }
}
