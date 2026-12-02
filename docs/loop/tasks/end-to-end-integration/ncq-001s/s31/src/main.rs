//! S31: original native integer quaternion frame quotients, same streaming latch controls.
//! Read-only original V4 states are passed token-by-token; no actor ID or answer source at prediction.
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{fs, io::Write, path::Path};
use uor_r4_native_vector::butterfly_kvread::{kv_score, KV_KEY_DIM};
use uor_r4_native_vector::butterfly_rotor::{isqrt_u64, quat_conj_q15, quat_mul_q15, Q15_ONE};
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
    include_bytes!("../../s29/evidence/native56.jsonl")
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
fn normq(slice: &[i32]) -> [i32; 4] {
    assert_eq!(slice.len(), 4);
    let sum: u64 = slice
        .iter()
        .map(|&v| {
            let i = i64::from(v);
            (i * i) as u64
        })
        .sum();
    if sum == 0 {
        return [Q15_ONE, 0, 0, 0];
    }
    let n = i64::try_from(isqrt_u64(sum).max(1)).unwrap();
    std::array::from_fn(|d| {
        let a = i64::from(slice[d]) * i64::from(Q15_ONE);
        let v = if a >= 0 {
            (a + n / 2) / n
        } else {
            -((-a + n / 2) / n)
        };
        v.clamp(-i64::from(Q15_ONE), i64::from(Q15_ONE)) as i32
    })
}
fn feature(
    n: &[i32; D],
    prev: Option<&[i32; D]>,
    prev2: Option<&[i32; D]>,
    mode: &str,
) -> [i32; D] {
    if mode == "absolute_locked" {
        return *n;
    }
    if mode == "delta_locked" {
        return std::array::from_fn(|d| {
            (i64::from(n[d]) - i64::from(prev.map_or(0, |p| p[d])))
                .clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
        });
    }
    assert!(matches!(mode, "right" | "left" | "wrong_lag"));
    let prior = if mode == "wrong_lag" { prev2 } else { prev };
    let mut result = [0i32; D];
    for lane in 0..(D / 4) {
        let off = lane * 4;
        let cur = normq(&n[off..off + 4]);
        let old = if let Some(p) = prior {
            normq(&p[off..off + 4])
        } else {
            [Q15_ONE, 0, 0, 0]
        };
        let inv = quat_conj_q15(old);
        let relative = if mode == "left" {
            quat_mul_q15(inv, cur)
        } else {
            quat_mul_q15(cur, inv)
        };
        result[off..off + 4].copy_from_slice(&relative);
    }
    result
}
fn events(r: &Trace, mode: &str) -> Vec<(usize, [i32; D], Option<usize>)> {
    (0..r.ids.len())
        .map(|i| {
            let n: [i32; D] = r.n[i].clone().try_into().unwrap();
            let prev = if i >= 1 {
                Some(r.n[i - 1].as_slice().try_into().unwrap())
            } else {
                None
            };
            let prev2 = if i >= 2 {
                Some(r.n[i - 2].as_slice().try_into().unwrap())
            } else {
                None
            };
            (i, feature(&n, prev, prev2, mode), actual_class(r.ids[i]))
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
fn train_gate(train: &[Trace], dev: &[Trace], kind: usize, mode: &str) -> EventGate {
    let mut positive = [0i64; D];
    let mut negative = [0i64; D];
    let (mut np, mut nn) = (0i64, 0i64);
    for row in train {
        for (_, n, actual) in events(row, mode) {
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
    let samples: Vec<_> = dev.iter().flat_map(|r| events(r, mode)).collect();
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
    let mut last2_n: Option<[i32; D]> = None;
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
        let trigger: [bool; 3] = if matches!(
            mode,
            "right" | "left" | "wrong_lag" | "absolute_locked" | "delta_locked"
        ) {
            let g = gates.expect("learned gates");
            let x = feature(&n, last_n.as_ref(), last2_n.as_ref(), mode);
            [g[0].fire(&x), g[1].fire(&x), g[2].fire(&x)]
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
        last2_n = last_n;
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
    prior_abs_lock_sha: String,
    prior_delta_lock_sha: String,
    right_gates: Vec<EventGate>,
    left_gates: Vec<EventGate>,
    wrong_lag_gates: Vec<EventGate>,
    train_scores: Value,
    dev_scores: Value,
    transfer_opened: bool,
}
fn subset<'a>(rows: &'a [Trace], articles: &[usize]) -> Vec<&'a Trace> {
    rows.iter()
        .filter(|r| articles.contains(&r.article))
        .collect()
}
fn evaluate(
    rows: &[&Trace],
    mode: &str,
    right: &[EventGate],
    left: &[EventGate],
    wrong: &[EventGate],
    absolute: &[EventGate],
    delta: &[EventGate],
) -> (Grade, Vec<Decision>) {
    let ds = rows
        .iter()
        .map(|&r| match mode {
            "right" => read_online(r, "right", Some(right)),
            "left" => read_online(r, "left", Some(left)),
            "wrong_lag" => read_online(r, "wrong_lag", Some(wrong)),
            "absolute_locked" => read_online(r, "absolute_locked", Some(absolute)),
            "delta_locked" => read_online(r, "delta_locked", Some(delta)),
            "symbolic" => read_online(r, "symbolic", None),
            "wrong_timing" => read_online(r, "wrong_timing", None),
            "blind" => blind(r, "blind"),
            "no_latch" => blind(r, "no_latch"),
            "original_v4_pairwise" => original(r),
            _ => panic!("unregistered mode"),
        })
        .collect::<Vec<_>>();
    (grade(&ds), ds)
}
fn prior_absolute() -> (String, Vec<EventGate>) {
    let b = include_bytes!("../../s29/evidence/DEV-LOCK.json");
    let sha = hash(b);
    assert_eq!(
        sha,
        "020519769e9a8e24220e54917d45aa3c0995586affd12ea7c6198d60ada4e1ed"
    );
    let j: Value = serde_json::from_slice(b).unwrap();
    assert_eq!(j["schema"], "ncq001s29/1");
    let g: Vec<EventGate> = serde_json::from_value(j["gates"].clone()).unwrap();
    assert_eq!(g.len(), 3);
    (sha, g)
}
fn prior_delta() -> (String, Vec<EventGate>) {
    let b = include_bytes!("../../s30/evidence/DEV-LOCK.json");
    let sha = hash(b);
    assert_eq!(
        sha,
        "803baf43e4bec1eb86d6f40da61320005d99d0f7b2464d242471fa18bbe1206a"
    );
    let j: Value = serde_json::from_slice(b).unwrap();
    assert_eq!(j["schema"], "ncq001s30/1");
    let g: Vec<EventGate> = serde_json::from_value(j["delta_gates"].clone()).unwrap();
    assert_eq!(g.len(), 3);
    (sha, g)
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
const MODES: [&str; 10] = [
    "right",
    "left",
    "wrong_lag",
    "absolute_locked",
    "delta_locked",
    "symbolic",
    "wrong_timing",
    "blind",
    "no_latch",
    "original_v4_pairwise",
];
fn main() {
    let args: Vec<_> = std::env::args().collect();
    assert_eq!(args.len(), 3, "USAGE S31 select|test OUTPUT_DIR");
    let dir = Path::new(&args[2]);
    fs::create_dir_all(dir).unwrap();
    let lock_path = dir.join("DEV-LOCK.json");
    let test_path = dir.join("TRANSFER-ONCE.jsonl");
    let rows = population();
    let (absolute_sha, absolute_gates) = prior_absolute();
    let (delta_sha, delta_gates) = prior_delta();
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
        let right_gates = (0..3)
            .map(|j| train_gate(&train, &dev, j, "right"))
            .collect::<Vec<_>>();
        let left_gates = (0..3)
            .map(|j| train_gate(&train, &dev, j, "left"))
            .collect::<Vec<_>>();
        let wrong_lag_gates = (0..3)
            .map(|j| train_gate(&train, &dev, j, "wrong_lag"))
            .collect::<Vec<_>>();
        let mut train_summary = serde_json::Map::new();
        let mut dev_summary = serde_json::Map::new();
        for mode in MODES {
            let (tr, _) = evaluate(
                &subset(&train, &[0, 1, 2, 3]),
                mode,
                &right_gates,
                &left_gates,
                &wrong_lag_gates,
                &absolute_gates,
                &delta_gates,
            );
            let (dv, _) = evaluate(
                &subset(&dev, &[4]),
                mode,
                &right_gates,
                &left_gates,
                &wrong_lag_gates,
                &absolute_gates,
                &delta_gates,
            );
            eprintln!(
                "DEV {mode} correct {}/8, reciprocal {}/4, complete {}/1; exact cue events {}",
                dv.correct, dv.reciprocal, dv.complete, dv.event_exact
            );
            train_summary.insert(mode.into(), serde_json::to_value(tr).unwrap());
            dev_summary.insert(mode.into(), serde_json::to_value(dv).unwrap());
        }
        let lock = Lock {
            schema: "ncq001s31/1".into(),
            trace_sha: TRACE_SHA.into(),
            source_sha: hash(include_bytes!("main.rs")),
            order_sha: hash(include_bytes!("../../S31-ORDER.md")),
            prior_abs_lock_sha: absolute_sha.clone(),
            prior_delta_lock_sha: delta_sha.clone(),
            right_gates,
            left_gates,
            wrong_lag_gates,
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
        assert_eq!(lock.schema, "ncq001s31/1");
        assert_eq!(lock.trace_sha, TRACE_SHA);
        assert_eq!(lock.source_sha, hash(include_bytes!("main.rs")));
        assert_eq!(lock.order_sha, hash(include_bytes!("../../S31-ORDER.md")));
        assert_eq!(lock.prior_abs_lock_sha, absolute_sha);
        assert_eq!(lock.prior_delta_lock_sha, delta_sha);
        assert_eq!(lock.right_gates.len(), 3);
        assert_eq!(lock.left_gates.len(), 3);
        assert_eq!(lock.wrong_lag_gates.len(), 3);
        assert!(!lock.transfer_opened);
        let transfer = rows.iter().filter(|r| r.article >= 5).collect::<Vec<_>>();
        assert_eq!(transfer.len(), 16);
        let mut out = serde_json::Map::new();
        for mode in MODES {
            let (g, details) = evaluate(
                &transfer,
                mode,
                &lock.right_gates,
                &lock.left_gates,
                &lock.wrong_lag_gates,
                &absolute_gates,
                &delta_gates,
            );
            out.insert(mode.into(), json!({"grade":g,"details":details}));
        }
        let receipt = json!({"schema":"ncq001s31-transfer/1",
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
    fn quaternion_identity_normalization_and_noncommutativity() {
        assert_eq!(normq(&[0, 0, 0, 0]), [Q15_ONE, 0, 0, 0]);
        assert_eq!(normq(&[5, 0, 0, 0]), [Q15_ONE, 0, 0, 0]);
        let i = [0, Q15_ONE, 0, 0];
        let j = [0, 0, Q15_ONE, 0];
        assert_ne!(quat_mul_q15(i, j), quat_mul_q15(j, i));
        let same = [0i32; D];
        let f = feature(&same, None, None, "right");
        assert_eq!(&f[0..4], &[Q15_ONE, 0, 0, 0]);
        let source = population();
        for row in source.iter().take(3) {
            for t in 1..row.n.len() {
                let cur: [i32; D] = row.n[t].clone().try_into().unwrap();
                let prev: [i32; D] = row.n[t - 1].clone().try_into().unwrap();
                let right = feature(&cur, Some(&prev), None, "right");
                let left = feature(&cur, Some(&prev), None, "left");
                for k in 0..16 {
                    let quat = &right[k * 4..k * 4 + 4];
                    let norm = quat
                        .iter()
                        .map(|&a| i64::from(a) * i64::from(a))
                        .sum::<i64>();
                    assert!(norm > 900_000_000 && norm < 1_250_000_000, "not unit-ish");
                }
                assert_eq!(right.len(), D);
                assert_eq!(left.len(), D);
            }
        }
    }
    #[test]
    fn frozen_s30_delta_exact_feature_and_prior_lock() {
        let row = &population()[0];
        let old = prior_delta();
        assert_eq!(old.1.len(), 3);
        for t in 1..row.n.len() {
            let cur: [i32; D] = row.n[t].clone().try_into().unwrap();
            let prev: [i32; D] = row.n[t - 1].clone().try_into().unwrap();
            let delta = feature(&cur, Some(&prev), None, "delta_locked");
            for d in 0..D {
                assert_eq!(i64::from(delta[d]), i64::from(cur[d]) - i64::from(prev[d]));
            }
        }
    }
    #[test]
    fn previous_absolute_gate_train_and_dev_reproduce_s29() {
        let rows = population();
        let (_, gates) = prior_absolute();
        let previous: Value =
            serde_json::from_slice(include_bytes!("../../s29/evidence/DEV-LOCK.json")).unwrap();
        let train: Vec<_> = rows.iter().filter(|r| r.article < 4).collect();
        let dev: Vec<_> = rows.iter().filter(|r| r.article == 4).collect();
        let (_, tr) = evaluate(
            &train,
            "absolute_locked",
            &gates,
            &gates,
            &gates,
            &gates,
            &gates,
        );
        let (_, dv) = evaluate(
            &dev,
            "absolute_locked",
            &gates,
            &gates,
            &gates,
            &gates,
            &gates,
        );
        assert_eq!(
            serde_json::to_value(grade(&tr)).unwrap(),
            previous["train_scores"]["learned"]
        );
        assert_eq!(
            serde_json::to_value(grade(&dv)).unwrap(),
            previous["dev_scores"]["learned"]
        );
    }
    #[test]
    fn original_native_source_margin_consistent() {
        for r in population() {
            assert_eq!(original(&r).correct, r.original_pair_correct);
        }
    }
}
