//! Offline key-provenance control on an altered (invalid) dialogue framing prefix.
use serde_json::{json, Value};
use std::fs;
use uor_r4_native_vector::butterfly_rotor_v4::{ButterflyV4Model, ButterflyV4Prepared};
fn distance(a: &[i32], b: &[i32]) -> i64 {
    a.iter()
        .zip(b)
        .map(|(&x, &y)| (i64::from(x) - i64::from(y)).abs())
        .sum()
}
fn main() {
    let root = std::env::args().nth(1).unwrap();
    let ck = std::env::args().nth(2).unwrap();
    let prepared = ButterflyV4Prepared::from_model(
        &ButterflyV4Model::from_bytes(&fs::read(ck).unwrap()).unwrap(),
    )
    .unwrap();
    let doc: Value =
        serde_json::from_slice(&fs::read(format!("{root}/projection.json")).unwrap()).unwrap();
    let mut previous_key: Option<Vec<i32>> = None;
    for row in doc["rows"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["id"].as_u64().unwrap() < 32 && r["id"].as_u64().unwrap() % 2 == 0)
    {
        let p: Vec<u16> = row["prefix"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| x.as_u64().unwrap() as u16)
            .collect();
        assert_eq!(&p[..4], &[0, 55, 2728, 28]);
        let mut a = prepared.new_session();
        for &x in &p[..4] {
            prepared.step_greedy(x, &mut a).unwrap();
        }
        let prior = a.kv_last.as_ref().unwrap().c_out[..64].to_vec();
        prepared.step_greedy(p[4], &mut a).unwrap();
        let i = a.kv_mem.entry_step.iter().position(|&x| x == 4).unwrap();
        assert_eq!(&a.kv_mem.keys[i][..], &prior[..]);
        let frame_key_matches_prior_rows = previous_key.as_ref().map_or(true, |old| *old == prior);
        assert!(frame_key_matches_prior_rows);
        previous_key = Some(prior.clone());
        let foreign = p[6..].iter().copied().find(|&x| x != 28).unwrap();
        let mut b = prepared.new_session();
        for &x in &[0, 55, 2728, foreign] {
            prepared.step_greedy(x, &mut b).unwrap();
        }
        let changed = b.kv_last.as_ref().unwrap().c_out[..64].to_vec();
        prepared.step_greedy(p[4], &mut b).unwrap();
        let j = b.kv_mem.entry_step.iter().position(|&x| x == 4).unwrap();
        assert_eq!(&b.kv_mem.keys[j][..], &changed[..]);
        println!(
            "{}",
            json!({"id":row["id"],"original_first_content":p[4],"framing_replacement":foreign,
    "same_original_frame_key":frame_key_matches_prior_rows,
    "key_l1_after_framing_change":distance(&prior,&changed),
    "attached_original_token":a.kv_mem.tokens[i],"attached_modified_token":b.kv_mem.tokens[j]})
        );
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn l1() {
        assert_eq!(distance(&[0, -5], &[3, 2]), 10);
    }
}
