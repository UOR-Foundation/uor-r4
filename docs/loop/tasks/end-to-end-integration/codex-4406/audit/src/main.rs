//! Independent readback of frozen state, physical head inputs, and native tokens.
#![forbid(unsafe_code)]
use serde::{de::DeserializeOwned, Deserialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, error::Error, fs};
use uor_r4_native_vector::butterfly_rotor_v4::{
    ButterflyV4Model as Model, ButterflyV4Prepared as Prepared,
};

mod plant;

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const PARENT: &str = "ae25575d9375a1c05a7c203d02c1c06a264368e3358702733f3f91aeffdcb1ad";

fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn words(groups: &[Vec<i32>]) -> String {
    let mut sum = Sha256::new();
    for &word in groups.iter().flatten() {
        sum.update(word.to_le_bytes());
    }
    format!("{:x}", sum.finalize())
}
fn lines<T: DeserializeOwned>(path: &str) -> Result<Vec<T>> {
    fs::read_to_string(path)?
        .lines()
        .map(|line| Ok(serde_json::from_str(line)?))
        .collect()
}
fn row_changes(a: &[i16], b: &[i16], dim: usize) -> serde_json::Value {
    let mut rows = 0;
    let mut words = 0;
    for (x, y) in a.chunks_exact(dim).zip(b.chunks_exact(dim)) {
        let n = x.iter().zip(y).filter(|(i, j)| i != j).count();
        rows += usize::from(n != 0);
        words += n;
    }
    json!({"rows":rows,"words":words})
}
fn check_weights(parent: &str, child: &str) -> Result<()> {
    let original = fs::read(parent)?;
    if sha(&original) != PARENT {
        return Err("unknown parent checkpoint".into());
    }
    let bytes = fs::read(child)?;
    let mut base = Model::from_bytes(&original)?;
    let fitted = Model::from_bytes(&bytes)?;
    if bytes.len() != original.len() || base.to_bytes() != original || fitted.to_bytes() != bytes {
        return Err("lossless serialization required".into());
    }
    let coarse = row_changes(
        &base.coarse_centroids,
        &fitted.coarse_centroids,
        base.cfg.dim,
    );
    let fine = row_changes(&base.readout_emb, &fitted.readout_emb, base.cfg.dim);
    base.coarse_centroids.clone_from(&fitted.coarse_centroids);
    base.readout_emb.clone_from(&fitted.readout_emb);
    if base != fitted || base.to_bytes() != bytes {
        return Err("unauthorized tensor/header change".into());
    }
    println!(
        "{}",
        json!({"checkpoint_sha256":sha(&bytes),"parent_sha256":PARENT,"bytes":bytes.len(),"coarse_changes":coarse,"fine_changes":fine,"only_readout_words_changed":true})
    );
    Ok(())
}
#[derive(Deserialize)]
struct Request {
    id: usize,
    prefix: Vec<u16>,
}
#[derive(Deserialize)]
struct Feature {
    id: usize,
    h_coarse: Vec<i32>,
    h_fine: Vec<i32>,
    winner: u16,
    carry_i32le_sha256: String,
    shift_hist_i32le_sha256: String,
}
#[derive(Deserialize)]
struct Label {
    id: usize,
    target: u16,
}

fn check_elections(
    model_path: &str,
    requests: &str,
    features: &str,
    aligned: &str,
    swapped: &str,
) -> Result<()> {
    let bytes = fs::read(model_path)?;
    let model = Model::from_bytes(&bytes)?;
    let native = Prepared::from_model(&model)?;
    let requests: Vec<Request> = lines(requests)?;
    let captured: Vec<Feature> = lines(features)?;
    if requests.is_empty() || requests.len() != captured.len() {
        return Err("incomplete feature tape".into());
    }
    let mut labels = BTreeMap::new();
    for (name, file) in [("aligned", aligned), ("swapped", swapped)] {
        for l in lines::<Label>(file)? {
            if l.id >= requests.len()
                || !(1..4096).contains(&l.target)
                || labels.insert((l.id, name), l.target).is_some()
            {
                return Err("unexpected or duplicate label".into());
            }
        }
    }
    let mut rows = Vec::new();
    for (id, (r, f)) in requests.iter().zip(&captured).enumerate() {
        if r.id != id || f.id != id || r.prefix.first() != Some(&0) {
            return Err("request/observation roster mismatch".into());
        }
        let mut state = native.new_session();
        let mut win = 0;
        for &token in &r.prefix {
            win = native.step_greedy(token, &mut state)?;
        }
        if win != f.winner
            || state.last_hidden_coarse_q15() != f.h_coarse
            || state.last_hidden_fine_q15() != f.h_fine
            || words(&state.carry) != f.carry_i32le_sha256
            || words(&state.shift_hist) != f.shift_hist_i32le_sha256
        {
            return Err(format!("physical observation differs at prefix {id}").into());
        }
        let dim = model.cfg.dim;
        let c: Vec<_> = model
            .coarse_centroids
            .chunks_exact(dim)
            .map(|row| Model::head_dot_q15(&f.h_coarse, row))
            .collect();
        let fine: Vec<_> = model
            .readout_emb
            .chunks_exact(dim)
            .map(|row| Model::head_dot_q15(&f.h_fine, row))
            .collect();
        let rank_key = |token: usize| {
            let slot = model.vocab_perm[token] as usize;
            (
                std::cmp::Reverse(c[slot / 64]),
                slot / 64,
                std::cmp::Reverse(fine[slot]),
                slot,
            )
        };
        let mut ids: Vec<usize> = (1..model.cfg.vocab).collect();
        ids.sort_unstable_by_key(|&token| rank_key(token));
        if ids[0] != usize::from(win) {
            return Err("portable election disagrees with stock CUDA".into());
        }
        for tag in ["aligned", "swapped"] {
            if let Some(&target) = labels.get(&(id, tag)) {
                let slot = model.vocab_perm[target as usize] as usize;
                let coarse_other = c
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| *i != slot / 64)
                    .map(|(_, s)| s)
                    .max()
                    .unwrap();
                let within = slot / 64 * 64..slot / 64 * 64 + 64;
                let fine_other = within
                    .filter(|&i| i != slot && model.vocab_inv[i] != 0)
                    .map(|i| fine[i])
                    .max()
                    .unwrap();
                let rank = ids.iter().position(|&t| t == target as usize).unwrap() + 1;
                rows.push(json!({"request":id,"assignment":tag,"target":target,"winner":win,"rank":rank,"coarse_gap":c[slot/64]-coarse_other,"fine_gap":fine[slot]-fine_other}));
            }
        }
    }
    println!(
        "{}",
        json!({"checkpoint_sha256":sha(&bytes),"feature_tape_sha256":sha(&fs::read(features)?),"prefixes":requests.len(),"all_gpu_feature_words_state_and_winners_match":true,"teacher":rows})
    );
    Ok(())
}
fn main() -> Result<()> {
    let a: Vec<_> = std::env::args().skip(1).collect();
    match a.as_slice() {
        [s, model, dir] if s == "plant" => plant::generate(model, dir),
        [s, model, dir] if s == "check-plant" => plant::verify(model, dir),
        [s, parent, child] if s == "weights" => check_weights(parent, child),
        [s, model, requests, capture, aligned, swapped] if s == "elections" => {
            check_elections(model, requests, capture, aligned, swapped)
        }
        _ => Err("expected plant, check-plant, weights or elections".into()),
    }
}
