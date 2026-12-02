//! S27 registered integer diagonal transport-metric falsifier.
//! Original V4 native state archive, already exposed, never altered.
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{fs, io::Write, path::Path};
const D: usize = 64;
const TRAIN: usize = 4;
const DEV: usize = 1;
const ARTICLES: usize = 7;
const SEEDS: [u64; 3] = [11, 23, 37];
const STEPS: [i32; 3] = [1, 4, 16];
const EPOCHS: [usize; 7] = [0, 1, 2, 4, 8, 16, 32];
const ARCHIVE_SHA: &str = "e435196d057944ce5c390cdfa42116f4d11c2717ecb8769d61e9cd365489cce6";
const IDENTITY: i32 = 256;
const GAMMA: i64 = 1024;
#[derive(Clone)]
struct Example {
    article: usize,
    order: bool,
    assignment: bool,
    side: usize,
    native_q: [i32; D],
    writer: [[i32; D]; 2],
    actor_writer: [[i32; D]; 2],
}
fn digest(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn to64(value: &Value) -> [i32; D] {
    let a = value.as_array().expect("vector array");
    assert_eq!(a.len(), D);
    std::array::from_fn(|i| i32::try_from(a[i].as_i64().unwrap()).unwrap())
}
fn parse_row(v: &Value) -> Example {
    let w = &v["writers"];
    assert_eq!(w.as_array().unwrap().len(), 2);
    assert_eq!(v["same_final_subtoken"], true);
    assert_eq!(v["split"], "train_exposed_counterfactual");
    assert_eq!(v["native_score_top8_sparsemax_parity"], true);
    assert_eq!(v["source_key_lag_parity"], true);
    Example {
        article: v["article"].as_u64().unwrap() as usize,
        order: v["reversed"].as_bool().unwrap(),
        assignment: v["swapped_assignment"].as_bool().unwrap(),
        side: v["side"].as_u64().unwrap() as usize,
        native_q: to64(&v["question_assistant_end"]["n"]),
        writer: [to64(&w[0]["writer"]["n"]), to64(&w[1]["writer"]["n"])],
        actor_writer: [
            to64(&w[0]["source_actor_end"]["n"]),
            to64(&w[1]["source_actor_end"]["n"]),
        ],
    }
}
fn parse_archive(bytes: &[u8]) -> Vec<Example> {
    assert_eq!(digest(bytes), ARCHIVE_SHA);
    let out: Vec<Example> = bytes
        .split(|&b| b == b'\n')
        .filter(|r| !r.is_empty())
        .map(|row| parse_row(&serde_json::from_slice::<Value>(row).unwrap()))
        .collect();
    assert_eq!(out.len(), 56);
    for a in 0..ARTICLES {
        for ord in [false, true] {
            for swap in [false, true] {
                let z: Vec<_> = out
                    .iter()
                    .filter(|r| r.article == a && r.order == ord && r.assignment == swap)
                    .collect();
                assert_eq!(z.len(), 2);
                assert_eq!((z[0].side, z[1].side), (0, 1));
                assert_eq!(z[0].writer, z[1].writer);
                assert_eq!(z[0].actor_writer, z[1].actor_writer);
            }
        }
    }
    out
}
fn features(e: &Example, mode: &str) -> [i64; D] {
    let q = &e.native_q;
    let writers = if mode == "writer" {
        &e.writer
    } else {
        assert_eq!(mode, "actor_oracle");
        &e.actor_writer
    };
    let other = 1 - e.side;
    std::array::from_fn(|i| {
        (i64::from(q[i]) * (i64::from(writers[e.side][i]) - i64::from(writers[other][i])))
            / (1 << 15)
    })
}
fn score(f: &[i64; D], g: &[i32; D]) -> i64 {
    let mut sum = 0i64;
    for i in 0..D {
        sum = sum.saturating_add(f[i].saturating_mul(i64::from(g[i])));
    }
    sum >> 8
}
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Grade {
    articles: usize,
    conditions: usize,
    questions: usize,
    article_pass: usize,
    reciprocal: usize,
    correct: usize,
    min_margin: i64,
    mean_margin: f64,
}
fn grade<'a>(rows: impl IntoIterator<Item = &'a Example>, g: &[i32; D], mode: &str) -> Grade {
    let mut a: Vec<_> = rows.into_iter().collect();
    a.sort_by_key(|r| (r.article, r.order, r.assignment, r.side));
    assert_eq!(a.len() % 8, 0);
    let mut passed = 0;
    let mut rec = 0;
    let mut singles = 0;
    let mut min_m = i64::MAX;
    let mut total = 0i64;
    for group in a.chunks_exact(8) {
        let mut good = true;
        for condition in group.chunks_exact(2) {
            assert_eq!(condition[0].side, 0);
            assert_eq!(condition[1].side, 1);
            for &row in condition {
                let m = score(&features(row, mode), g);
                singles += usize::from(m > 0);
                min_m = min_m.min(m);
                total = total.saturating_add(m);
            }
            let pair = condition.iter().all(|r| score(&features(r, mode), g) > 0);
            rec += usize::from(pair);
            good &= pair;
        }
        passed += usize::from(good);
    }
    Grade {
        articles: a.len() / 8,
        conditions: a.len() / 2,
        questions: a.len(),
        article_pass: passed,
        reciprocal: rec,
        correct: singles,
        min_margin: min_m,
        mean_margin: total as f64 / a.len() as f64,
    }
}
fn train<'a>(
    rows: impl IntoIterator<Item = &'a Example>,
    g: &mut [i32; D],
    mode: &str,
    seed: u64,
    step: i32,
    epochs: usize,
    exchanged: bool,
) {
    let training: Vec<_> = rows.into_iter().collect();
    assert_eq!(training.len(), 32);
    for epoch in 1..=epochs {
        let mut indices: Vec<usize> = (0..training.len()).collect();
        let mut state = seed ^ ((epoch as u64).wrapping_mul(0x9e3779b97f4a7c15));
        for j in (1..indices.len()).rev() {
            state = mix(state);
            indices.swap(j, state as usize % (j + 1));
        }
        for j in indices {
            let f = features(training[j], mode);
            let direction = if exchanged { -1 } else { 1 };
            let m = score(&f, g) * direction;
            if m >= GAMMA {
                continue;
            }
            for d in 0..D {
                let z = f[d] * direction;
                let incr = if z > 0 {
                    step
                } else if z < 0 {
                    -step
                } else {
                    0
                };
                g[d] = (g[d] + incr).clamp(-1024, 1024);
            }
        }
        for x in g.iter_mut() {
            if *x < IDENTITY {
                *x += 1;
            } else if *x > IDENTITY {
                *x -= 1;
            }
        }
    }
}
fn mix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9e3779b97f4a7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
    x ^ (x >> 31)
}
fn l1(g: &[i32]) -> i64 {
    g.iter().map(|&x| i64::from((x - IDENTITY).abs())).sum()
}
#[derive(Clone, Serialize, Deserialize)]
struct Selection {
    mode: String,
    arm: String,
    seed: u64,
    step: i32,
    epoch: usize,
    weights: Vec<i32>,
    dev: Grade,
    train: Grade,
    weights_sha: String,
}
fn weights_sha(g: &[i32]) -> String {
    let mut b = Vec::with_capacity(4 * D);
    for x in g {
        b.extend_from_slice(&x.to_le_bytes());
    }
    digest(&b)
}
fn better(candidate: &Selection, best: &Selection) -> bool {
    let a = &candidate.dev;
    let b = &best.dev;
    if a.article_pass != b.article_pass {
        return a.article_pass > b.article_pass;
    }
    if a.reciprocal != b.reciprocal {
        return a.reciprocal > b.reciprocal;
    }
    if a.correct != b.correct {
        return a.correct > b.correct;
    }
    if a.min_margin != b.min_margin {
        return a.min_margin > b.min_margin;
    }
    if l1(&candidate.weights) != l1(&best.weights) {
        return l1(&candidate.weights) < l1(&best.weights);
    }
    if candidate.epoch != best.epoch {
        return candidate.epoch < best.epoch;
    }
    if candidate.step != best.step {
        return candidate.step < best.step;
    }
    candidate.seed < best.seed
}
fn select(rows: &[Example], mode: &str, arm: &str) -> Selection {
    let trainrows: Vec<_> = rows.iter().filter(|r| r.article < TRAIN).collect();
    let devrows: Vec<_> = rows
        .iter()
        .filter(|r| r.article >= TRAIN && r.article < TRAIN + DEV)
        .collect();
    assert_eq!((trainrows.len(), devrows.len()), (32, 8));
    let mut best = None;
    for seed in SEEDS {
        for step in STEPS {
            for epoch in EPOCHS {
                let mut g = [IDENTITY; D];
                if arm != "frozen" {
                    train(
                        trainrows.iter().copied(),
                        &mut g,
                        mode,
                        seed,
                        step,
                        epoch,
                        arm == "exchanged",
                    );
                }
                let candidate = Selection {
                    mode: mode.to_string(),
                    arm: arm.to_string(),
                    seed,
                    step,
                    epoch,
                    train: grade(trainrows.iter().copied(), &g, mode),
                    dev: grade(devrows.iter().copied(), &g, mode),
                    weights_sha: weights_sha(&g),
                    weights: g.to_vec(),
                };
                if best.as_ref().is_none_or(|b| better(&candidate, b)) {
                    best = Some(candidate)
                }
            }
        }
    }
    best.unwrap()
}
fn source() -> &'static [u8] {
    include_bytes!("../../s26/evidence/native56.jsonl")
}
fn write_new(p: &Path, data: &[u8]) {
    let mut f = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(p)
        .unwrap();
    f.write_all(data).unwrap();
    f.flush().unwrap();
}
fn main() {
    let args: Vec<String> = std::env::args().collect();
    assert_eq!(args.len(), 3, "USAGE S27 select|test SCRATCH_DIR");
    let mode = &args[1];
    let scratch = Path::new(&args[2]);
    fs::create_dir_all(scratch).unwrap();
    let lock = scratch.join("SELECTION-LOCK.json");
    let testpath = scratch.join("TEST-OPENED.jsonl");
    // Parse source once for integrity, but isolate the scored examples by split.
    // All S26 bytes were already published before S27 registration; only the
    // registered TRAIN/DEV population influences selection and optimizer state.
    let rows = parse_archive(source());
    if mode == "select" {
        assert!(
            !scratch.join("TEST-OPENED.jsonl").exists(),
            "S27 TEST is open; refit prohibited"
        );
        assert!(!lock.exists(), "existing S27 selection lock; no refit");
        let mut selections = Vec::new();
        for mode in ["writer", "actor_oracle"] {
            for arm in ["aligned", "exchanged", "frozen"] {
                let result = select(&rows, mode, arm);
                eprintln!(
                    "DEV {mode}/{arm}: reciprocal {}/4, article {}/1, correct {}/8, epoch {}",
                    result.dev.reciprocal,
                    result.dev.article_pass,
                    result.dev.correct,
                    result.epoch
                );
                selections.push(result);
            }
        }
        let receipt = json!({
         "schema":"ncq001s27/1","archive_sha":ARCHIVE_SHA,
         "source_code_sha":digest(include_bytes!("main.rs")),
         "registered_order_sha":digest(include_bytes!("../../S27-ORDER.md")),
         "method_sha":digest(include_bytes!("../../S27-METHOD-LOCK.md")),
         "test_opened":false,"selections":selections
        });
        write_new(&lock, format!("{}\n", receipt).as_bytes());
        println!(
            "{}",
            json!({"event":"locked","receipt_sha":digest(&fs::read(lock).unwrap()),"selection_count":6})
        );
    } else if mode == "test" {
        assert!(lock.exists(), "selection MUST be locked before TEST");
        assert!(
            !testpath.exists(),
            "TEST has already been opened exactly once"
        );
        let locked_bytes = fs::read(&lock).unwrap();
        let locked: Value = serde_json::from_slice(&locked_bytes).unwrap();
        assert_eq!(locked["schema"], "ncq001s27/1");
        assert_eq!(locked["archive_sha"], ARCHIVE_SHA);
        assert_eq!(locked["source_code_sha"], digest(include_bytes!("main.rs")));
        assert_eq!(
            locked["registered_order_sha"],
            digest(include_bytes!("../../S27-ORDER.md"))
        );
        assert_eq!(
            locked["method_sha"],
            digest(include_bytes!("../../S27-METHOD-LOCK.md"))
        );
        assert_eq!(locked["test_opened"], false);
        let mut rec = Vec::new();
        for s in locked["selections"].as_array().unwrap() {
            let sel: Selection = serde_json::from_value(s.clone()).unwrap();
            assert_eq!(
                sel.weights_sha,
                weights_sha(sel.weights.as_slice().try_into().unwrap())
            );
            let testrows: Vec<_> = rows.iter().filter(|r| r.article >= TRAIN + DEV).collect();
            assert_eq!(testrows.len(), 16);
            rec.push(json!({"mode":sel.mode,"arm":sel.arm,"seed":sel.seed,
    "step":sel.step,"epoch":sel.epoch,"weights_sha":sel.weights_sha,
    "test":grade(testrows.into_iter(),sel.weights.as_slice().try_into().unwrap(),&sel.mode),
    "dev":sel.dev,"train":sel.train}));
        }
        let result = json!({"schema":"ncq001s27test/1","locked_sha":digest(&locked_bytes),"results":rec,
   "posthoc_test":true,"original_S21_test_opened":false});
        write_new(&testpath, format!("{}\n", result).as_bytes());
        println!(
            "{}",
            json!({"event":"test_opened_once","test_sha":digest(&fs::read(testpath).unwrap()),"result_count":6})
        );
    } else {
        panic!("unexpected mode")
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn features_are_integer_and_source_is_pinned() {
        let r = parse_archive(source());
        assert_eq!(r.len(), 56);
        let f = features(&r[0], "writer");
        assert!(f.iter().any(|x| *x != 0));
        assert_eq!(weights_sha(&[IDENTITY; D]).len(), 64);
    }
    #[test]
    fn labels_symmetry() {
        let r = parse_archive(source());
        let e = &r[0];
        let f = features(e, "writer");
        let other = Example {
            side: 1 - e.side,
            ..e.clone()
        };
        let f2 = features(&other, "writer");
        for i in 0..D {
            assert_eq!(f[i], -f2[i]);
        }
    }
}
