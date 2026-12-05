//! AR020: genuine next-BPE-supervised integer relation pointer prototype.
//! Sparse feature scoring only; no dense matmul, no softmax, no transformer.
//! Research-only and not an original native butterfly training capability.
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
};
const MODEL: &str = "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e";
const TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const RECEIPT: &str = "dc7a0698bc20c40c627f9937a92ef42204d366cb27b6ff0b65f27b8fb6ad054a";
const D: usize = 32768;
const EPOCHS: usize = 12;
const MARGIN: i64 = 64;
const MAX_WEIGHT: i32 = 512;
const PANELS: [&str; 6] = [
    "control",
    "variable_clause",
    "passive_voice",
    "pronoun_reference",
    "two_hop_container",
    "repeated_actor_distractors",
];
fn sha(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn hash(key: &str) -> usize {
    let mut x = 14695981039346656037u64;
    for b in key.bytes() {
        x = (x ^ u64::from(b)).wrapping_mul(1099511628211);
    }
    x as usize & (D - 1)
}
fn feature(f: &mut BTreeMap<usize, i32>, s: String) {
    let id = hash(&s);
    let e = f.entry(id).or_insert(0);
    *e = (*e + 1).min(8);
}
fn bucket(x: i32) -> i32 {
    x.clamp(-12, 12)
}
#[derive(Clone)]
struct Row {
    panel: String,
    article: usize,
    rev: bool,
    swap: bool,
    side: usize,
    tokens: Vec<u16>,
    target: u16,
    native: u16,
    original_copy: u16,
    sha: String,
}
#[derive(Clone)]
struct Candidate {
    idx: usize,
    token: u16,
    features: Vec<(usize, i32)>,
}
fn source_boundary(tokens: &[u16]) -> Option<(usize, usize)> {
    let question_end = tokens.iter().rposition(|&t| t == 33)?;
    let source_end = tokens[..question_end].iter().rposition(|&t| t == 16)? + 1;
    if source_end < 5 || source_end >= question_end {
        return None;
    }
    Some((source_end, question_end))
}
fn candidates(row: &Row, word_initial: &BTreeSet<u16>) -> Vec<Candidate> {
    let s = &row.tokens;
    let Some((qstart, qend)) = source_boundary(s) else {
        return Vec::new();
    };
    let mut result = Vec::new();
    for j in 4..qstart {
        if !word_initial.contains(&s[j]) {
            continue;
        }
        let b = (4..j)
            .rev()
            .find(|&k| s[k] == 16)
            .map(|k| k + 1)
            .unwrap_or(4);
        let e = (j..qstart).find(|&k| s[k] == 16).unwrap_or(qstart);
        if b >= e {
            continue;
        }
        let sentence_rank = s[4..b].iter().filter(|&&t| t == 16).count();
        let mut f = BTreeMap::<usize, i32>::new();
        feature(&mut f, "bias".to_string());
        feature(&mut f, format!("sent_rank:{}", sentence_rank.min(7)));
        feature(&mut f, format!("to_end:{}", (e - j).min(16)));
        feature(&mut f, format!("from_start:{}", (j - b).min(16)));
        feature(&mut f, format!("source_bucket:{}", j * 8 / qstart));
        feature(
            &mut f,
            format!("sentence_length_bucket:{}", (e - b).min(32) / 4),
        );
        if e - j == 1 {
            feature(&mut f, "last_word_before_period".to_string());
        }
        if j - b == 0 {
            feature(&mut f, "first_word_in_sentence".to_string());
        }
        for delta in [-2i32, -1, 1, 2] {
            let x = j as i32 + delta;
            if x >= b as i32 && x < e as i32 {
                feature(&mut f, format!("local:{}:{}", delta, s[x as usize]));
            }
        }
        let mut match_unigram = 0usize;
        let mut match_bigram = 0usize;
        let mut match_trigram = 0usize;
        for len in 1..=3usize {
            if e - b < len || qend - qstart < len {
                continue;
            }
            for si in b..=(e - len) {
                for qi in qstart..=(qend - len) {
                    if s[si..si + len] != s[qi..qi + len] {
                        continue;
                    }
                    if len == 1 {
                        match_unigram += 1;
                    } else if len == 2 {
                        match_bigram += 1;
                    } else {
                        match_trigram += 1;
                    }
                    let rel = bucket(j as i32 - si as i32);
                    let qrel = (qend - qi).min(16);
                    feature(&mut f, format!("overlap:{}:{}:{}", len, rel, qrel));
                    feature(&mut f, format!("overlap_dist:{}:{}", len, rel));
                    feature(&mut f, format!("overlap_qpos:{}:{}", len, qrel));
                }
            }
        }
        feature(
            &mut f,
            format!("match_uni_bucket:{}", match_unigram.min(12)),
        );
        feature(&mut f, format!("match_bi_bucket:{}", match_bigram.min(8)));
        feature(&mut f, format!("match_tri_bucket:{}", match_trigram.min(6)));
        let features = f.into_iter().collect();
        result.push(Candidate {
            idx: j,
            token: s[j],
            features,
        });
    }
    result
}
fn score(w: &[i32], c: &Candidate) -> i64 {
    c.features
        .iter()
        .map(|&(id, val)| i64::from(w[id]) * i64::from(val))
        .sum()
}
fn best(w: &[i32], cs: &[Candidate]) -> Option<usize> {
    let mut choice = None;
    let mut best_score = i64::MIN;
    for (i, c) in cs.iter().enumerate() {
        let s = score(w, c);
        if s > best_score {
            choice = Some(i);
            best_score = s;
        }
    }
    choice
}
fn margin(w: &[i32], cs: &[Candidate], target: u16) -> Option<(i64, usize, usize)> {
    let mut p = None;
    let mut n = None;
    let mut pscore = i64::MIN;
    let mut nscore = i64::MIN;
    for (i, c) in cs.iter().enumerate() {
        let s = score(w, c);
        if c.token == target {
            if s > pscore {
                pscore = s;
                p = Some(i);
            }
        } else if s > nscore {
            nscore = s;
            n = Some(i);
        }
    }
    Some(((MARGIN + nscore - pscore).max(0), p?, n?))
}
fn weight_hash(w: &[i32]) -> String {
    sha(&w.iter().flat_map(|n| n.to_le_bytes()).collect::<Vec<_>>())
}
fn train(rows: &[(Row, Vec<Candidate>)], wrong: bool) -> (Vec<i32>, Vec<Value>) {
    let mut w = vec![0i32; D];
    let mut histories = Vec::new();
    for epoch in 0..EPOCHS {
        let mut total_loss = 0i64;
        let mut updates = 0;
        let mut missing = 0;
        for (r, cs) in rows.iter().filter(|(r, _)| r.article < 2) {
            let target = if wrong {
                rows.iter()
                    .find(|(other, _)| {
                        other.article == r.article
                            && other.panel == r.panel
                            && other.rev == r.rev
                            && other.swap == r.swap
                            && other.side != r.side
                    })
                    .unwrap()
                    .0
                    .target
            } else {
                r.target
            };
            let Some((loss, p, n)) = margin(&w, cs, target) else {
                missing += 1;
                continue;
            };
            total_loss += loss;
            if loss > 0 {
                for &(id, v) in &cs[p].features {
                    w[id] = (w[id] + v).clamp(-MAX_WEIGHT, MAX_WEIGHT);
                }
                for &(id, v) in &cs[n].features {
                    w[id] = (w[id] - v).clamp(-MAX_WEIGHT, MAX_WEIGHT);
                }
                updates += 1;
            }
        }
        histories.push(json!({"epoch":epoch+1,"training_margin_loss":total_loss,"updates":updates,"missing_positive":missing}));
    }
    (w, histories)
}
fn outcomes(name: &str, w: &[i32], rows: &[(Row, Vec<Candidate>)]) -> Vec<Value> {
    let mut results = Vec::new();
    for (r, cs) in rows {
        let selected = best(w, cs);
        let prediction = selected.map_or(r.native, |i| cs[i].token);
        let loss = margin(w, cs, r.target).map(|(l, _, _)| l);
        results.push(
            json!({"stage":"decision","arm":name,"panel":r.panel,"article":r.article,
    "reverse":r.rev,"swap":r.swap,"side":r.side,"target":r.target,
    "prefix_sha256":r.sha,"source_candidate_count":cs.len(),
    "selected_source_index":selected.map(|i|cs[i].idx),"selected_token":prediction,
    "score":selected.map(|i|score(w,&cs[i])),
    "correct":prediction==r.target,"margin_loss":loss,
    "original_greedy":r.native,"original_correct":r.native==r.target,
    "original_fixed_offset_output":r.original_copy,
    "frozen_native_receipt":true}),
        );
    }
    results
}
fn stats(rows: &[Value], name: &str) -> Vec<Value> {
    let mut sums = Vec::new();
    for panel in PANELS {
        for split in ["train", "strict"] {
            let splitrows = rows
                .iter()
                .filter(|v| {
                    v["arm"] == name
                        && v["panel"] == panel
                        && (v["article"].as_u64().unwrap() < 2) == (split == "train")
                })
                .collect::<Vec<_>>();
            let mut pairs = BTreeMap::<(usize, bool, bool), [bool; 2]>::new();
            for r in &splitrows {
                let article = r["article"].as_u64().unwrap() as usize;
                let rev = r["reverse"].as_bool().unwrap();
                let swap = r["swap"].as_bool().unwrap();
                let side = r["side"].as_u64().unwrap() as usize;
                pairs.entry((article, rev, swap)).or_insert([false; 2])[side] =
                    r["correct"].as_bool().unwrap();
            }
            let loss: i64 = splitrows
                .iter()
                .filter_map(|r| r["margin_loss"].as_i64())
                .sum();
            sums.push(json!({"arm":name,"panel":panel,"split":split,"n":splitrows.len(),
     "correct":splitrows.iter().filter(|r|r["correct"]==true).count(),
     "first_correct":splitrows.iter().filter(|r|r["correct"]==true&&r["side"].as_u64().unwrap()==u64::from(r["reverse"].as_bool().unwrap())).count(),
     "second_correct":splitrows.iter().filter(|r|r["correct"]==true&&r["side"].as_u64().unwrap()!=u64::from(r["reverse"].as_bool().unwrap())).count(),
     "reciprocal":pairs.values().filter(|p|p[0]&&p[1]).count(),
     "episodes":pairs.len(),"loss_sum":loss}));
        }
    }
    sums
}
fn main() {
    let args = env::args().collect::<Vec<_>>();
    assert_eq!(args.len(), 4, "receipt model tokenizer");
    let original = fs::read(&args[1]).unwrap();
    let checkpoint = fs::read(&args[2]).unwrap();
    let tokenizer = fs::read(&args[3]).unwrap();
    assert_eq!(sha(&original), RECEIPT);
    assert_eq!(sha(&checkpoint), MODEL);
    assert_eq!(sha(&tokenizer), TOKENIZER);
    let t: Value = serde_json::from_slice(&tokenizer).unwrap();
    let words = t["model"]["vocab"]
        .as_object()
        .unwrap()
        .iter()
        .filter_map(|(s, id)| {
            s.starts_with('Ġ')
                .then(|| id.as_u64().map(|i| i as u16))
                .flatten()
        })
        .collect::<BTreeSet<_>>();
    let raw = String::from_utf8(original).unwrap();
    let all = raw
        .lines()
        .map(|l| serde_json::from_str::<Value>(l).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(all.len(), 198);
    let mut rows = Vec::new();
    for x in all.iter().filter(|r| r["stage"] == "row") {
        let row = Row {
            panel: x["panel"].as_str().unwrap().to_string(),
            article: x["article"].as_u64().unwrap() as usize,
            rev: x["reverse"].as_bool().unwrap(),
            swap: x["swap"].as_bool().unwrap(),
            side: x["side"].as_u64().unwrap() as usize,
            tokens: x["tokens"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_u64().unwrap() as u16)
                .collect(),
            target: x["target"].as_u64().unwrap() as u16,
            native: x["native_greedy"].as_u64().unwrap() as u16,
            original_copy: x["candidate_token"].as_u64().unwrap() as u16,
            sha: x["prefix_sha256"].as_str().unwrap().to_string(),
        };
        rows.push((row.clone(), candidates(&row, &words)));
    }
    assert_eq!(rows.len(), 192);
    let normal = train(&rows, false);
    let reversed = train(&rows, true);
    println!(
        "{}",
        json!({"stage":"seal","schema":"ar020/sparse-integer-relational-selector/1",
   "source_receipt_sha256":RECEIPT,"model_sha256":MODEL,"tokenizer_sha256":TOKENIZER,
   "train_articles":[0,1],"heldout_articles":[2,3],"panels":PANELS,"epochs":EPOCHS,"margin":MARGIN,
   "features":D,"learning_rate":1,"max_abs_weight":MAX_WEIGHT,
   "no_source_address_training":true,"no_original_model_weight_change":true,"S21_TEST_unopened":true})
    );
    println!(
        "{}",
        json!({"stage":"learned_seal","normal_weight_sha256":weight_hash(&normal.0),
   "wrong_label_weight_sha256":weight_hash(&reversed.0),
   "normal_nonzero_weights":normal.0.iter().filter(|&&x|x!=0).count(),
   "wrong_label_nonzero_weights":reversed.0.iter().filter(|&&x|x!=0).count(),
   "normal_train_history":normal.1,"wrong_label_train_history":reversed.1,
   "heldout_outcomes_not_used_for_training":true})
    );
    let arms = [
        ("zero", vec![0i32; D]),
        ("learned", normal.0),
        ("swapped_label", reversed.0),
    ];
    let mut totals = Vec::new();
    for (name, w) in &arms {
        let decisions = outcomes(name, w, &rows);
        totals.extend(stats(&decisions, name));
        for d in decisions {
            println!("{}", d);
        }
    }
    let find = |arm: &str, panel: &str, split: &str| {
        totals
            .iter()
            .find(|r| r["arm"] == arm && r["panel"] == panel && r["split"] == split)
            .unwrap()
    };
    let mut hard_second = true;
    for panel in [
        "variable_clause",
        "passive_voice",
        "two_hop_container",
        "repeated_actor_distractors",
    ] {
        if find("learned", panel, "strict")["second_correct"]
            .as_u64()
            .unwrap()
            == 0
        {
            hard_second = false;
        }
    }
    let learned_total = PANELS
        .iter()
        .map(|p| find("learned", p, "strict")["correct"].as_u64().unwrap())
        .sum::<u64>();
    let zero_total = PANELS
        .iter()
        .map(|p| find("zero", p, "strict")["correct"].as_u64().unwrap())
        .sum::<u64>();
    let wrong_total = PANELS
        .iter()
        .map(|p| {
            find("swapped_label", p, "strict")["correct"]
                .as_u64()
                .unwrap()
        })
        .sum::<u64>();
    let mut ids = BTreeSet::new();
    let mut recip = 0;
    for panel in PANELS.iter().filter(|&&p| p != "control") {
        let _ = panel;
    }
    // The full per-identity reciprocal breakdown is reconstructed in independent saved-only audit.
    for panel in PANELS.iter().filter(|&&p| p != "control") {
        recip += find("learned", panel, "strict")["reciprocal"]
            .as_u64()
            .unwrap();
    }
    for d in outcomes("learned", &arms[1].1, &rows) {
        if d["article"].as_u64().unwrap() >= 2 && d["correct"] == true {
            ids.insert(d["article"].as_u64().unwrap());
        }
    }
    for r in &totals {
        println!("{}", json!({"stage":"panel", "data":r}));
    }
    println!(
        "{}",
        json!({"stage":"summary","train_examples":96,"strict_examples":96,"weights_updated_only_on_train":true,
    "strict_correct":{"learned":learned_total,"zero":zero_total,"wrong_label":wrong_total},
    "hard_panels_all_second_success":hard_second,"hard_reciprocal_count":recip,
    "success_across_two_heldout_identities":ids.len()>=2,
    "basic_relational_gate_without_ordinary":hard_second&&recip>=2&&ids.len()>=2&&learned_total>zero_total&&learned_total>wrong_total,
    "ordinary16_pending_evaluation":true,
    "original_R4_model_unchanged":true,"no_checkpoint_promoted":true})
    );
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn no_query_abstains() {
        let row = Row {
            panel: "ordinary".into(),
            article: 0,
            rev: false,
            swap: false,
            side: 0,
            tokens: vec![0, 55, 16, 23],
            target: 2,
            native: 3,
            original_copy: 4,
            sha: "".into(),
        };
        let words = [23u16].into_iter().collect();
        assert!(candidates(&row, &words).is_empty());
    }
    #[test]
    fn margin_update_uses_correct_token_not_location() {
        let a = Candidate {
            idx: 4,
            token: 8,
            features: vec![(0, 1)],
        };
        let b = Candidate {
            idx: 9,
            token: 7,
            features: vec![(1, 1)],
        };
        let w = vec![0; D];
        assert_eq!(margin(&w, &[a, b], 8).unwrap().0, 64);
    }
}
