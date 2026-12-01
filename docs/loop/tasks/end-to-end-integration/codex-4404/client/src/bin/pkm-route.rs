//! Compare the logger's selected geometric value rows with the prepared Rust operator.
#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, error::Error, fs};
use uor_r4_native_vector::butterfly_rotor_v4::{ButterflyV4Model, ButterflyV4Prepared};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const LAYERS: usize = 6;
const HEADS: usize = 8;
const SUB_KEYS: usize = 16;
const CONTROL: &str = "e0100cc7b03bbeb7a39f9080816f03221ec13f87740ff7c0a5b32f18f8f5e871";
const BANDED: &str = "ae25575d9375a1c05a7c203d02c1c06a264368e3358702733f3f91aeffdcb1ad";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    id: usize,
    prefix: Vec<u16>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Read {
    prefix_u16le_sha256: String,
    winner: u16,
    carry_i32le_sha256: String,
    shift_hist_i32le_sha256: String,
    pkm_slots_by_layer_head: [[[u32; 4]; HEADS]; LAYERS],
}

#[derive(Serialize, Deserialize)]
struct Row {
    id: usize,
    #[serde(flatten)]
    read: Read,
}

fn pinned(path: &str, hash: &str) -> Result<Vec<u8>> {
    let bytes = fs::read(path)?;
    if format!("{:x}", Sha256::digest(&bytes)) != hash {
        return Err(format!("SHA-256 mismatch for {path}").into());
    }
    Ok(bytes)
}

fn hash_words<const N: usize>(words: impl IntoIterator<Item = [u8; N]>) -> String {
    let mut hash = Sha256::new();
    for word in words {
        hash.update(word);
    }
    format!("{:x}", hash.finalize())
}

fn native_read(model: &ButterflyV4Prepared, prefix: &[u16]) -> Result<Read> {
    let (&last, head) = prefix.split_last().ok_or("empty prefix")?;
    if prefix.first() != Some(&0) || prefix[1..].contains(&0) || prefix.len() > 4096 {
        return Err("invalid literal role prefix".into());
    }
    let mut session = model.new_session();
    for &id in head {
        model.step_greedy(id, &mut session)?;
    }
    let mut slots = [[[u32::MAX; 4]; HEADS]; LAYERS];
    let winner =
        model.step_greedy_with_pkm_observer(last, &mut session, |layer, head, selected| {
            slots[layer][head] = selected.map(|slot| slot as u32);
        })?;
    if slots
        .iter()
        .flatten()
        .flatten()
        .any(|&slot| slot >= (SUB_KEYS * SUB_KEYS) as u32)
    {
        return Err("missing or invalid portable PKM value-row selection".into());
    }
    Ok(Read {
        prefix_u16le_sha256: hash_words(prefix.iter().map(|id| id.to_le_bytes())),
        winner,
        carry_i32le_sha256: hash_words(
            session
                .carry
                .iter()
                .flatten()
                .map(|word| word.to_le_bytes()),
        ),
        shift_hist_i32le_sha256: hash_words(
            session
                .shift_hist
                .iter()
                .flatten()
                .map(|word| word.to_le_bytes()),
        ),
        pkm_slots_by_layer_head: slots,
    })
}

fn main() -> Result<()> {
    let args = std::env::args().skip(1).collect::<Vec<_>>();
    let [model, model_pin, requests, requests_pin, device, device_pin] = args.as_slice() else {
        return Err("usage: pkm-route MODEL MODEL_SHA PREFIX_REQUESTS_JSONL REQUESTS_SHA OBSERVER_JSONL OBSERVER_SHA".into());
    };
    if !matches!(model_pin.as_str(), CONTROL | BANDED) {
        return Err("checkpoint is outside the frozen pilot comparison".into());
    }
    let native = ButterflyV4Model::from_bytes(&pinned(model, model_pin)?)?;
    let cfg = native.cfg;
    if (
        cfg.dim,
        cfg.layers,
        cfg.vocab,
        cfg.pkm_heads,
        cfg.pkm_sub_keys,
    ) != (1024, LAYERS, 4096, HEADS, SUB_KEYS)
    {
        return Err("unexpected geometry".into());
    }
    let prepared = ButterflyV4Prepared::from_model(&native)?;
    let requests = String::from_utf8(pinned(requests, requests_pin)?)?;
    let device = String::from_utf8(pinned(device, device_pin)?)?;
    let mut cached = BTreeMap::new();
    let mut count = 0;
    let mut observed_rows = device.lines();
    for line in requests.lines() {
        let request: Request = serde_json::from_str(line)?;
        let observed: Row = serde_json::from_str(observed_rows.next().ok_or("missing CUDA row")?)?;
        if request.id != count || observed.id != request.id {
            return Err("request and CUDA rosters disagree".into());
        }
        let read = match cached.entry(request.prefix) {
            std::collections::btree_map::Entry::Occupied(entry) => entry.into_mut(),
            std::collections::btree_map::Entry::Vacant(entry) => {
                let computed = native_read(&prepared, entry.key())?;
                entry.insert(computed)
            }
        };
        if read != &observed.read {
            let first_route_difference = read
                .pkm_slots_by_layer_head
                .iter()
                .flatten()
                .zip(observed.read.pkm_slots_by_layer_head.iter().flatten())
                .position(|(portable, cuda)| portable != cuda)
                .map(|index| (index / HEADS, index % HEADS));
            return Err(format!("portable/physical mismatch at row {count}, first differing (layer, head) {first_route_difference:?}, winner match {}, carry match {}, shift match {}",
                read.winner == observed.read.winner, read.carry_i32le_sha256 == observed.read.carry_i32le_sha256,
                read.shift_hist_i32le_sha256 == observed.read.shift_hist_i32le_sha256).into());
        }
        count += 1;
    }
    if count == 0 || observed_rows.next().is_some() {
        return Err("empty or extra CUDA rows".into());
    }
    println!(
        "{}",
        serde_json::json!({
            "schema": "uor-r4.4404-pkm-slot-parity/1",
            "rows": count, "unique_original_prefixes": cached.len(),
            "ordered_slot_comparisons": count * LAYERS * HEADS * 4,
            "checkpoint_sha256": model_pin, "requests_sha256": requests_pin,
            "observer_sha256": device_pin, "all_routes_winners_carry_shift_match": true,
        })
    );
    Ok(())
}
