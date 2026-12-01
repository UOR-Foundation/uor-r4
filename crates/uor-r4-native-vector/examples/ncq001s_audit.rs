// Offline diagnostic only: no serving changes or fitting.
use serde_json::{json, Value};
use std::{collections::BTreeMap, fs};
use uor_r4_native_vector::source_reader::{source_sites, SourceSite, MAX_RELEASE};
fn rows(p: &str) -> Vec<Value> {
    fs::read_to_string(p)
        .unwrap()
        .lines()
        .map(|s| serde_json::from_str(s).unwrap())
        .collect()
}
fn ids(v: &Value) -> Vec<u32> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|x| x.as_u64().unwrap() as u32)
        .collect()
}
fn entry(s: &SourceSite) -> Vec<u32> {
    s.to_words()[1..9].to_vec()
}
fn terminal(s: &[SourceSite], a: usize, n: usize) -> [i32; 8] {
    let e = a + n - 1;
    let w = s[e].to_words();
    let start = s[a].to_words();
    let contact = |i: usize| s.get(i).map_or(0, |x| x.to_words()[9] as i32);
    [
        n as i32,
        w[10] as i32 + w[9] as i32 - start[10] as i32,
        w[9] as i32,
        contact(e + 1),
        contact(e + 2),
        i32::from(e + 1 == s.len()),
        (n as i32 - 1) / 3,
        w[3] as i32 - w[2] as i32,
    ]
}
fn main() {
    let p = std::env::args().nth(1).expect("input directory");
    let truth: BTreeMap<_, _> = rows(&format!("{p}/truth.jsonl"))
        .into_iter()
        .map(|r| (r["id"].as_u64().unwrap(), r))
        .collect();
    for split in ["fit", "development"] {
        let rr = rows(&format!("{p}/{split}-aligned.jsonl"));
        let mut out = Vec::new();
        let mut geom = BTreeMap::new();
        for r in rr {
            let id = r["id"].as_u64().unwrap();
            let t = &truth[&id];
            if t["domain"] != "squad" {
                continue;
            }
            let src = ids(&r["source"]);
            let q = ids(&r["question"]);
            let sites = source_sites(&src, &q);
            let es: Vec<_> = sites.iter().map(entry).collect();
            let classes = es.iter().collect::<std::collections::BTreeSet<_>>().len();
            geom.insert(id, (src, es.clone()));
            let g = &t["aligned"]["source_tokens"];
            let mut row = json!({"id":id,"sites":sites.len(),"classes":classes,"gold_range":g,"partner":t["partner_id"]});
            if let (Some(a), Some(b)) = (g["start"].as_u64(), g["end"].as_u64()) {
                let (a, b) = (a as usize, b as usize);
                if a < b && b <= sites.len() {
                    let same: Vec<_> = es
                        .iter()
                        .enumerate()
                        .filter(|(_, x)| *x == &es[a])
                        .map(|(i, _)| i)
                        .collect();
                    row["entry_earlier_collision"] = json!(same[0] < a);
                    row["entry_class_size"] = json!(same.len());
                    if b - a <= MAX_RELEASE {
                        let target = terminal(&sites, a, b - a);
                        let ties: Vec<_> = (1..=MAX_RELEASE.min(sites.len() - a))
                            .filter(|&n| terminal(&sites, a, n) == target)
                            .collect();
                        row["terminal_class_size"] = json!(ties.len());
                        row["terminal_earlier_collision"] = json!(ties[0] < b - a);
                    }
                }
            }
            out.push(row);
        }
        let mut pairs = 0;
        let mut equal = 0;
        let mut eligible = 0;
        for r in &out {
            let id = r["id"].as_u64().unwrap();
            let j = r["partner"].as_u64().unwrap();
            if id >= j {
                continue;
            }
            let (s, a) = &geom[&id];
            let (t, b) = &geom[&j];
            if s == t && !a.is_empty() && !b.is_empty() {
                pairs += 1;
                equal += usize::from(a == b);
            }
            let other = out.iter().find(|x| x["id"] == j).unwrap();
            if [r, other].iter().all(|x| {
                x["entry_earlier_collision"] == false && x["terminal_earlier_collision"] == false
            }) {
                eligible += 1;
            }
        }
        let count = |k: &str, v: bool| out.iter().filter(|r| r[k] == v).count();
        println!(
            "{}",
            json!({"split":split,"rows":out.len(),"entry_admitted":count("entry_earlier_collision",true)+count("entry_earlier_collision",false),"entry_earlier_collision":count("entry_earlier_collision",true),"terminal_admitted":count("terminal_earlier_collision",true)+count("terminal_earlier_collision",false),"terminal_earlier_collision":count("terminal_earlier_collision",true),"same_passage_pairs":pairs,"identical_entry_arrays":equal,"pair_joint_ceiling":eligible,"detail":out})
        );
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn length_distinguishes_terminal() {
        let s = source_sites(&[7, 8, 9, 7], &[7]);
        assert_ne!(terminal(&s, 0, 1), terminal(&s, 0, 2));
    }
    #[test]
    fn repeated_context_collides() {
        let s = source_sites(&[8; 40], &[7]);
        assert_eq!(entry(&s[0]), entry(&s[39]));
    }
}
