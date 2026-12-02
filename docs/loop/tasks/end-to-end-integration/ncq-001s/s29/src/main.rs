//! S29: exact streaming actor-key latch and learned native-state token-event gates.
//! Read-only original V4 states are passed token-by-token; no actor ID or answer source at prediction.
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{fs, io::Write, path::Path};
use uor_r4_native_vector::butterfly_kvread::{kv_score, KV_KEY_DIM};
const D: usize = KV_KEY_DIM;
const CARRIED: u16 = 2591;
const ARTICLE: u16 = 265;
const CARRY: u16 = 2028;
const TRACE_SHA: &str = "08d56080fd3827fc2dc10a6a007255f40ad264f79e918e6f12a74eaad39e8c06";
const CLASSES: [&str; 3] = ["source_cue", "article_cue", "query_cue"];
fn hash(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
#[derive(Clone, Serialize, Deserialize)]
struct Trace {
    article: usize,
    side: usize,
    reversed: bool,
    swapped_assignment: bool,
    ids: Vec<u16>,
    n: Vec<Vec<i32>>,
    source_end: usize,
    source_actor_end: [usize; 2],
    source_value_step: [usize; 2],
    actual_value_token_ids: [u16; 2],
    source_relation_cues: Vec<usize>,
    article_cues: Vec<usize>,
    query_cues: Vec<usize>,
    query_actor_end: usize,
    gold_value_token_id: u16,
    original_source_scores: [i32; 2],
    original_sparse_weights: [i32; 2],
    native_key_lag_and_score_parity: bool,
    original_pair_correct: bool,
}
fn archive() -> &'static [u8] {
    include_bytes!("../evidence/native56.jsonl")
}
fn population() -> Vec<Trace> {
    let b = archive();
    assert_eq!(hash(b), TRACE_SHA);
    let rows: Vec<Trace> = b
        .split(|&c| c == b'\n')
        .filter(|v| !v.is_empty())
        .map(|r| {
            let v: Value = serde_json::from_slice(r).unwrap();
            assert_eq!(v["schema"], "ncq001s29/original-native-trace");
            serde_json::from_value(v).unwrap()
        })
        .collect();
    assert_eq!(rows.len(), 56);
    for a in &rows {
        assert!(a.native_key_lag_and_score_parity);
        assert_eq!(a.ids.len(), a.n.len());
        assert_eq!(a.source_relation_cues.len(), 2);
        assert_eq!(a.article_cues.len(), 2);
        assert_eq!(a.query_cues.len(), 1);
        assert_eq!(a.gold_value_token_id, a.actual_value_token_ids[a.side]);
        assert_eq!(a.ids[a.query_cues[0]], CARRY);
        assert_eq!(
            a.source_relation_cues
                .iter()
                .map(|&i| a.ids[i])
                .collect::<Vec<_>>(),
            [CARRIED; 2]
        );
        assert_eq!(
            a.article_cues.iter().map(|&i| a.ids[i]).collect::<Vec<_>>(),
            [ARTICLE; 2]
        );
        for j in 0..2 {
            assert_eq!(
                a.source_relation_cues
                    .contains(&(a.source_actor_end[j] + 1)),
                true
            );
            assert_eq!(a.article_cues.contains(&(a.source_value_step[j] - 1)), true);
            assert_eq!(a.ids[a.source_value_step[j]], a.actual_value_token_ids[j]);
        }
        assert_eq!(a.query_cues[0], a.query_actor_end + 1);
        assert!(a.n.iter().all(|v| v.len() == D));
    }
    rows
}
fn actual_class(id: u16) -> Option<usize> {
    match id {
        CARRIED => Some(0),
        ARTICLE => Some(1),
        CARRY => Some(2),
        _ => None,
    }
}
fn events(r: &Trace) -> Vec<(usize, [i32; D], Option<usize>)> {
    r.ids
        .iter()
        .enumerate()
        .map(|(i, &tok)| {
            let n: [i32; D] = r.n[i].clone().try_into().unwrap();
            (i, n, actual_class(tok))
        })
        .collect()
}
#[derive(Clone, Serialize, Deserialize)]
struct EventGate {
    class: String,
    weights: Vec<i64>,
    threshold: i64,
    train_positive: usize,
    train_negative: usize,
    dev_tp: usize,
    dev_fp: usize,
    dev_fn: usize,
}
impl EventGate {
    fn fire(&self, n: &[i32; D]) -> bool {
        self.score(n) >= self.threshold
    }
    fn score(&self, n: &[i32; D]) -> i64 {
        assert_eq!(self.weights.len(), D);
        self.weights
            .iter()
            .zip(n.iter())
            .fold(0i64, |sum, (&w, &x)| {
                sum.saturating_add(w.saturating_mul(i64::from(x)))
            })
    }
}
fn train_gate(train: &[Trace], dev: &[Trace], kind: usize) -> EventGate {
    let mut positive = [0i64; D];
    let mut negative = [0i64; D];
    let (mut np, mut nn) = (0i64, 0i64);
    for row in train {
        for (_, n, actual) in events(row) {
            let (sum, count) = if actual == Some(kind) {
                (&mut positive, &mut np)
            } else {
                (&mut negative, &mut nn)
            };
            *count += 1;
            for d in 0..D {
                sum[d] += i64::from(n[d]);
            }
        }
    }
    assert!(np > 0 && nn > 0);
    let weights = (0..D)
        .map(|d| positive[d] / np - negative[d] / nn)
        .collect::<Vec<_>>();
    let base = EventGate {
        class: CLASSES[kind].into(),
        weights,
        threshold: 0,
        train_positive: np as usize,
        train_negative: nn as usize,
        dev_tp: 0,
        dev_fp: 0,
        dev_fn: 0,
    };
    let samples: Vec<_> = dev.iter().flat_map(events).collect();
    assert!(!samples.is_empty());
    let mut candidates: Vec<i64> = samples.iter().map(|(_, n, _)| base.score(n)).collect();
    candidates.sort_unstable();
    candidates.dedup();
    candidates.push(candidates.last().copied().unwrap().saturating_add(1));
    let mut best: Option<EventGate> = None;
    for threshold in candidates {
        let mut candidate = EventGate {
            threshold,
            ..base.clone()
        };
        for (_, n, event) in &samples {
            let actual = *event == Some(kind);
            let predict = candidate.fire(n);
            match (predict, actual) {
                (true, true) => candidate.dev_tp += 1,
                (true, false) => candidate.dev_fp += 1,
                (false, true) => candidate.dev_fn += 1,
                _ => {}
            }
        }
        let rank = |g: &EventGate| {
            let merit = i64::try_from(g.dev_tp).unwrap() * 1000
                - i64::try_from(g.dev_fp).unwrap() * 5000
                - i64::try_from(g.dev_fn).unwrap() * 1000;
            (merit, -(g.dev_fp as i64), g.dev_tp as i64, g.threshold)
        };
        if best.as_ref().is_none_or(|b| rank(&candidate) > rank(b)) {
            best = Some(candidate)
        }
    }
    best.unwrap()
}
#[derive(Serialize, Deserialize, Clone)]
struct Decision {
    article: usize,
    reversed: bool,
    swapped_assignment: bool,
    side: usize,
    mode: String,
    cue_source: Vec<usize>,
    cue_article: Vec<usize>,
    cue_query: Vec<usize>,
    conflicts: usize,
    stored: usize,
    value_ids: Vec<u16>,
    query_found: bool,
    events_exact: bool,
    predicted: Option<u16>,
    margin: Option<i64>,
    correct: bool,
    original_baseline_correct: bool,
}
fn read_online(r: &Trace, mode: &str, gates: Option<&[EventGate]>) -> Decision {
    let mut stored: Vec<([i32; D], u16)> = Vec::new();
    let mut last_n: Option<[i32; D]> = None;
    let mut pending: Option<[i32; D]> = None;
    let mut value_next = false;
    let mut query_latch: Option<[i32; D]> = None;
    let mut cues: [Vec<usize>; 3] = std::array::from_fn(|_| Vec::new());
    let mut conflicts = 0usize;
    for (t, &token) in r.ids.iter().enumerate() {
        let n: [i32; D] = r.n[t].clone().try_into().unwrap();
        if value_next {
            if let Some(k) = pending.take() {
                stored.push((k, token));
            } else {
                conflicts += 1
            }
            value_next = false;
        }
        let trigger: [bool; 3] = if mode == "learned" {
            let g = gates.expect("learned gates");
            [g[0].fire(&n), g[1].fire(&n), g[2].fire(&n)]
        } else {
            [token == CARRIED, token == ARTICLE, token == CARRY]
        };
        if trigger.iter().filter(|&&x| x).count() > 1 {
            conflicts += 1;
        }
        if trigger[0] {
            cues[0].push(t);
            if let Some(prev) = last_n {
                pending = Some(if mode == "wrong_timing" { n } else { prev });
            } else {
                conflicts += 1;
            }
        }
        if trigger[1] {
            cues[1].push(t);
            if pending.is_some() && !value_next {
                value_next = true;
            } else {
                conflicts += 1;
            }
        }
        if trigger[2] {
            cues[2].push(t);
            if stored.len() >= 2 {
                if let Some(prev) = last_n {
                    query_latch = Some(if mode == "wrong_timing" { n } else { prev });
                } else {
                    conflicts += 1
                }
            } else {
                conflicts += 1
            }
        }
        last_n = Some(n);
    }
    let events_exact =
        cues[0] == r.source_relation_cues && cues[1] == r.article_cues && cues[2] == r.query_cues;
    let ready = conflicts == 0
        && !value_next
        && pending.is_none()
        && stored.len() == 2
        && query_latch.is_some()
        && cues[0].len() == 2
        && cues[1].len() == 2
        && cues[2].len() == 1;
    let mut predicted = None;
    let mut margin = None;
    let mut correct = false;
    if ready {
        let q = query_latch.unwrap();
        let scores = stored
            .iter()
            .map(|(key, _)| kv_score(&q, key))
            .collect::<Vec<_>>();
        assert_eq!(scores.len(), 2);
        let winner = if scores[0] > scores[1] {
            0
        } else if scores[1] > scores[0] {
            1
        } else {
            usize::MAX
        };
        if winner != usize::MAX {
            predicted = Some(stored[winner].1);
            correct = predicted == Some(r.gold_value_token_id);
        }
        let gold_position = stored.iter().position(|(_, v)| *v == r.gold_value_token_id);
        if let Some(g) = gold_position {
            assert_eq!(
                stored
                    .iter()
                    .filter(|(_, v)| *v == r.gold_value_token_id)
                    .count(),
                1
            );
            margin = Some(i64::from(scores[g]) - i64::from(scores[1 - g]));
            correct &= margin.unwrap() > 0;
        }
    }
    let original = r.original_source_scores[r.side] > r.original_source_scores[1 - r.side];
    assert_eq!(original, r.original_pair_correct);
    Decision {
        article: r.article,
        reversed: r.reversed,
        swapped_assignment: r.swapped_assignment,
        side: r.side,
        mode: mode.into(),
        cue_source: cues[0].clone(),
        cue_article: cues[1].clone(),
        cue_query: cues[2].clone(),
        conflicts,
        stored: stored.len(),
        value_ids: stored.iter().map(|(_, v)| *v).collect(),
        query_found: query_latch.is_some(),
        events_exact,
        predicted,
        margin,
        correct,
        original_baseline_correct: original,
    }
}
fn blind(r: &Trace, mode: &str) -> Decision {
    let mut d = read_online(r, "symbolic", None);
    d.mode = mode.into();
    if mode == "blind" {
        // A question-independent reader selects the first stored value only.
        d.predicted = d.value_ids.first().copied();
        d.correct = d.predicted == Some(r.gold_value_token_id);
        d.margin = None;
    } else {
        assert_eq!(mode, "no_latch");
        d.predicted = None;
        d.correct = false;
        d.margin = None;
        d.query_found = false;
    }
    d
}
fn original(r: &Trace) -> Decision {
    let mut d = blind(r, "no_latch");
    d.mode = "original_v4_pairwise".into();
    d.correct = r.original_pair_correct;
    d.margin = Some(
        i64::from(r.original_source_scores[r.side])
            - i64::from(r.original_source_scores[1 - r.side]),
    );
    d
}
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
struct Grade {
    articles: usize,
    conditions: usize,
    questions: usize,
    complete: usize,
    reciprocal: usize,
    correct: usize,
    event_exact: usize,
    stored_two: usize,
    query_found: usize,
    conflicts: usize,
}
fn grade(rows: &[Decision]) -> Grade {
    let mut v = rows.to_vec();
    v.sort_by_key(|r| (r.article, r.reversed, r.swapped_assignment, r.side));
    assert_eq!(v.len() % 8, 0);
    let mut full = 0;
    let mut reciprocal = 0;
    for group in v.chunks_exact(8) {
        let mut whole = true;
        for pair in group.chunks_exact(2) {
            assert_eq!((pair[0].side, pair[1].side), (0, 1));
            let passed = pair.iter().all(|r| r.correct);
            reciprocal += usize::from(passed);
            whole &= passed;
        }
        full += usize::from(whole);
    }
    Grade {
        articles: v.len() / 8,
        conditions: v.len() / 2,
        questions: v.len(),
        complete: full,
        reciprocal,
        correct: v.iter().filter(|r| r.correct).count(),
        event_exact: v.iter().filter(|r| r.events_exact).count(),
        stored_two: v.iter().filter(|r| r.stored == 2).count(),
        query_found: v.iter().filter(|r| r.query_found).count(),
        conflicts: v.iter().map(|r| r.conflicts).sum(),
    }
}
#[derive(Serialize, Deserialize)]
struct Lock {
    schema: String,
    trace_sha: String,
    source_sha: String,
    order_sha: String,
    method_sha: String,
    gates: Vec<EventGate>,
    train_scores: Value,
    dev_scores: Value,
    transfer_opened: bool,
}
fn subset<'a>(rows: &'a [Trace], articles: &[usize]) -> Vec<&'a Trace> {
    rows.iter()
        .filter(|r| articles.contains(&r.article))
        .collect()
}
fn evaluate(rows: &[&Trace], mode: &str, gates: Option<&[EventGate]>) -> (Grade, Vec<Decision>) {
    let decisions = rows
        .iter()
        .map(|&r| match mode {
            "learned" => read_online(r, "learned", gates),
            "symbolic" => read_online(r, "symbolic", None),
            "wrong_timing" => read_online(r, "wrong_timing", None),
            "blind" => blind(r, "blind"),
            "no_latch" => blind(r, "no_latch"),
            "original_v4_pairwise" => original(r),
            _ => panic!("wrong evaluation mode"),
        })
        .collect::<Vec<_>>();
    (grade(&decisions), decisions)
}
fn new_file(path: &Path, bytes: &[u8]) {
    let mut f = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .unwrap();
    f.write_all(bytes).unwrap();
    f.flush().unwrap();
}
const MODES: [&str; 6] = [
    "learned",
    "symbolic",
    "wrong_timing",
    "blind",
    "no_latch",
    "original_v4_pairwise",
];
fn main() {
    let args: Vec<_> = std::env::args().collect();
    assert_eq!(args.len(), 3, "USAGE S29 select|test OUTPUT_DIR");
    let dir = Path::new(&args[2]);
    fs::create_dir_all(dir).unwrap();
    let lock_path = dir.join("DEV-LOCK.json");
    let test_path = dir.join("TRANSFER-ONCE.jsonl");
    let rows = population();
    if args[1] == "select" {
        assert!(
            !lock_path.exists() && !test_path.exists(),
            "no refit after a lock or TEST"
        );
        let train = rows
            .iter()
            .filter(|r| r.article < 4)
            .cloned()
            .collect::<Vec<_>>();
        let dev = rows
            .iter()
            .filter(|r| r.article == 4)
            .cloned()
            .collect::<Vec<_>>();
        assert_eq!((train.len(), dev.len()), (32, 8));
        let gates = (0..3)
            .map(|j| train_gate(&train, &dev, j))
            .collect::<Vec<_>>();
        let mut train_summary = serde_json::Map::new();
        let mut dev_summary = serde_json::Map::new();
        for mode in MODES {
            let (tr, _) = evaluate(&subset(&train, &[0, 1, 2, 3]), mode, Some(&gates));
            let (dv, _) = evaluate(&subset(&dev, &[4]), mode, Some(&gates));
            eprintln!(
                "DEV {mode} correct {}/8, reciprocal {}/4, complete {}/1; exact cue events {}",
                dv.correct, dv.reciprocal, dv.complete, dv.event_exact
            );
            train_summary.insert(mode.into(), serde_json::to_value(tr).unwrap());
            dev_summary.insert(mode.into(), serde_json::to_value(dv).unwrap());
        }
        let lock = Lock {
            schema: "ncq001s29/1".into(),
            trace_sha: TRACE_SHA.into(),
            source_sha: hash(include_bytes!("main.rs")),
            order_sha: hash(include_bytes!("../../S29-ORDER.md")),
            method_sha: hash(include_bytes!("../../S29-METHOD-LOCK.md")),
            gates,
            train_scores: Value::Object(train_summary),
            dev_scores: Value::Object(dev_summary),
            transfer_opened: false,
        };
        new_file(
            &lock_path,
            format!("{}\n", serde_json::to_string(&lock).unwrap()).as_bytes(),
        );
        println!(
            "{}",
            json!({"event":"DEV_LOCKED","sha":hash(&fs::read(lock_path).unwrap())})
        );
    } else if args[1] == "test" {
        assert!(
            lock_path.exists() && !test_path.exists(),
            "DEV lock required, no second opening"
        );
        let original = fs::read(&lock_path).unwrap();
        let lock: Lock = serde_json::from_slice(&original).unwrap();
        assert_eq!(lock.schema, "ncq001s29/1");
        assert_eq!(lock.trace_sha, TRACE_SHA);
        assert_eq!(lock.source_sha, hash(include_bytes!("main.rs")));
        assert_eq!(lock.order_sha, hash(include_bytes!("../../S29-ORDER.md")));
        assert_eq!(
            lock.method_sha,
            hash(include_bytes!("../../S29-METHOD-LOCK.md"))
        );
        assert_eq!(lock.gates.len(), 3);
        assert!(!lock.transfer_opened);
        let transfer = rows.iter().filter(|r| r.article >= 5).collect::<Vec<_>>();
        assert_eq!(transfer.len(), 16);
        let mut out = serde_json::Map::new();
        for mode in MODES {
            let (g, details) = evaluate(&transfer, mode, Some(&lock.gates));
            out.insert(mode.into(), json!({"grade":g,"details":details}));
        }
        let receipt = json!({"schema":"ncq001s29-transfer/1",
     "locked_sha":hash(&original),"posthoc_already_exposed":true,
     "original_S21_TEST_unopened":true,"results":out});
        new_file(&test_path, format!("{}\n", receipt).as_bytes());
        println!(
            "{}",
            json!({"event":"TRANSFER_OPENED_ONCE","sha":hash(&fs::read(test_path).unwrap())})
        );
    } else {
        panic!("invalid action")
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn source_and_event_population() {
        let x = population();
        assert_eq!(x.len(), 56);
        for r in &x {
            assert_eq!(r.n.len(), r.ids.len());
            assert_eq!(r.query_cues.len(), 1)
        }
    }
    #[test]
    fn original_native_source_margin_consistent() {
        for r in population() {
            assert_eq!(original(&r).correct, r.original_pair_correct);
        }
    }
}
