//! Observe the first generated decision on the four public codex-4427 job conversations.
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::Path;
use uor_r4_native_vector::butterfly_kvread::{kv_score, kv_sparsemax, kv_top_k, KV_KEY_DIM};
use uor_r4_native_vector::butterfly_rotor_v4::{
    ButterflyV4FastSession, ButterflyV4Model, ButterflyV4Prepared, ButterflyV4StepOutput, CopyVotes,
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const REFERENCE_SHA: &str = "4273d3cbd5008c7e2dd051c0047bdd3f9076108f340a2af56265f8b8ef9c65b2";
const JOB_POSITION: usize = 11;
const OKAY: u16 = 1399;
const CASES: [(&str, u16); 4] = [
    ("b1-mid-azure", 261),
    ("b2-mid-crimson", 1339),
    ("a1-far-azure", 261),
    ("a2-far-crimson", 1339),
];

#[derive(Deserialize)]
struct History {
    id: String,
    prefix: Vec<u16>,
    prefix_u16le_sha256: String,
}
#[derive(Deserialize)]
struct Trace {
    checkpoint_sha256: String,
    prefix_u16le_sha256: String,
    prefix: Vec<u16>,
    emitted: Vec<u16>,
    stop: String,
    max_tokens: usize,
    bos_id: u16,
    eos_id: u16,
}

fn sha(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

fn decision_node(
    model: &ButterflyV4Model,
    output: &ButterflyV4StepOutput,
    votes: &CopyVotes,
    token: u16,
) -> Value {
    let slot = usize::from(model.vocab_perm[usize::from(token)]);
    let cell = slot / 64;
    let fine = slot % 64;
    let cell_vote: Vec<_> = votes.coarse_all().iter().map(|v| v[cell]).collect();
    let fine_vote = (cell == output.selected_coarse)
        .then(|| votes.fine(cell).iter().map(|v| v[fine]).collect::<Vec<_>>());
    json!({"token": token, "copy_cell_votes_q15_by_head":cell_vote, "copy_fine_votes_q15_by_head_in_selected_cell":fine_vote, "cell": cell, "fine": fine, "mixed_cell_score": output.coarse_scores[cell],
        "mixed_fine_score_in_selected_cell": (cell == output.selected_coarse).then(|| output.fine_scores[fine])})
}

fn opening(
    model: &ButterflyV4Model,
    prepared: &ButterflyV4Prepared,
    session: &ButterflyV4FastSession,
    output: &ButterflyV4StepOutput,
    prefix: &[u16],
    job: u16,
) -> Result<Value> {
    let mem = &session.kv_mem;
    let cache = session
        .kv_last
        .as_ref()
        .ok_or("no native read at the opening")?;
    let native_votes = prepared
        .last_copy_votes(session)
        .ok_or("no dynamic pointer")?;
    let slots = native_votes.all_slots();
    assert_eq!(cache.heads(), slots.len());
    assert_eq!(cache.step + 1, prefix.len());
    assert_eq!(mem.tokens.len(), mem.entry_step.len());
    for (&token, &position) in mem.tokens.iter().zip(&mem.entry_step) {
        assert_eq!(prefix[position], token);
    }
    assert_eq!(prefix[JOB_POSITION], job);
    let mut heads = Vec::new();
    let mut gated_token_votes = BTreeMap::<u16, i64>::new();
    for h in 0..cache.heads() {
        let (picks, masses, support, gate, gate_pre, cursor) = cache.head(h);
        let keys = if h == 0 {
            &mem.keys
        } else {
            &mem.keys_x[h - 1]
        };
        let query = cache.q_out[h * KV_KEY_DIM..(h + 1) * KV_KEY_DIM].try_into()?;
        let scores: Vec<_> = keys[mem.start..]
            .iter()
            .map(|k| kv_score(query, k))
            .collect();
        let top = kv_top_k(&scores);
        let positions: Vec<_> = top.iter().map(|&(i, _)| i + mem.start).collect();
        let selected_scores: Vec<_> = top.iter().map(|&(_, score)| score).collect();
        assert_eq!(picks, positions);
        let cached_scores = if h == 0 {
            &cache.z
        } else {
            &cache.extra[h - 1].z
        };
        assert_eq!(&selected_scores, cached_scores);
        assert_eq!(kv_sparsemax(&selected_scores), (masses.to_vec(), support));
        assert_eq!(gate, native_votes.gates()[h]);

        let raw: Vec<_> = picks.iter().zip(masses).map(|(&e, &w)| (e, w)).collect();
        let effective = if cursor.is_empty() {
            raw.as_slice()
        } else {
            cursor
        };
        let effective_slots: Vec<_> = effective
            .iter()
            .map(|&(e, w)| (usize::from(model.vocab_perm[usize::from(mem.tokens[e])]), w))
            .collect();
        assert_eq!(slots[h], effective_slots);
        let mut by_token = BTreeMap::<u16, i32>::new();
        for &(e, w) in effective {
            *by_token.entry(mem.tokens[e]).or_default() += w;
            *gated_token_votes.entry(mem.tokens[e]).or_default() += i64::from(w) * i64::from(gate);
        }
        let show_entry = |e: usize, w: i32| {
            json!({"entry":e, "prefix_position": mem.entry_step[e], "token":mem.tokens[e],
            "raw_score":scores[e-mem.start], "weight_q15":w})
        };
        let picked: Vec<_> = raw.iter().map(|&(e, w)| show_entry(e, w)).collect();
        let cursor_entries: Vec<_> = cursor.iter().map(|&(e, w)| show_entry(e, w)).collect();
        let mut tracked = Vec::new();
        for e in mem.start..mem.tokens.len() {
            let tok = mem.tokens[e];
            if tok != job && tok != OKAY && tok != output.greedy_token {
                continue;
            }
            let i = e - mem.start;
            let rank = 1 + scores
                .iter()
                .enumerate()
                .filter(|&(j, &s)| s > scores[i] || (s == scores[i] && j < i))
                .count();
            let mass_at = |votes: &[(usize, i32)]| -> i32 {
                votes
                    .iter()
                    .filter_map(|&(entry, w)| (entry == e).then_some(w))
                    .sum()
            };
            tracked.push(json!({"entry":e,"prefix_position":mem.entry_step[e],"token":tok,"raw_score":scores[i],
                "raw_rank":rank,"selected_weight_q15":mass_at(&raw),"effective_weight_q15":mass_at(effective)}));
        }
        assert!(tracked.iter().any(|t| t["prefix_position"] == JOB_POSITION));
        heads.push(json!({"head":h,"gate_q15":gate,"gate_pre_clamp":gate_pre,"support":support,
            "picked":picked,"cursor":cursor_entries,"effective_source":if cursor.is_empty(){"picks"}else{"cursor"},
            "effective_votes_by_token_q15":by_token,"tracked_addresses":tracked}));
    }
    let nodes: BTreeMap<_, _> = [
        ("job", job),
        ("okay", OKAY),
        ("emitted", output.greedy_token),
    ]
    .map(|(label, id)| (label, decision_node(model, output, &native_votes, id)))
    .into_iter()
    .collect();
    Ok(
        json!({"visible_entries":mem.tokens.len()-mem.start,"heads":heads,"gate_sum_q15":native_votes.gate_sum(),
        "gate_times_effective_vote_by_token_q30":gated_token_votes,"selected_output_cell":output.selected_coarse,
        "output_nodes":nodes}),
    )
}

fn run_case(
    model: &ButterflyV4Model,
    prepared: &ButterflyV4Prepared,
    model_sha: &str,
    history: &History,
    job: u16,
    trace_path: &Path,
) -> Result<Value> {
    let trace_bytes = fs::read(trace_path)?;
    let trace: Trace = serde_json::from_slice(&trace_bytes)?;
    let prefix = &history.prefix;
    let prefix_bytes: Vec<_> = prefix.iter().flat_map(|t| t.to_le_bytes()).collect();
    assert_eq!(sha(&prefix_bytes), history.prefix_u16le_sha256);
    assert_eq!(trace.prefix_u16le_sha256, history.prefix_u16le_sha256);
    assert_eq!(&trace.prefix, prefix);
    assert_eq!(trace.checkpoint_sha256, model_sha);
    assert_eq!((trace.bos_id, trace.eos_id, trace.max_tokens), (0, 1, 48));
    let mut fast = prepared.new_session();
    let mut plain = model.new_session();
    let mut next = 0;
    let mut output = None;
    for &id in prefix {
        next = prepared.step_greedy(id, &mut fast)?;
        let step = model.step(id, &mut plain)?;
        assert_eq!(step.greedy_token, next);
        output = Some(step);
    }
    let observation = opening(
        model,
        prepared,
        &fast,
        &output.ok_or("empty prefix")?,
        prefix,
        job,
    )?;
    let mut emitted = Vec::new();
    let mut stop = "cap";
    for i in 0..trace.max_tokens {
        emitted.push(next);
        if next == trace.eos_id {
            stop = "eos";
            break;
        }
        if next == trace.bos_id {
            return Err("invalid emitted BOS".into());
        }
        if i + 1 < trace.max_tokens {
            next = prepared.step_greedy(next, &mut fast)?;
        }
    }
    assert_eq!(trace.emitted, emitted);
    assert_eq!(trace.stop, stop);
    Ok(
        json!({"id":history.id,"checkpoint_sha256":model_sha,"cold_trace_sha256":sha(&trace_bytes),
        "prefix_u16le_sha256":history.prefix_u16le_sha256,"prefix_length":prefix.len(),"job_source_position":JOB_POSITION,
        "job_first_token":job,"okay_first_token":OKAY,"reply_ids":emitted,"stop":stop,"opening":observation}),
    )
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args().collect();
    if args.len() != 5 {
        return Err(
            "usage: reply_transfer_observer MODEL MODEL_SHA256 PUBLIC_4427_JSONL COLD_TRACE_DIR"
                .into(),
        );
    }
    let bytes = fs::read(&args[1])?;
    let model_sha = sha(&bytes);
    assert_eq!(model_sha, args[2]);
    let reference = fs::read(&args[3])?;
    assert_eq!(sha(&reference), REFERENCE_SHA);
    let records: Vec<History> = std::str::from_utf8(&reference)?
        .lines()
        .map(serde_json::from_str)
        .collect::<std::result::Result<_, _>>()?;
    let model = ButterflyV4Model::from_bytes(&bytes)?;
    let prepared = ButterflyV4Prepared::from_model(&model)?;
    let mut rows = Vec::new();
    for (id, job) in CASES {
        let matching: Vec<_> = records.iter().filter(|r| r.id == id).collect();
        assert_eq!(matching.len(), 1);
        rows.push(run_case(
            &model,
            &prepared,
            &model_sha,
            matching[0],
            job,
            &Path::new(&args[4]).join(format!("{id}.trace.json")),
        )?);
    }
    for row in rows {
        println!("{}", serde_json::to_string(&row)?);
    }
    Ok(())
}
