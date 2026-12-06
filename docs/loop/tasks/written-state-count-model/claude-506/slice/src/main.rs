//! claude-506 U1 slicer [claude]: the unique proto2 TRAIN records a V4 trainer recipe reads, as a
//! record-aligned UORT token file for `claude500-q0 kn --train`.
//!
//! It rebuilds, without training, the stage plans of the claude-448 / claude-454 `butterfly-v4`
//! trainers (`build_carry_streams`, no SFT mix): pretrain stage i reads the complete BOS-delimited
//! dialogues of `[i*span, (i+1)*span)` (the last stage ends at `pretrain`), and the SFT stage the
//! complete dialogues of `[pretrain, pretrain + sft)`. The ranges are disjoint, so every record is
//! read by one stage only. The slice is every planned dialogue once, in stream order.
//!
//! As a check against the run reports it also rebuilds each plan's shuffle and lane packing and
//! reports dialogues, steps and `tokens_seen = steps * batch * seq_len`, and how many planned
//! dialogues sit wholly or partly past the last trained step of their lane (step `k` reads lane
//! positions `k*seq_len ..= (k+1)*seq_len`).
//!
//! Usage: claude506-slice --train TOKENS_U16 --pretrain N --stages S --sft N --batch B --seq L
//!        --seed SEED --out SLICE_U16 --json OUT_JSON
use sha2::{Digest, Sha256};
use std::collections::HashMap;

fn splitmix64(mut x: u64) -> u64 {
    // crates/uor-r4-native-vector/src/butterfly_rotor.rs `splitmix64`, copied.
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

fn hex(b: &[u8]) -> String {
    Sha256::digest(b).iter().map(|x| format!("{x:02x}")).collect()
}

/// `build_carry_streams`: the complete dialogues of `tokens[start..end]`.
fn dialogues(tokens: &[u16], start: usize, end: usize) -> Vec<(usize, usize)> {
    let mut cur = start;
    while cur < end && tokens[cur] != 0 {
        cur += 1;
    }
    let mut d = Vec::new();
    while cur < end {
        let mut next = cur + 1;
        while next < tokens.len() && tokens[next] != 0 {
            next += 1;
        }
        if next > end {
            break;
        }
        if next - cur >= 2 {
            d.push((cur, next));
        }
        cur = next;
    }
    d
}

/// The shuffle and lane packing of `build_carry_streams`. Returns (steps, dialogues wholly past
/// the last trained step, dialogues partly past it, planned targets past it).
fn pack(d: &[(usize, usize)], batch: usize, seq: usize, seed: u64) -> (usize, u64, u64, u64) {
    let mut d = d.to_vec();
    let mut rng = splitmix64(seed ^ 0x517C_C1B7_2722_0A95);
    for i in (1..d.len()).rev() {
        rng = splitmix64(rng);
        let j = (rng as usize) % (i + 1);
        d.swap(i, j);
    }
    let mut lane_lens = vec![0usize; batch];
    let mut placed: Vec<(usize, usize)> = Vec::with_capacity(d.len());
    for &(ds, de) in &d {
        let mut min_lane = 0usize;
        let mut min_len = lane_lens[0];
        for (li, &ln) in lane_lens.iter().enumerate().skip(1) {
            if ln < min_len {
                min_len = ln;
                min_lane = li;
            }
        }
        placed.push((lane_lens[min_lane], lane_lens[min_lane] + de - ds));
        lane_lens[min_lane] += de - ds;
    }
    let min_lane_len = *lane_lens.iter().min().unwrap();
    let steps = (min_lane_len - 1) / seq;
    let last = steps * seq;
    let (mut unread, mut partly, mut unread_targets) = (0u64, 0u64, 0u64);
    for &(a, b) in &placed {
        // The dialogue's targets are lane positions a+1 ..= b-1 (its BOS at a is never a target).
        if a + 1 > last {
            unread += 1;
            unread_targets += (b - a - 1) as u64;
        } else if b - 1 > last {
            partly += 1;
            unread_targets += (b - 1 - last) as u64;
        }
    }
    (steps, unread, partly, unread_targets)
}

fn main() {
    let argv: Vec<String> = std::env::args().collect();
    let mut a: HashMap<String, String> = HashMap::new();
    for kv in argv[1..].chunks(2) {
        assert!(kv.len() == 2, "flags come in --name value pairs");
        a.insert(kv[0].trim_start_matches("--").to_string(), kv[1].clone());
    }
    let n = |k: &str| -> usize { a[k].parse().unwrap_or_else(|_| panic!("--{k}")) };
    let (pretrain, stages, sft, batch, seq) = (n("pretrain"), n("stages"), n("sft"), n("batch"), n("seq"));
    let seed: u64 = a["seed"].parse().unwrap();
    let bytes = std::fs::read(&a["train"]).expect("read --train");
    let train_sha = hex(&bytes);
    assert!(&bytes[..4] == b"UORT", "train lacks the UORT header");
    let count = u64::from_le_bytes(bytes[8..16].try_into().unwrap()) as usize;
    assert_eq!(bytes.len(), 64 + 2 * count, "UORT payload length");
    let tokens: Vec<u16> = bytes[64..].chunks_exact(2).map(|p| u16::from_le_bytes([p[0], p[1]])).collect();
    assert!(tokens.len() >= pretrain + sft, "train shorter than pretrain + sft");
    let span = pretrain / stages;
    let mut ranges: Vec<(String, usize, usize, u64)> = Vec::new();
    for i in 0..stages {
        let s0 = i * span;
        let s1 = if i + 1 == stages { pretrain } else { (i + 1) * span };
        ranges.push((format!("pretrain_stage_{}", i + 1), s0, s1, seed ^ ((i as u64 + 1) * 0xA5A5_0001)));
    }
    if sft > 0 {
        ranges.push(("sft".to_string(), pretrain, pretrain + sft, seed ^ 0x5F70_0001));
    }
    let mut out: Vec<u16> = Vec::new();
    let mut stage_json = Vec::new();
    let (mut recs, mut prev_end) = (0usize, 0usize);
    for (name, s0, s1, sd) in &ranges {
        let d = dialogues(&tokens, *s0, *s1);
        assert!(d.first().map_or(true, |x| x.0 >= prev_end), "stages overlap");
        let planned: u64 = d.iter().map(|&(x, y)| (y - x) as u64).sum();
        let (steps, unread, partly, unread_t) = pack(&d, batch, seq, *sd);
        for &(x, y) in &d {
            out.extend_from_slice(&tokens[x..y]);
        }
        recs += d.len();
        prev_end = d.last().map_or(prev_end, |x| x.1);
        stage_json.push(serde_json::json!({
            "stage": name, "token_range": [s0, s1],
            "first_record_start": d.first().map(|x| x.0), "last_record_end": d.last().map(|x| x.1),
            "dialogues": d.len(), "planned_tokens": planned, "steps": steps,
            "tokens_seen": (steps * batch * seq) as u64,
            "dialogues_wholly_past_last_step": unread, "dialogues_partly_past_last_step": partly,
            "planned_targets_past_last_step": unread_t,
        }));
    }
    let mut ob = Vec::with_capacity(64 + 2 * out.len());
    ob.extend_from_slice(&bytes[..64]);
    ob[8..16].copy_from_slice(&(out.len() as u64).to_le_bytes());
    for t in &out {
        ob.extend_from_slice(&t.to_le_bytes());
    }
    std::fs::write(&a["out"], &ob).expect("write --out");
    let nonbos = out.iter().filter(|&&t| t != 0).count();
    let v = serde_json::json!({
        "unit": "claude-506", "lab": "claude", "tool": "claude506-slice",
        "train_sha256": train_sha, "train_tokens": tokens.len(),
        "recipe": {"pretrain_tokens": pretrain, "pretrain_stages": stages, "sft_tokens": sft,
                   "batch_size": batch, "seq_len": seq, "seed": seed, "sft_mix": null},
        "stages": stage_json, "records": recs, "slice_tokens": out.len(), "slice_non_bos_tokens": nonbos,
        "slice_sha256": hex(&ob), "slice_bytes": ob.len(),
        "header_note": "bytes 0..64 are the source UORT header with the token count at 8..16 replaced",
    });
    std::fs::write(&a["json"], serde_json::to_string_pretty(&v).unwrap() + "\n").expect("write --json");
    eprintln!("records {recs} tokens {} sha {}", out.len(), hex(&ob));
}
