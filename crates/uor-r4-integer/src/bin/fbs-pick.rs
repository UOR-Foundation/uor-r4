//! `fbs-pick` (22 Nov 2026): why does the served session pick a different token from the reference?
//!
//! `fbs-compare` showed the exported arithmetic matches its reference to `1.2e-4` of a query unit,
//! yet the session's token agrees on only 2-5 % of positions. Both sides claim "best-scoring
//! candidate, ties to the smaller token id", so the difference is in the candidate set or the tie
//! rule, not the arithmetic. This prints, per position, the session's token and kept cells beside the
//! reference's, so the cause is read off rather than guessed.
//!
//! Usage: `fbs-pick SNAPSHOT_JSON [--sequence N] [--show M]`

use std::process::ExitCode;

use uor_r4_integer::stack::{
    export_fbs_trunk_uorlut01, FbsReferenceSnaps, FbsTrunkSnapshot, IntegerStackModel,
};

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let Some(path) = args.next() else {
        eprintln!("usage: fbs-pick SNAPSHOT_JSON [--sequence N] [--show M]");
        return ExitCode::FAILURE;
    };
    let mut sequence = 24usize;
    let mut centroids = false;
    let mut show = 10usize;
    while let Some(a) = args.next() {
        match a.as_str() {
            "--writer-address" => centroids = args.next().as_deref() == Some("centroids"),
            "--sequence" => sequence = args.next().and_then(|v| v.parse().ok()).unwrap_or(24),
            "--show" => show = args.next().and_then(|v| v.parse().ok()).unwrap_or(10),
            other => {
                eprintln!("unknown argument {other}");
                return ExitCode::FAILURE;
            }
        }
    }
    match run(&path, sequence, show, centroids) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("fbs-pick: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run(path: &str, sequence: usize, show: usize, centroids: bool) -> Result<(), String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
    let snap: FbsTrunkSnapshot = serde_json::from_slice(&bytes).map_err(|e| format!("{path}: {e}"))?;
    uor_r4_integer::stack::set_export_writer_centroids(centroids);
    let artifact = export_fbs_trunk_uorlut01(&snap)
        .map_err(|e| format!("export: {e}"))?;
    let model = IntegerStackModel::parse(&artifact).map_err(|e| format!("parse: {e}"))?;
    // The mode has to survive both the write and the parse for the writer to see it.
    println!(
        "artifact writer_address: {:?}",
        model.shape().writer_address
    );

    // A fixed, deterministic sequence: the snapshot's own vocabulary walked from 1.
    let input: Vec<u32> = (1..=sequence as u32)
        .map(|t| t % snap.vocab.max(1) as u32)
        .collect();
    let reference = snap
        .forward_f32_each(&[input.as_slice()], true, FbsReferenceSnaps::INTEGER)
        .map_err(|e| format!("reference: {e}"))?;
    let reference = reference.first().ok_or("reference returned no sequence")?;

    let mut session = model.session();
    let mut shown = 0usize;
    let mut agree = 0usize;
    for (i, &token) in input.iter().enumerate() {
        let step = session.step_native(token).map_err(|e| format!("step {i}: {e}"))?;
        let Some(want) = reference.get(i) else { continue };
        if step.token == want.token {
            agree += 1;
            continue;
        }
        if shown < show {
            let ours: Vec<u32> = step.kept_cells.iter().copied().take(8).collect();
            let theirs: Vec<u32> = want.kept_cells.iter().copied().take(8).collect();
            println!(
                "position {i:3}: session token {:5} cells {:?}\n               reference token {:5} cells {:?}",
                step.token, ours, want.token, theirs
            );
            shown += 1;
        }
    }
    println!(
        "agreement: {agree}/{} positions; {} shown",
        reference.len().min(input.len()),
        shown
    );
    Ok(())
}
