//! (claude-504: copied from claude-502/slot3; slots are ANCHORS. `Lab.name_ends` holds, per fact, the DOT that closes the fact's
//! sentence, and `Lab.qname_end` is the question mark. Facts whose sentence has no closing DOT before the question are dropped
//! from the label lists and, if asked, leave `asked = None` with `unanchored = true`.)
//! Loads extractor output (rows.jsonl + frames.i32le + manifest.json). Observations carry NO labels; labels
//! live in a separate struct so every prediction path is label-free by construction. Integer only.
use serde_json::Value;
use std::fs;
pub const D: usize = 64;
pub const WIN: usize = 12; // pointer window: back from the anchor DOT over its sentence

pub struct Obs {
    pub id: String,
    pub ids: Vec<u16>,
    pub qm: usize,     // position of the unique question mark
    pub qstart: usize, // first position of the question segment (after the last DOT before qm)
    pub frames: Vec<[i32; D]>,
    pub dots: Vec<bool>,
    pub native_best: Option<usize>, // step the native read ranks first
}
#[derive(Clone)]
pub struct Lab {
    pub real: bool,
    pub order: i64,
    pub pair: String,
    pub twin: String,
    pub name_ends: Vec<usize>,     // true passage name-ends (facts, written order)
    pub value_steps: Vec<usize>,   // gold value step per fact
    pub asked: Option<usize>,      // index into facts of the asked actor
    pub qname_end: Option<usize>,  // claude-504: the question mark (query anchor) for real, anchored items
    pub unanchored: bool,          // real item whose asked fact has no closing DOT before the question
}
pub struct Item {
    pub obs: Obs,
    pub lab: Lab,
}
pub fn find_seq(h: &[u16], n: &[u16]) -> Vec<usize> {
    if n.is_empty() || h.len() < n.len() {
        return vec![];
    }
    h.windows(n.len()).enumerate().filter_map(|(i, x)| (x == n).then_some(i)).collect()
}
pub fn load(dir: &str, strip_labels: bool) -> Vec<Item> {
    let man: Value = serde_json::from_str(&fs::read_to_string(format!("{}/manifest.json", dir)).unwrap()).unwrap();
    let dot_id = man["dot_id"].as_u64().unwrap() as u16;
    let rows = fs::read_to_string(format!("{}/rows.jsonl", dir)).unwrap();
    let raw = fs::read(format!("{}/frames.i32le", dir)).unwrap();
    let all: Vec<i32> = raw.chunks_exact(4).map(|c| i32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect();
    let mut out = Vec::new();
    for l in rows.lines().filter(|l| !l.is_empty()) {
        let mut r: Value = serde_json::from_str(l).unwrap();
        out.push(item_from_row(&mut r, &all, dot_id, strip_labels));
    }
    out
}
pub fn item_from_row(r: &mut Value, all: &[i32], dot_id: u16, strip: bool) -> Item {
    let len = r["len"].as_u64().unwrap() as usize;
    let off = r["frame_offset"].as_u64().unwrap() as usize;
    let qm = r["qm"].as_u64().unwrap() as usize;
    let ids: Vec<u16> = r["ids"].as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as u16).collect();
    let frames: Vec<[i32; D]> = (0..len).map(|t| std::array::from_fn(|i| all[(off + t) * D + i])).collect();
    let dots: Vec<bool> = ids.iter().map(|&t| t == dot_id).collect();
    let qstart = (0..qm).rev().find(|&t| dots[t]).map_or(4, |t| t + 1);
    let np: Vec<i64> = r["native_p"].as_array().unwrap().iter().map(|x| x.as_i64().unwrap()).collect();
    let ps: Vec<usize> = r["native_picked_steps"].as_array().unwrap().iter().map(|x| x.as_u64().unwrap() as usize).collect();
    let mut native_best = None;
    let mut bp = i64::MIN;
    for (i, &w) in np.iter().enumerate() {
        if w > bp {
            bp = w;
            native_best = Some(ps[i]);
        }
    }
    let id: String = r["id"].as_str().unwrap().into();
    // labels (kept separate); with strip every label field is removed from the row first
    if strip {
        for k in ["kind", "pair", "twin", "family", "order", "facts", "asked_fact", "answer"] {
            r.as_object_mut().unwrap().remove(k);
        }
    }
    let facts = r.get("facts").and_then(|f| f.as_array()).cloned().unwrap_or_default();
    let raw_asked = r.get("asked_fact").and_then(|x| x.as_u64()).map(|x| x as usize);
    let (mut name_ends, mut value_steps, mut asked, mut asked_unanchored) = (Vec::new(), Vec::new(), None, false);
    for (i, f) in facts.iter().enumerate() {
        let vstep = f["value_step"].as_u64().unwrap() as usize;
        match (vstep + 1..qstart).find(|&t| dots[t]) {
            Some(a) => {
                if raw_asked == Some(i) {
                    asked = Some(name_ends.len());
                }
                name_ends.push(a);
                value_steps.push(vstep);
            }
            None => asked_unanchored |= raw_asked == Some(i),
        }
    }
    let real = r.get("kind").map_or(false, |k| k == "real");
    Item {
        obs: Obs { id, ids, qm, qstart, frames, dots, native_best },
        lab: Lab {
            real,
            order: r.get("order").and_then(|x| x.as_i64()).unwrap_or(0),
            pair: r.get("pair").and_then(|x| x.as_str()).unwrap_or("").into(),
            twin: r.get("twin").and_then(|x| x.as_str()).unwrap_or("").into(),
            name_ends,
            value_steps,
            asked,
            qname_end: if real && asked.is_some() { Some(qm) } else { None },
            unanchored: real && asked_unanchored,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    /// the real load path: a row with every label field, loaded with and without strip, yields the same observation and no labels when stripped
    #[test]
    fn strip_removes_every_label_and_keeps_the_observation() {
        let ids = vec![0, 55, 2728, 28, 100, 7, 8, 9, 16, 5, 100, 33, 1];
        let frames: Vec<i32> = (0..ids.len() * D).map(|x| x as i32).collect();
        let row = || json!({"id": "x-1-0", "kind": "real", "ids": ids, "len": ids.len(), "qm": 11, "last": 12, "frame_offset": 0, "pair": "x-1", "twin": "x-1-1",
            "family": "H2", "order": 0, "facts": [{"name": "A", "value": "b", "name_pos": 4, "name_len": 1, "value_step": 7, "value_tok": 9}],
            "asked_fact": 0, "answer": "b", "native_picked_steps": [7], "native_p": [3], "planted_extra_label": 1});
        let (mut r1, mut r2) = (row(), row());
        let a = item_from_row(&mut r1, &frames, 16, false);
        let b = item_from_row(&mut r2, &frames, 16, true);
        assert_eq!((a.obs.qstart, a.obs.qm, a.lab.name_ends.clone(), a.lab.qname_end, a.lab.asked, a.lab.unanchored), (9, 11, vec![8], Some(11), Some(0), false));
        assert!(a.lab.real && !b.lab.real && b.lab.name_ends.is_empty() && b.lab.asked.is_none() && b.lab.qname_end.is_none() && b.lab.pair.is_empty());
        assert_eq!((a.obs.ids.clone(), a.obs.frames.clone(), a.obs.dots.clone(), a.obs.qstart, a.obs.native_best), (b.obs.ids.clone(), b.obs.frames.clone(), b.obs.dots.clone(), b.obs.qstart, b.obs.native_best));
        for k in ["kind", "pair", "twin", "family", "order", "facts", "asked_fact", "answer"] {
            assert!(r2.get(k).is_none());
        }
    }
}
