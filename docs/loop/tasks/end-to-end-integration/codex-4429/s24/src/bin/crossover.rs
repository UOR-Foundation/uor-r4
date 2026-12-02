//! Fixed-weight diagnostic on crossed actor and value pairs. No optimizer is linked by this entry point.
#[path = "../../../../codex-4424/s23/src/inference.rs"]
#[allow(dead_code)]
mod inference;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{BufWriter, Write},
};
use uor_r4_native_vector::butterfly_rotor_v4::{ButterflyV4Model, ButterflyV4Prepared};
use uor_r4_tokenizer::ByteBpeTokenizer;
type DynResult<T> = Result<T, Box<dyn std::error::Error>>;
fn hash(d: &[u8]) -> String {
    format!("{:x}", Sha256::digest(d))
}
const NAMES: [[&str; 2]; 3] = [
    ["Adela", "Alaric"],
    ["Nathan", "Truman"],
    ["Brett", "Erica"],
];
const VALUES: [[&str; 2]; 3] = [["arrow", "balloon"], ["rod", "penny"], ["kayak", "nail"]];
const PINS: [&str; 3] = [
    "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e",
    "d2000057907bbb6c0dfc71a7cb2f571b1c8e30dab94fb6fc42a0a35ecb2358b2",
    "d387e85a9ad534f2141a600ed2013e5b45a089ea32116a149bf373bc6855675c",
];
fn occurrence(tok: &ByteBpeTokenizer, prefix: &[u16], value: &str) -> DynResult<(usize, u16)> {
    let v = tok.encode(&format!(" {value}"));
    let [id] = v.as_slice() else {
        return Err("value token split".into());
    };
    let id = u16::try_from(*id)?;
    let mut hits = prefix.iter().enumerate().filter(|(_, t)| **t == id);
    let (at, _) = hits.next().ok_or("missing value")?;
    if hits.next().is_some() {
        return Err("ambiguous value address".into());
    }
    Ok((at, id))
}
fn main() -> DynResult<()> {
    let a: Vec<_> = std::env::args().collect();
    if a.len() != 7 {
        return Err(
            "usage: crossover TOKENIZER ORIGINAL CORRECT EXCHANGED PRIMARY_JSONL NEW_JSONL".into(),
        );
    }
    let b = fs::read(&a[1])?;
    if hash(&b) != "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377" {
        return Err("tokenizer pin".into());
    }
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&b).ok_or("invalid tokenizer")?;
    let primary = fs::read(&a[5])?;
    if hash(&primary) != "ef8e7240c79682cc40710dea5a0c31f6660ff8b828da9a5238b00fd3af896f8a" {
        return Err("primary receipt pin".into());
    }
    let primary = std::str::from_utf8(&primary)?
        .lines()
        .map(serde_json::from_str::<Value>)
        .collect::<Result<Vec<_>, _>>()?;
    let mut output = BufWriter::new(
        fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&a[6])?,
    );
    let mut checks = 0;
    for (idx, arm) in ["frozen", "correct", "exchanged"].into_iter().enumerate() {
        let bytes = fs::read(&a[idx + 2])?;
        if hash(&bytes) != PINS[idx] {
            return Err("endpoint pin".into());
        }
        let m = ButterflyV4Model::from_bytes(&bytes)?;
        let p = ButterflyV4Prepared::from_model(&m)?;
        for (ni, names) in NAMES.iter().enumerate() {
            for (vi, values) in VALUES.iter().enumerate() {
                for swap in [false, true] {
                    for rev in [false, true] {
                        for side in 0..2 {
                            let first = usize::from(rev);
                            let off = usize::from(swap);
                            let q = format!(
                                "{} carried the {}. {} carried the {}. What did {} carry?",
                                names[first],
                                values[first ^ off],
                                names[first ^ 1],
                                values[first ^ 1 ^ off],
                                names[side]
                            );
                            let ids = inference::prefix(&tok, &[q])?;
                            let (g, gid) = occurrence(&tok, &ids, values[side ^ off])?;
                            let (r, rid) = occurrence(&tok, &ids, values[side ^ 1 ^ off])?;
                            let reply = inference::generate(&p, &tok, &ids, &[g, r])?;
                            let obs = serde_json::to_value(
                                reply.steps.first().ok_or("missing first decision")?,
                            )?;
                            let row = &obs["values"][0];
                            let opp = &obs["values"][1];
                            let score = row[2].as_i64().ok_or("missing score")?;
                            let rival = opp[2].as_i64().ok_or("missing rival score")?;
                            if ni == vi {
                                let stage = if ni == 0 { "fit-end" } else { "transfer" };
                                let old = primary
                                    .iter()
                                    .find(|v| {
                                        v["event"] == "pair"
                                            && v["arm"] == arm
                                            && v["stage"] == stage
                                            && v["article"][0] == names[0]
                                            && v["swapped_facts"] == swap
                                            && v["reversed"] == rev
                                    })
                                    .ok_or("diagonal case absent")?;
                                let old = &old["rows"][side];
                                if old["gold_score"] != row[2]
                                    || old["partner_score"] != opp[2]
                                    || old["memory_rank"] != row[3]
                                    || old["sparse_mass"] != row[4]
                                {
                                    return Err("diagonal differs".into());
                                }
                                checks += 1;
                            }
                            let winners = &obs["picks"][0];
                            writeln!(
                                output,
                                "{}",
                                json!({"event":"reply","arm":arm,"actors":names,"values":values,"swapped_facts":swap,"reversed":rev,"side":side,"prefix_sha":inference::prefix_hash(&ids),"signed":score-rival,"gold_rank":row[3],"gold_mass":row[4],"top_entry":winners,"gold_step":g,"partner_step":r,"gold_id":gid,"partner_id":rid,"contains_gold_id":reply.ids.contains(&gid),"contains_partner_id":reply.ids.contains(&rid),"stop":reply.stop,"ids":reply.ids,"bytes_hex":reply.bytes_hex,"text":reply.text})
                            )?;
                        }
                    }
                }
            }
        }
    }
    if checks != 72 {
        return Err("diagonal coverage".into());
    }
    writeln!(
        output,
        "{}",
        json!({"event":"complete","diagonal_checks":checks,"replies":216})
    )?;
    output.flush()?;
    Ok(())
}
