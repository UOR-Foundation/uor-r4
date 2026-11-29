//! Independently reconstruct the frozen writer state at each actually reached token boundary.
use serde::Deserialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fs,
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
#[allow(dead_code)]
mod canonical {
    include!("../../../codex-4386/historical-device/src/main.rs");
    pub(super) fn first_proposals(
        weights: &[u8],
        cubin: &[u8],
        prefixes: &[&Vec<u16>],
    ) -> Result<Vec<(u16, serde_json::Value)>> {
        let batch: Vec<_> = prefixes.iter().map(|p| (p.as_slice(), 1)).collect();
        evaluate(weights, cubin, &batch, true)?
            .into_iter()
            .map(|trace| {
                Ok((
                    trace.emitted[0],
                    serde_json::to_value(&trace.state_boundaries[0])?,
                ))
            })
            .collect()
    }
}

#[derive(Deserialize)]
struct Projection {
    rows: Vec<Prompt>,
}
#[derive(Deserialize)]
struct Prompt {
    id: usize,
    prefix: Vec<u16>,
}
#[derive(Deserialize)]
struct Capture {
    id: usize,
    arm: String,
    response_bytes: Vec<u8>,
    trace: Trace,
}
#[derive(Deserialize)]
struct Trace {
    prefix: Vec<u16>,
    emitted: Vec<u16>,
    stop: String,
    state_boundaries: Vec<Value>,
    max_tokens: usize,
    checkpoint_sha256: String,
    tokenizer_sha256: String,
    learned_source: Option<ReaderTrace>,
}
#[derive(Deserialize)]
struct ReaderTrace {
    events: Vec<Event>,
}
#[derive(Deserialize)]
struct Event {
    writer_id: u16,
    emitted_id: u16,
    action: String,
    address: Option<usize>,
    original_id: Option<u16>,
}

fn pinned(path: &str, digest: &str) -> Result<Vec<u8>> {
    let bytes = fs::read(path)?;
    if format!("{:x}", Sha256::digest(&bytes)) != digest {
        return Err(format!("identity mismatch: {path}").into());
    }
    Ok(bytes)
}

fn main() -> Result<()> {
    const WEIGHTS: &str = "7d364328d18fe79adb4ca0644ad848116eb8156a0851d6818aa3899cf6ee8cb8";
    const TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() < 5 {
        return Err("CHECKPOINT CUBIN TOKENIZER PROJECTION CAPTURES_JSONL...".into());
    }
    let weights = pinned(&args[0], WEIGHTS)?;
    let cubin = pinned(
        &args[1],
        "1fe03bac04c8b3b07e506c4e212a6cc70534a7ec1f5f619eeabcec14fac49df5",
    )?;
    let tokenizer = uor_r4_tokenizer::ByteBpeTokenizer::from_tokenizer_json_bytes(&pinned(
        &args[2], TOKENIZER,
    )?)
    .ok_or("invalid tokenizer")?;
    let prompts: Projection = serde_json::from_slice(&pinned(
        &args[3],
        "e9e31fb4c76bb49d75cbf4eed1702053b147ca08ecd3afeb9dfedcb3e9a10d7e",
    )?)?;
    if std::env::var("CUDA_VISIBLE_DEVICES")? != "GPU-7c813ad0-2151-bb1d-5efb-a3340b9a6a41" {
        return Err("Wick GPU required".into());
    }
    let mut expected = BTreeMap::<Vec<u16>, (Option<u16>, Value)>::new();
    let mut roster = BTreeSet::new();
    let mut boundaries = 0usize;
    for path in &args[4..] {
        for line in fs::read_to_string(path)?.lines() {
            let capture: Capture = serde_json::from_str(line)?;
            let trace = &capture.trace;
            let prompt = prompts.rows.get(capture.id).ok_or("unknown prompt")?;
            if !roster.insert((capture.arm.clone(), capture.id))
                || prompt.id != capture.id
                || prompt.prefix != trace.prefix
                || trace.max_tokens != 32
                || trace.tokenizer_sha256 != TOKENIZER
                || trace.checkpoint_sha256 != WEIGHTS
                || trace.learned_source.is_some() != (capture.arm != "stock")
            {
                return Err("capture identity mismatch".into());
            }
            let content: Vec<_> = trace
                .emitted
                .iter()
                .copied()
                .take_while(|id| *id > 1)
                .map(u32::from)
                .collect();
            let stop = match trace.emitted.get(content.len()) {
                Some(0) => "invalid_bos",
                Some(1) => "eos",
                _ => "cap",
            };
            if trace.stop != stop
                || trace.emitted.len() != content.len() + usize::from(stop != "cap")
                || (stop == "cap" && content.len() != 32)
                || trace.emitted.len() > 32
                || tokenizer.decode_bytes(&content) != capture.response_bytes
                || trace.state_boundaries.len() != content.len() + 1
            {
                return Err("stop, bytes or boundary count mismatch".into());
            }
            if let Some(reader) = &trace.learned_source {
                if reader.events.len() != trace.emitted.len() {
                    return Err("event count mismatch".into());
                }
            }
            let mut prefix = trace.prefix.clone();
            for (step, boundary) in trace.state_boundaries.iter().enumerate() {
                let emitted = trace.emitted.get(step).copied();
                let proposal = if let Some(event) = trace
                    .learned_source
                    .as_ref()
                    .and_then(|r| r.events.get(step))
                {
                    if emitted != Some(event.emitted_id) {
                        return Err("event/accepted stream mismatch".into());
                    }
                    match event.action.as_str() {
                        "enter" | "continue" => {
                            if event.original_id != emitted
                                || trace
                                    .prefix
                                    .get(event.address.ok_or("missing source")?)
                                    .copied()
                                    != emitted
                            {
                                return Err("copy differs from original source address".into());
                            }
                        }
                        "release_eos" if emitted == Some(1) => (),
                        "abstain" | "release" | "stock" if emitted == Some(event.writer_id) => (),
                        _ => return Err("invalid reader action".into()),
                    }
                    Some(event.writer_id)
                } else {
                    emitted
                };
                let other = expected
                    .entry(prefix.clone())
                    .or_insert((proposal, boundary.clone()));
                if other.1 != *boundary
                    || (proposal.is_some() && other.0.is_some() && other.0 != proposal)
                {
                    return Err("ordinary replays disagree at identical causal prefix".into());
                }
                if other.0.is_none() {
                    other.0 = proposal;
                }
                boundaries += 1;
                if let Some(id) = emitted {
                    prefix.push(id);
                }
            }
        }
    }
    for arm in [
        "stock",
        "matched",
        "matched_eos",
        "exchanged",
        "exchanged_eos",
    ] {
        if !(0..128).all(|id| roster.contains(&(arm.to_string(), id))) {
            return Err(format!("incomplete {arm}").into());
        }
    }
    if roster.len() != 640 {
        return Err("unexpected arm".into());
    }
    let prefixes: Vec<_> = expected.keys().collect();
    for batch in prefixes.chunks(96) {
        let physical = canonical::first_proposals(&weights, &cubin, batch)?;
        for (prefix, (token, boundary)) in batch.iter().zip(physical) {
            let (proposal, state) = &expected[*prefix];
            if proposal.is_some_and(|id| id != token) || boundary != *state {
                return Err(
                    format!("physical divergence at prefix length {}", prefix.len()).into(),
                );
            }
        }
    }
    println!(
        "{}",
        serde_json::json!({"rows":roster.len(),"unique_prefixes":prefixes.len(),"state_boundaries":boundaries,"ordinary_state_and_proposals_match":true})
    );
    Ok(())
}
