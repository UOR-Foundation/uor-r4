#![forbid(unsafe_code)]

mod writer_packet;

use serde_json::json;
use sha2::{Digest, Sha256};
use std::{env, path::PathBuf};
use writer_packet::{
    load_tokenizer, PacketReader, Pin, Result, FIT_INPUT_SHA256, FIT_TRUTH_SHA256,
    INTERNAL_INPUT_SHA256, SEEDS,
};

fn main() -> Result<()> {
    let paths: Vec<PathBuf> = env::args_os().skip(1).map(PathBuf::from).collect();
    let [tokenizer, packet] = paths.as_slice() else {
        return Err("expected TOKENIZER PACKET_DIR".into());
    };
    let tokenizer = load_tokenizer(tokenizer)?;
    let reader = PacketReader::new(&tokenizer)?;
    let fit_input = packet.join("fit.input.jsonl");
    let fit_truth = packet.join("fit.truth.jsonl");
    let internal_input = packet.join("internal.input.jsonl");
    let fit = reader.load_fit(
        Pin {
            path: &fit_input,
            sha256: FIT_INPUT_SHA256,
        },
        Pin {
            path: &fit_truth,
            sha256: FIT_TRUTH_SHA256,
        },
    )?;
    let internal = reader.load_internal_input(Pin {
        path: &internal_input,
        sha256: INTERNAL_INPUT_SHA256,
    })?;
    let unchecked_fit_truth = reader.load_internal_input(Pin {
        path: &fit_truth,
        sha256: INTERNAL_INPUT_SHA256,
    });
    let mislabeled_fit_truth = reader.load_fit(
        Pin {
            path: &fit_input,
            sha256: FIT_INPUT_SHA256,
        },
        Pin {
            path: &internal_input,
            sha256: FIT_TRUTH_SHA256,
        },
    );
    if !unchecked_fit_truth.is_err_and(|error| error.to_string().contains("checksum differs"))
        || !mislabeled_fit_truth.is_err_and(|error| error.to_string().contains("checksum differs"))
        || fit.orders(0).is_ok()
    {
        return Err("corruption or seed control was accepted".into());
    }

    let mut schedules = Vec::new();
    for seed in SEEDS {
        let order = fit.orders(seed)?;
        let mut sha = Sha256::new();
        for &index in order.iter().flatten() {
            sha.update(index.to_le_bytes());
        }
        schedules.push(json!({
            "seed": seed,
            "epochs":order.len(),
            "events":order.iter().map(Vec::len).sum::<usize>(),
            "flattened_schedule_sha256":hex::encode(sha.finalize()),
        }));
    }
    println!(
        "{}",
        serde_json::to_string_pretty(&json!({
            "schema": "uor-r4.p4-writer-packet-host-check/1",
            "fit_rows": fit.input.rows.len(),
            "fit_targets": fit.steps.len(),
            "fit_eos": fit.steps.iter().filter(|step| step.target==1).count(),
            "fit_licensed_rows": fit.truth.iter().filter(|row| row.supported).count(),
            "fit_qualified_rows": fit.truth.iter().filter(|row| !row.supported).count(),
            "internal_input_rows": internal.rows.len(),
            "internal_truth_access": false,
            "model_calls": 0,
            "gpu_calls": 0,
            "controls": ["fit truth supplied as internal input", "internal input supplied as fit truth", "unregistered seed"],
            "schedules": schedules,
        }))?
    );
    Ok(())
}
