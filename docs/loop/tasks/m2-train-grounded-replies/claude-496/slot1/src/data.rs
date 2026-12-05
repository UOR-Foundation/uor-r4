//! Loads extractor output (rows.jsonl + frames.i32le) into per-item candidate tables. Integer only.
use serde_json::Value;
use std::fs;
pub const D: usize = 64;
pub const J: usize = 6;
pub const W: usize = 12;

#[derive(Clone)]
pub struct Item {
    pub id: String,
    pub real: bool,
    pub pair: String,
    pub twin: String,
    pub order: i64,
    pub family: String,
    pub gold: Option<usize>, // gold value step
    pub steps: Vec<usize>,   // candidate steps
    pub u: Vec<[i32; D]>,    // frame at the step (gate input)
    pub p: Vec<[i32; D]>,    // 6-frame floor mean ending at step-1
    pub q: [i32; D],         // 12-frame floor mean ending at L
    pub native_rank1: Option<usize>,
    pub gold_missing: bool,
}

pub fn floor_div(n: i64, d: i64) -> i64 {
    n.div_euclid(d)
}

fn span_mean(f: &[[i32; D]], lo: usize, hi: usize) -> [i32; D] {
    let n = (hi + 1 - lo) as i64;
    std::array::from_fn(|i| {
        let s: i64 = (lo..=hi).map(|t| f[t][i] as i64).sum();
        floor_div(s, n) as i32
    })
}

pub fn load(dir: &str) -> Vec<Item> {
    let rows = fs::read_to_string(format!("{}/rows.jsonl", dir)).unwrap();
    let raw = fs::read(format!("{}/frames.i32le", dir)).unwrap();
    let all: Vec<i32> = raw.chunks_exact(4).map(|c| i32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
    let mut out = Vec::new();
    for l in rows.lines().filter(|l| !l.is_empty()) {
        let r: Value = serde_json::from_str(l).unwrap();
        let len = r["len"].as_u64().unwrap() as usize;
        let off = r["frame_offset"].as_u64().unwrap() as usize;
        let last = r["last"].as_u64().unwrap() as usize;
        let f: Vec<[i32; D]> = (0..len).map(|t| std::array::from_fn(|i| all[(off + t) * D + i])).collect();
        let real = r["kind"] == "real";
        let gold = if real {
            let ai = r["asked_fact"].as_u64().unwrap() as usize;
            Some(r["facts"][ai]["value_step"].as_u64().unwrap() as usize)
        } else {
            None
        };
        let mut steps = Vec::new();
        let (mut u, mut p) = (Vec::new(), Vec::new());
        if last >= W {
            for s in 1..=(last + 1 - W) {
                steps.push(s);
                u.push(f[s]);
                p.push(span_mean(&f, s.saturating_sub(J), s - 1));
            }
        }
        let q = span_mean(&f, last + 1 - W, last);
        let np: Vec<i64> = r["native_p"].as_array().unwrap().iter().map(|x| x.as_i64().unwrap()).collect();
        let ps: Vec<usize> = r["native_picked_steps"].as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as usize).collect();
        let mut best: Option<usize> = None;
        let mut bp = i64::MIN;
        for (i, &w) in np.iter().enumerate() {
            if w > bp {
                bp = w;
                best = Some(ps[i]);
            }
        }
        let gold_missing = gold.map_or(false, |g| !steps.contains(&g));
        out.push(Item {
            id: r["id"].as_str().unwrap().into(),
            real,
            pair: r["pair"].as_str().unwrap_or("").into(),
            twin: r["twin"].as_str().unwrap_or("").into(),
            order: r["order"].as_i64().unwrap_or(0),
            family: r["family"].as_str().unwrap_or("").into(),
            gold,
            steps,
            u,
            p,
            q,
            native_rank1: best,
            gold_missing,
        });
    }
    out
}
