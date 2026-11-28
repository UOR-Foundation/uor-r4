#![allow(dead_code)]
include!(env!("COMPACT_REPLAY"));

use std::{collections::BTreeMap, path::Path};

const RESPONSE_CAP: usize = 128;
const BOS: u16 = 0;
const EOS: u16 = 1;

#[derive(Deserialize)]
struct CapturedStep {
    greedy_token: u16,
}

#[derive(Deserialize)]
struct CapturedNative {
    before: State,
    after: State,
    first: CapturedStep,
    emitted: Vec<u16>,
}

#[derive(Deserialize)]
struct CapturedArm {
    native: CapturedNative,
}

#[derive(Deserialize)]
struct CapturedPair {
    pair_id: usize,
    a: CapturedArm,
    b: CapturedArm,
}

#[derive(Deserialize)]
struct Case {
    id: usize,
    pair: usize,
    condition: String,
    split: Option<String>,
    prompt_ids: Vec<u16>,
    emitted_ids: Vec<u16>,
    wrong_occurrence: Option<Value>,
}

#[derive(Deserialize)]
struct SourceTrace {
    committed_ids: Vec<u16>,
    state_before_release_feedback_sha256: String,
    state_after_sha256: String,
    native_release_id: u16,
}

#[derive(Deserialize)]
struct ReleaseTrace {
    decision: RecordedDecision,
}

#[derive(Deserialize)]
struct RecordedDecision {
    native_id: u16,
    committed_id: Option<u16>,
}

#[derive(Deserialize)]
struct ServedTrace {
    prefix: Vec<u16>,
    emitted: Vec<u16>,
    stop: String,
    source_action: SourceTrace,
    release_action: Option<ReleaseTrace>,
}

fn read_lines<T: serde::de::DeserializeOwned>(path: &Path) -> Result<Vec<T>> {
    BufReader::new(fs::File::open(path)?)
        .lines()
        .map(|line| Ok(serde_json::from_str(&line?)?))
        .collect()
}

fn state_hash(state: &State) -> String {
    let mut digest = Sha256::new();
    for field in [&state.carry, &state.shift_hist] {
        for &word in field.iter().flatten() {
            digest.update(word.to_le_bytes());
        }
    }
    digest.update(state.tokens_seen.to_le_bytes());
    hex::encode(digest.finalize())
}

fn case_arms(panel: &str, case: &Case) -> Vec<&'static str> {
    let mut arms = vec!["native", "aligned", "disabled"];
    if panel == "natural" {
        if case.split.as_deref() == Some("reserved_from_public_train") {
            arms.push("exchanged");
        }
        if case.wrong_occurrence.is_some() {
            arms.push("wrong");
        }
    }
    arms
}

fn trace_paths(panel: &Path) -> Result<Vec<std::path::PathBuf>> {
    let mut paths = Vec::new();
    for arm in fs::read_dir(panel)? {
        let arm = arm?;
        if arm.file_type()?.is_dir() {
            for row in fs::read_dir(arm.path())? {
                let row = row?;
                if row.file_type()?.is_dir() {
                    paths.push(row.path().join("trace.json"));
                }
            }
        }
    }
    paths.sort_unstable();
    Ok(paths)
}

struct ReplayRow {
    id: usize,
    copied: Vec<u16>,
    captured: CapturedNative,
    arms: BTreeMap<u16, Vec<(&'static str, ServedTrace)>>,
}

fn read_panel(
    panel: &str,
    expected_rows: usize,
    cases: &Path,
    cuda: &Path,
    served: &Path,
) -> Result<Vec<ReplayRow>> {
    let all = read_lines::<Case>(&cases.join("cases.jsonl"))?;
    let captured = read_lines::<CapturedPair>(cuda)?;
    if all.len() != expected_rows || captured.len() * 2 != expected_rows {
        return Err(format!(
            "wrong input cardinality for {panel}: cases={}, captured_pairs={}",
            all.len(),
            captured.len()
        )
        .into());
    }
    let mut expected_paths = Vec::new();
    for case in &all {
        for arm in case_arms(panel, case) {
            expected_paths.push(served.join(arm).join(format!("{:04}/trace.json", case.id)));
        }
    }
    expected_paths.sort_unstable();
    if trace_paths(served)? != expected_paths {
        return Err(format!(
            "{panel}: actual ordinary trace paths differ from the expected arm set"
        )
        .into());
    }
    let mut output = Vec::new();
    for (index, (pair, cases)) in captured.into_iter().zip(all.chunks_exact(2)).enumerate() {
        for (side, (capture, case)) in [pair.a.native, pair.b.native]
            .into_iter()
            .zip(cases)
            .enumerate()
        {
            let check = || -> Result<BTreeMap<u16, Vec<(&'static str, ServedTrace)>>> {
                if pair.pair_id != index + 1
                    || case.pair != pair.pair_id
                    || case.id != 2 * index + side + 1
                    || case.condition != ["stop", "continue"][side]
                    || !(1..RESPONSE_CAP).contains(&case.emitted_ids.len())
                    || capture.before.tokens_seen as usize + 1
                        != case.prompt_ids.len() + case.emitted_ids.len()
                    || capture.after.tokens_seen != capture.before.tokens_seen + 1
                    || capture.emitted.as_slice() != [capture.first.greedy_token]
                {
                    return Err("release capture does not match case identity or position".into());
                }
                let before = state_hash(&capture.before);
                let after = state_hash(&capture.after);
                let mut arms: BTreeMap<_, Vec<_>> = BTreeMap::new();
                for arm in case_arms(panel, case) {
                    let filename = served.join(arm).join(format!("{:04}/trace.json", case.id));
                    let trace: ServedTrace = serde_json::from_slice(&fs::read(filename)?)?;
                    let copied = case.emitted_ids.as_slice();
                    let first = *trace
                        .emitted
                        .get(copied.len())
                        .ok_or("missing first release ID")?;
                    let observed_native = capture.first.greedy_token;
                    if trace.prefix != case.prompt_ids
                        || !trace.emitted.starts_with(copied)
                        || trace.source_action.committed_ids != copied
                        || trace.source_action.state_before_release_feedback_sha256 != before
                        || trace.source_action.state_after_sha256 != after
                        || trace.source_action.native_release_id != observed_native
                    {
                        return Err(format!("{arm} source/release state mismatch").into());
                    }
                    match (arm, &trace.release_action) {
                        ("native", None) if first == observed_native => {}
                        (mode, Some(release))
                            if mode != "native"
                                && release.decision.native_id == observed_native
                                && release.decision.committed_id.unwrap_or(observed_native)
                                    == first => {}
                        _ => return Err(format!("{arm} release trace/ID mismatch").into()),
                    }
                    arms.entry(first).or_default().push((arm, trace));
                }
                Ok(arms)
            };
            let arms = check().map_err(|error| format!("{panel} case {}: {error}", case.id))?;
            output.push(ReplayRow {
                id: case.id,
                copied: case.emitted_ids.clone(),
                captured: capture,
                arms,
            });
        }
    }
    Ok(output)
}

fn decode_tail(
    engine: &Engine,
    model: &ButterflyV3Model,
    row: &ReplayRow,
    first: u16,
) -> Result<(Vec<u16>, &'static str, usize)> {
    let mut emitted = row.copied.clone();
    emitted.push(first);
    if let Some(stop) = terminal(first, [EOS, EOS]) {
        return Ok((emitted, stop, 0));
    }
    let remaining = RESPONSE_CAP - emitted.len();
    if remaining == 0 {
        return Ok((emitted, "cap", 0));
    }
    let cfg = model.cfg;
    let state = &row.captured.after;
    if usize::from(first) >= cfg.vocab
        || state.carry.len() != cfg.layers
        || state.shift_hist.len() != cfg.layers
        || state.carry.iter().any(|v| v.len() != cfg.dim)
        || state.shift_hist.iter().any(|v| v.len() != 3 * cfg.dim)
    {
        return Err("invalid captured native state or committed vocabulary ID".into());
    }
    let rollout = engine.launch(
        cfg,
        state,
        Request {
            inputs: &[first],
            rollout: true,
            steps: remaining,
            // Trace-only targets do not influence the compact kernel's free greedy output.
            targets: [EOS, EOS],
            eos: [EOS, EOS],
        },
    )?;
    let count = rollout.n_emitted;
    if !(1..=remaining).contains(&count) {
        return Err("invalid CUDA rollout count".into());
    }
    for tokens in rollout.trace.chunks_exact(trace_stride(cfg)).take(count) {
        emitted.push(
            *model
                .vocab_inv
                .get(usize::try_from(tokens[0])?)
                .ok_or("CUDA routed token outside vocabulary")?,
        );
    }
    let last = *emitted.last().ok_or("empty emitted tail")?;
    let stop = match terminal(last, [EOS, EOS]) {
        Some(stop) => stop,
        None if count == remaining => "cap",
        None => return Err("short CUDA tail without a terminal token".into()),
    };
    Ok((emitted, stop, count))
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (check_only, args) = match args.as_slice() {
        [flag, rest @ ..] if flag == "--check" => (true, rest),
        args => (false, args),
    };
    let [cubin, model, served, natural, explicit, previous, natural_cuda, prior_frozen] = args
    else {
        return Err("usage: replay [--check] CUBIN MODEL SERVED NATURAL_CASES EXPLICIT_CASES PREVIOUS_CASES NATURAL_CUDA PRIOR_FROZEN".into());
    };
    let frozen = Path::new(prior_frozen);
    let served = Path::new(served);
    let panels = [
        ("natural", 72, natural, Path::new(natural_cuda).to_owned()),
        (
            "explicit",
            16,
            explicit,
            frozen.join("regression/cuda.jsonl"),
        ),
        ("previous", 12, previous, frozen.join("natural/cuda.jsonl")),
    ];
    let mut inputs = Vec::new();
    for (panel, size, cases, cuda) in panels {
        inputs.push((
            panel,
            read_panel(panel, size, Path::new(cases), &cuda, &served.join(panel))?,
        ));
    }
    let arms: usize = inputs
        .iter()
        .flat_map(|(_, r)| r)
        .flat_map(|r| r.arms.values())
        .map(Vec::len)
        .sum();
    if arms != 373 {
        return Err(format!("expected 373 ordinary arms, got {arms}").into());
    }
    if check_only {
        println!("{}", json!({"verified_release_inputs":arms}));
        return Ok(());
    }
    let (model, engine, artifact_sha256, cubin_sha256) = load_engine(cubin, model)?;
    let mut checked = 0;
    let mut mismatches = 0;
    let mut unique_replays = 0;
    let mut device_rollouts = 0;
    let mut device_proposed_ids = 0;
    let mut terminals_or_cap_without_rollout = 0;
    let mut by_panel = BTreeMap::<&str, usize>::new();
    let mut out = BufWriter::new(io::stdout().lock());
    for (panel, rows) in inputs {
        for row in rows {
            for (&first, arms) in &row.arms {
                let (emitted, stop, device_steps) = decode_tail(&engine, &model, &row, first)?;
                unique_replays += 1;
                device_rollouts += usize::from(device_steps != 0);
                device_proposed_ids += device_steps;
                terminals_or_cap_without_rollout += usize::from(device_steps == 0);
                for (arm, trace) in arms {
                    let exact = emitted == trace.emitted && stop == trace.stop;
                    checked += 1;
                    *by_panel.entry(panel).or_default() += 1;
                    mismatches += usize::from(!exact);
                    writeln!(
                        out,
                        "{}",
                        json!({
                            "panel":panel,"id":row.id,"arm":arm,"first_commit":first,
                            "device_steps":device_steps,"emitted":emitted,"stop":stop,
                            "exact_ids_and_stop":exact,
                        })
                    )?;
                }
            }
        }
    }
    out.flush()?;
    eprintln!(
        "{}",
        json!({
            "schema":"uor-r4.v3-release-free-tail/1","checked":checked,"mismatches":mismatches,
        "arms_by_panel":by_panel,"unique_row_first_id":unique_replays,"device_rollouts":device_rollouts,
        "device_proposed_ids":device_proposed_ids,
        "terminals_or_cap_without_rollout":terminals_or_cap_without_rollout,
            "artifact_sha256":artifact_sha256,"cubin_sha256":cubin_sha256,
            "gpu":engine.gpu_name,"gpu_cc":engine.gpu_cc,
        })
    );
    if mismatches != 0 {
        return Err("CUDA free tail differs from earlier ordinary-client traces".into());
    }
    Ok(())
}
