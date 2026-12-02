//! S28: train the original native reversible lifting butterfly on frozen V4 recurrent states.
//! All actor/source addresses are offline training/grade labels; original V4 model is unchanged.
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{fs, io::Write, path::Path};
use uor_r4_native_vector::{
    butterfly_kvread::{kv_score, KV_KEY_DIM},
    butterfly_rotor::LiftingButterfly,
};
const D: usize = KV_KEY_DIM;
const ARCHIVE_SHA: &str = "e435196d057944ce5c390cdfa42116f4d11c2717ecb8769d61e9cd365489cce6";
const SEEDS: [u64; 3] = [11, 23, 37];
const STEPS: [i32; 3] = [1, 8, 64];
const EPOCHS: [usize; 6] = [0, 1, 2, 4, 8, 16];
const MODES: [&str; 4] = ["actual", "read_latch", "write_latch", "both_latches"];
const ARMS: [&str; 3] = ["aligned", "exchanged", "frozen"];
fn hash(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn to64(v: &Value) -> [i32; D] {
    let x = v.as_array().unwrap();
    assert_eq!(x.len(), D);
    std::array::from_fn(|i| i32::try_from(x[i].as_i64().unwrap()).unwrap())
}
#[derive(Clone)]
struct Ex {
    article: usize,
    order: bool,
    swap: bool,
    side: usize,
    final_q: [i32; D],
    actor_q: [i32; D],
    writer: [[i32; D]; 2],
    actor_writer: [[i32; D]; 2],
}
fn archive() -> &'static [u8] {
    include_bytes!("../../s26/evidence/native56.jsonl")
}
fn data() -> Vec<Ex> {
    let b = archive();
    assert_eq!(hash(b), ARCHIVE_SHA);
    let a: Vec<Ex> = b
        .split(|&x| x == b'\n')
        .filter(|x| !x.is_empty())
        .map(|line| {
            let v: Value = serde_json::from_slice(line).unwrap();
            assert_eq!(v["source_key_lag_parity"], true);
            assert_eq!(v["native_score_top8_sparsemax_parity"], true);
            assert_eq!(v["same_final_subtoken"], true);
            let w = &v["writers"];
            assert_eq!(w.as_array().unwrap().len(), 2);
            Ex {
                article: v["article"].as_u64().unwrap() as usize,
                order: v["reversed"].as_bool().unwrap(),
                swap: v["swapped_assignment"].as_bool().unwrap(),
                side: v["side"].as_u64().unwrap() as usize,
                final_q: to64(&v["question_assistant_end"]["n"]),
                actor_q: to64(&v["question_after_actor"]["n"]),
                writer: [to64(&w[0]["writer"]["n"]), to64(&w[1]["writer"]["n"])],
                actor_writer: [
                    to64(&w[0]["source_actor_end"]["n"]),
                    to64(&w[1]["source_actor_end"]["n"]),
                ],
            }
        })
        .collect();
    assert_eq!(a.len(), 56);
    for article in 0..7 {
        for order in [false, true] {
            for swap in [false, true] {
                let same: Vec<_> = a
                    .iter()
                    .filter(|r| r.article == article && r.order == order && r.swap == swap)
                    .collect();
                assert_eq!(same.len(), 2);
                assert_eq!((same[0].side, same[1].side), (0, 1));
                assert_eq!(same[0].writer, same[1].writer);
                assert_eq!(same[0].actor_writer, same[1].actor_writer);
            }
        }
    }
    a
}
fn q<'a>(e: &'a Ex, mode: &str) -> &'a [i32; D] {
    match mode {
        "actual" | "write_latch" => &e.final_q,
        "read_latch" | "both_latches" => &e.actor_q,
        _ => panic!("bad mode"),
    }
}
fn w<'a>(e: &'a Ex, mode: &str) -> &'a [[i32; D]; 2] {
    match mode {
        "actual" | "read_latch" => &e.writer,
        "write_latch" | "both_latches" => &e.actor_writer,
        _ => panic!("bad mode"),
    }
}
fn identity() -> LiftingButterfly {
    LiftingButterfly::new_identity(D).unwrap()
}
fn transformed(e: &Ex, t: &LiftingButterfly, mode: &str) -> [i32; D] {
    let mut x = *q(e, mode);
    t.forward_inplace(&mut x).unwrap();
    x
}
fn margin(e: &Ex, t: &LiftingButterfly, mode: &str) -> i64 {
    let x = transformed(e, t, mode);
    let z = w(e, mode);
    i64::from(kv_score(&x, &z[e.side])) - i64::from(kv_score(&x, &z[1 - e.side]))
}
#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
struct Grade {
    articles: usize,
    conditions: usize,
    questions: usize,
    articles_complete: usize,
    reciprocal: usize,
    individual: usize,
    minimum: i64,
    mean: f64,
}
fn grade<'a>(rows: impl IntoIterator<Item = &'a Ex>, t: &LiftingButterfly, mode: &str) -> Grade {
    let mut v: Vec<_> = rows.into_iter().collect();
    v.sort_by_key(|e| (e.article, e.order, e.swap, e.side));
    assert_eq!(v.len() % 8, 0);
    let (mut articles_complete, mut reciprocal, mut individual) = (0, 0, 0);
    let mut minimum = i64::MAX;
    let mut sum = 0i64;
    for group in v.chunks_exact(8) {
        let mut full = true;
        for pair in group.chunks_exact(2) {
            assert_eq!([pair[0].side, pair[1].side], [0, 1]);
            let a = margin(pair[0], t, mode);
            let b = margin(pair[1], t, mode);
            individual += usize::from(a > 0) + usize::from(b > 0);
            minimum = minimum.min(a).min(b);
            sum = sum.saturating_add(a).saturating_add(b);
            let yes = a > 0 && b > 0;
            reciprocal += usize::from(yes);
            full &= yes;
        }
        articles_complete += usize::from(full);
    }
    Grade {
        articles: v.len() / 8,
        conditions: v.len() / 2,
        questions: v.len(),
        articles_complete,
        reciprocal,
        individual,
        minimum,
        mean: sum as f64 / v.len() as f64,
    }
}
fn mix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9e3779b97f4a7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
    x ^ (x >> 31)
}
fn train_one(e: &Ex, t: &mut LiftingButterfly, mode: &str, step: i32, exchanged: bool) {
    let m = margin(e, t, mode);
    if (if exchanged { -m } else { m }) >= 1024 {
        return;
    }
    let z = w(e, mode);
    let gold = if exchanged { 1 - e.side } else { e.side };
    let rival = 1 - gold;
    let mut dx: Vec<i32> = (0..D)
        .map(|i| {
            ((i64::from(z[rival][i]) - i64::from(z[gold][i])) / 64)
                .clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
        })
        .collect();
    let mut out = transformed(e, t, mode).to_vec();
    let mut gradients = vec![0i64; t.shears.len()];
    t.backward_inplace(&mut out, &mut dx, &mut gradients)
        .unwrap();
    assert_eq!(
        &out[..],
        &q(e, mode)[..],
        "native butterfly must invert exactly"
    );
    for (angle, grad) in t.shears.iter_mut().zip(gradients) {
        let delta = if grad > 0 {
            -step
        } else if grad < 0 {
            step
        } else {
            0
        };
        *angle = (i32::from(*angle) + delta).clamp(-8192, 8192) as i16;
    }
}
fn train<'a>(
    rows: impl IntoIterator<Item = &'a Ex>,
    mode: &str,
    seed: u64,
    step: i32,
    epochs: usize,
    exchanged: bool,
) -> LiftingButterfly {
    let v: Vec<_> = rows.into_iter().collect();
    assert_eq!(v.len(), 32);
    let mut t = identity();
    for epoch in 1..=epochs {
        let mut order: Vec<usize> = (0..v.len()).collect();
        let mut rng = seed ^ (epoch as u64).wrapping_mul(0x9e3779b97f4a7c15);
        for j in (1..order.len()).rev() {
            rng = mix(rng);
            order.swap(j, rng as usize % (j + 1));
        }
        for j in order {
            train_one(v[j], &mut t, mode, step, exchanged);
        }
        for a in &mut t.shears {
            if *a < 0 {
                *a += 1
            } else if *a > 0 {
                *a -= 1
            }
        }
    }
    t
}
fn shear_hash(s: &[i16]) -> String {
    let mut b = Vec::with_capacity(s.len() * 2);
    for &x in s {
        b.extend_from_slice(&x.to_le_bytes())
    }
    hash(&b)
}
fn shear_l1(s: &[i16]) -> i64 {
    s.iter().map(|&x| i64::from(x.unsigned_abs())).sum()
}
#[derive(Clone, Serialize, Deserialize)]
struct Select {
    mode: String,
    arm: String,
    seed: u64,
    step: i32,
    epoch: usize,
    shears: Vec<i16>,
    shears_sha: String,
    train: Grade,
    dev: Grade,
}
fn better(a: &Select, b: &Select) -> bool {
    for (x, y) in [
        (a.dev.articles_complete, b.dev.articles_complete),
        (a.dev.reciprocal, b.dev.reciprocal),
        (a.dev.individual, b.dev.individual),
    ] {
        if x != y {
            return x > y;
        }
    }
    if a.dev.minimum != b.dev.minimum {
        return a.dev.minimum > b.dev.minimum;
    }
    let la = shear_l1(&a.shears);
    let lb = shear_l1(&b.shears);
    if la != lb {
        return la < lb;
    }
    if a.epoch != b.epoch {
        return a.epoch < b.epoch;
    }
    if a.step != b.step {
        return a.step < b.step;
    }
    a.seed < b.seed
}
fn select(rows: &[Ex], mode: &str, arm: &str) -> Select {
    let train_rows: Vec<_> = rows.iter().filter(|r| r.article < 4).collect();
    let dev_rows: Vec<_> = rows.iter().filter(|r| r.article == 4).collect();
    assert_eq!((train_rows.len(), dev_rows.len()), (32, 8));
    let mut best = None;
    for seed in SEEDS {
        for step in STEPS {
            for epoch in EPOCHS {
                let t = if arm == "frozen" {
                    identity()
                } else {
                    train(
                        train_rows.iter().copied(),
                        mode,
                        seed,
                        step,
                        epoch,
                        arm == "exchanged",
                    )
                };
                let s = Select {
                    mode: mode.into(),
                    arm: arm.into(),
                    seed,
                    step,
                    epoch,
                    shears: t.shears.clone(),
                    shears_sha: shear_hash(&t.shears),
                    train: grade(train_rows.iter().copied(), &t, mode),
                    dev: grade(dev_rows.iter().copied(), &t, mode),
                };
                if best.as_ref().is_none_or(|b| better(&s, b)) {
                    best = Some(s)
                }
            }
        }
    }
    best.unwrap()
}
fn create(path: &Path, b: &[u8]) {
    let mut f = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .unwrap();
    f.write_all(b).unwrap();
    f.flush().unwrap();
}
fn main() {
    let args: Vec<String> = std::env::args().collect();
    assert_eq!(args.len(), 3, "S28 select|test SCRATCH_DIR");
    let dir = Path::new(&args[2]);
    fs::create_dir_all(dir).unwrap();
    let lock = dir.join("S28-DEV-LOCK.json");
    let opened = dir.join("S28-TRANSFER-ONCE.jsonl");
    let rows = data();
    if args[1] == "select" {
        assert!(!lock.exists() && !opened.exists(), "no refit after locking");
        let mut s = Vec::new();
        for mode in MODES {
            for arm in ARMS {
                let best = select(&rows, mode, arm);
                eprintln!(
                    "DEV {mode}/{arm} complete {}/1, reciprocal {}/4, individual {}/8, epoch {}",
                    best.dev.articles_complete,
                    best.dev.reciprocal,
                    best.dev.individual,
                    best.epoch
                );
                s.push(best);
            }
        }
        let receipt = json!({"schema":"ncq001s28/1","archive_sha":ARCHIVE_SHA,
   "code_sha":hash(include_bytes!("main.rs")),"order_sha":hash(include_bytes!("../../S28-ORDER.md")),
   "transfer_opened":false,"selected":s});
        create(&lock, format!("{}\n", receipt).as_bytes());
        println!(
            "{}",
            json!({"event":"DEV_LOCKED","selection_count":12,"sha":hash(&fs::read(lock).unwrap())})
        );
    } else if args[1] == "test" {
        assert!(
            lock.exists() && !opened.exists(),
            "requires locked parameters, one opening"
        );
        let bytes = fs::read(&lock).unwrap();
        let receipt: Value = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(receipt["schema"], "ncq001s28/1");
        assert_eq!(receipt["archive_sha"], ARCHIVE_SHA);
        assert_eq!(receipt["code_sha"], hash(include_bytes!("main.rs")));
        assert_eq!(
            receipt["order_sha"],
            hash(include_bytes!("../../S28-ORDER.md"))
        );
        assert_eq!(receipt["transfer_opened"], false);
        let test_rows: Vec<_> = rows.iter().filter(|e| e.article >= 5).collect();
        assert_eq!(test_rows.len(), 16);
        let mut out = Vec::new();
        for v in receipt["selected"].as_array().unwrap() {
            let s: Select = serde_json::from_value(v.clone()).unwrap();
            assert_eq!(s.shears_sha, shear_hash(&s.shears));
            let mut t = identity();
            t.shears.copy_from_slice(&s.shears);
            out.push(
                json!({"mode":s.mode,"arm":s.arm,"seed":s.seed,"step":s.step,
    "epoch":s.epoch,"shears_sha":s.shears_sha,"train":s.train,
    "dev":s.dev,"posthoc_transfer":grade(test_rows.iter().copied(),&t,&s.mode)}),
            );
        }
        let receipt = json!({"schema":"ncq001s28transfer/1","lock_sha":hash(&bytes),
   "posthoc_already_exposed":true,"original_S21_TEST_unopened":true,"results":out});
        create(&opened, format!("{}\n", receipt).as_bytes());
        println!(
            "{}",
            json!({"event":"TRANSFER_OPENED_ONCE","sha":hash(&fs::read(opened).unwrap())})
        );
    } else {
        panic!("unregistered stage")
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_identity_exact_inverse() {
        let rows = data();
        let t = identity();
        for e in rows.iter().take(16) {
            for mode in MODES {
                let out = transformed(e, &t, mode);
                assert_eq!(&out[..], &q(e, mode)[..]);
                assert_eq!(margin(e, &t, mode), margin(e, &identity(), mode));
            }
        }
    }
    #[test]
    fn original_actor_pair_symmetry() {
        let rows = data();
        for a in 0..7 {
            assert_eq!(rows.iter().filter(|r| r.article == a).count(), 8)
        }
        for mode in MODES {
            let e = &rows[0];
            let mut b = e.clone();
            b.side = 1 - e.side;
            assert_eq!(margin(e, &identity(), mode), -margin(&b, &identity(), mode));
        }
    }
}
