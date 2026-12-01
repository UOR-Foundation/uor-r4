//! Cold differential replay against the native prepared client transition.
#![forbid(unsafe_code)]
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, error::Error, fs};
use uor_r4_native_vector::butterfly_rotor_v4::{
    ButterflyV4FastSession as State, ButterflyV4Model as Model, ButterflyV4Prepared as Prepared,
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const ARMS: [&str; 5] = ["identity", "carry", "shift", "full", "sham"];

#[derive(Deserialize)]
struct Request {
    id: usize,
    recipient_prefix: Vec<u16>,
    donor_prefix: Vec<u16>,
    splice_after: usize,
    sham_after: usize,
    prompt_len: usize,
}

#[derive(Deserialize)]
struct Boundary {
    winner: u16,
    carry_i32le_sha256: String,
    shift_hist_i32le_sha256: String,
    coarse_q15: Vec<i32>,
    fine_q15_by_original_id: Vec<i32>,
}

#[derive(Deserialize)]
struct Fingerprint {
    carry_i32le_sha256: String,
    shift_hist_i32le_sha256: String,
}

impl Fingerprint {
    fn matches(&self, state: &State) -> bool {
        self.carry_i32le_sha256 == words(&state.carry)
            && self.shift_hist_i32le_sha256 == words(&state.shift_hist)
    }
}

#[derive(Deserialize)]
struct Row {
    id: usize,
    direction: String,
    arm: String,
    boundary: Boundary,
    initial: Fingerprint,
    generated_states: Vec<Fingerprint>,
    generated: Vec<u16>,
}

#[derive(Deserialize)]
struct Tape {
    checkpoint_sha256: String,
    projection_sha256: String,
    vocab_perm: Vec<u16>,
    rows: Vec<Row>,
}

fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn words(groups: &[Vec<i32>]) -> String {
    let mut h = Sha256::new();
    for word in groups.iter().flatten() {
        h.update(word.to_le_bytes());
    }
    format!("{:x}", h.finalize())
}

fn consume(model: &Prepared, state: &mut State, ids: &[u16]) -> Result<u16> {
    let mut winner = None;
    for &id in ids {
        winner = Some(model.step_greedy(id, state)?);
    }
    winner.ok_or_else(|| "cannot read a winner from an empty segment".into())
}

fn free(
    model: &Prepared,
    mut state: State,
    mut winner: u16,
    states: &[Fingerprint],
) -> Result<Vec<u16>> {
    let mut reply = Vec::new();
    for _ in 0..32 {
        if !states
            .get(reply.len())
            .is_some_and(|device| device.matches(&state))
        {
            return Err("self-fed decision state mismatch".into());
        }
        reply.push(winner);
        if winner == 1 || reply.len() == 32 {
            break;
        }
        winner = model.step_greedy(winner, &mut state)?;
    }
    if reply.len() != states.len() {
        return Err("extra self-fed state".into());
    }
    Ok(reply)
}

fn validate_scores(model: &Model, state: &State, b: &Boundary) -> Result<()> {
    let dim = model.cfg.dim;
    let ch = state.last_hidden_coarse_q15();
    let fh = state.last_hidden_fine_q15();
    if b.coarse_q15.len() != 64 || b.fine_q15_by_original_id.len() != model.cfg.vocab {
        return Err("incomplete native readout field".into());
    }
    for (centroid, &device) in model.coarse_centroids.chunks_exact(dim).zip(&b.coarse_q15) {
        if Model::head_dot_q15(ch, centroid) != device {
            return Err("coarse scores disagree".into());
        }
    }
    for (&slot, &device) in model.vocab_perm.iter().zip(&b.fine_q15_by_original_id) {
        let offset = usize::from(slot) * dim;
        if Model::head_dot_q15(fh, &model.readout_emb[offset..offset + dim]) != device {
            return Err("fine scores disagree".into());
        }
    }
    Ok(())
}

fn verify_request(
    model: &Model,
    prepared: &Prepared,
    request: &Request,
    rows: &mut BTreeMap<(usize, String, String), Row>,
) -> Result<()> {
    let r = &request.recipient_prefix;
    let d = &request.donor_prefix;
    let before = request.sham_after;
    let after = request.splice_after;
    let end = request.prompt_len;
    if !(0 < before && before < after && after < end && end <= r.len() && r.len() == d.len())
        || r.iter().zip(d).position(|(x, y)| x != y) != Some(before)
        || r.iter().zip(d).rposition(|(x, y)| x != y) != Some(after - 1)
    {
        return Err("cuts do not bracket the complete edit".into());
    }
    let mut neutral = prepared.new_session();
    consume(prepared, &mut neutral, &r[..before])?;
    let mut a = neutral.clone();
    let mut b = neutral.clone();
    consume(prepared, &mut a, &r[before..after])?;
    consume(prepared, &mut b, &d[before..after])?;
    for (dir, prefix, own, other) in [("recipient", r, &a, &b), ("donor", d, &b, &a)] {
        for arm in ARMS {
            let row = rows
                .remove(&(request.id, dir.to_owned(), arm.to_owned()))
                .ok_or("missing device row")?;
            let mut state = own.clone();
            if arm == "carry" || arm == "full" {
                state.carry.clone_from(&other.carry);
            }
            if arm == "shift" || arm == "full" {
                state.shift_hist.clone_from(&other.shift_hist);
            }
            let start = if arm == "sham" {
                state = neutral.clone();
                before
            } else {
                after
            };
            if !row.initial.matches(&state) {
                return Err("initial state mismatch".into());
            }
            let opening = consume(prepared, &mut state, &prefix[start..end])?;
            let generated = free(prepared, state.clone(), opening, &row.generated_states)?;
            let winner = if end == prefix.len() {
                opening
            } else {
                consume(prepared, &mut state, &prefix[end..])?
            };
            let boundary = row.boundary;
            if generated != row.generated
                || winner != boundary.winner
                || words(&state.carry) != boundary.carry_i32le_sha256
                || words(&state.shift_hist) != boundary.shift_hist_i32le_sha256
            {
                return Err(format!("portable mismatch on ID {}, {dir}, {arm}", request.id).into());
            }
            validate_scores(model, &state, &boundary)?;
        }
    }
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [weights, requests, capture, expected] = args.as_slice() else {
        return Err("usage: replay CHECKPOINT REQUESTS DEVICE_CAPTURE CAPTURE_SHA256".into());
    };
    let device = fs::read(capture)?;
    if sha(&device) != *expected {
        return Err("device tape SHA-256 mismatch".into());
    }
    let tape: Tape = serde_json::from_slice(&device)?;
    let bytes = fs::read(weights)?;
    let input = fs::read(requests)?;
    if sha(&bytes) != tape.checkpoint_sha256 || sha(&input) != tape.projection_sha256 {
        return Err("portable input hashes disagree with actual device capture".into());
    }
    let model = Model::from_bytes(&bytes)?;
    if tape.vocab_perm != model.vocab_perm {
        return Err("vocabulary permutation mismatch".into());
    }
    let prepared = Prepared::from_model(&model)?;
    let mut rows = BTreeMap::new();
    for row in tape.rows {
        let key = (row.id, row.direction.clone(), row.arm.clone());
        if rows.insert(key, row).is_some() {
            return Err("duplicate device row".into());
        }
    }
    let count = rows.len();
    let mut pairs = 0;
    for (id, line) in std::str::from_utf8(&input)?.lines().enumerate() {
        let r: Request = serde_json::from_str(line)?;
        if id != r.id {
            return Err("unbound request ID".into());
        }
        verify_request(&model, &prepared, &r, &mut rows)?;
        pairs += 1;
    }
    if pairs != 8 || count != 80 || !rows.is_empty() {
        return Err("incomplete or extra device rows".into());
    }
    println!(
        "{}",
        serde_json::json!({"capture_sha256":expected,"checkpoint_sha256":tape.checkpoint_sha256,"requests_sha256":tape.projection_sha256,"pairs":pairs,"rows":count,"scores_compared":count*(64+4096),"all_boundary_states_scores_winners_and_self_fed_replies_match":true,"initial_and_all_generated_state_hashes_agree":true})
    );
    Ok(())
}
