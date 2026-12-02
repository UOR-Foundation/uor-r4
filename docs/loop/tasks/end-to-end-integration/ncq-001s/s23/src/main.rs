//! S23: constructive integer signed-permutation binding capacity.
//! This is a known-key oracle control, NOT a learned language mechanism.
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::io::{self, Write};

const D: usize = 64;
const N_CODES: usize = 64;
const LOADS: [usize; 5] = [1, 2, 4, 8, 16];
const SEEDS: [u64; 5] = [11, 23, 37, 41, 73];
const TRIALS: usize = 256;
const ACTORS: usize = 128;
const CODE_SALT: u64 = 0xC0DE_FAC7_2026_1202;
const PERM_SALT: u64 = 0xB1AD_5EED_2026_1202;
fn mix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9e3779b97f4a7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
    x ^ (x >> 31)
}
#[derive(Clone, Debug, PartialEq, Eq)]
struct Transform {
    to: [usize; D],
    sign: [i8; D],
}
fn actor_key(a: usize) -> Transform {
    let mut to = std::array::from_fn(|i| i);
    let mut s = PERM_SALT ^ (a as u64).wrapping_mul(0xA0761D6478BD642F);
    for i in (1..D).rev() {
        s = mix(s);
        to.swap(i, (s as usize) % (i + 1));
    }
    let sign = std::array::from_fn(|j| {
        s = mix(s ^ (j as u64));
        if s & 1 == 0 {
            1
        } else {
            -1
        }
    });
    Transform { to, sign }
}
fn bind(k: &Transform, v: &[i32; D]) -> [i32; D] {
    let mut out = [0; D];
    for j in 0..D {
        out[k.to[j]] = i32::from(k.sign[j]) * v[j];
    }
    out
}
fn unbind(k: &Transform, y: &[i32; D]) -> [i32; D] {
    std::array::from_fn(|j| i32::from(k.sign[j]) * y[k.to[j]])
}
fn value_code(seed: u64, id: usize) -> [i32; D] {
    let mut s = mix(CODE_SALT ^ seed ^ (id as u64).wrapping_mul(0x9e3779b97f4a7c15));
    let mut v = [0; D];
    for (j, x) in v.iter_mut().enumerate() {
        s = mix(s ^ (j as u64));
        *x = if s & 1 == 0 { 1 } else { -1 };
    }
    v
}
fn dot(a: &[i32; D], b: &[i32; D]) -> i64 {
    a.iter()
        .zip(b)
        .map(|(&x, &y)| i64::from(x) * i64::from(y))
        .sum()
}
fn score(y: &[i32; D], v: &[[i32; D]; N_CODES]) -> (usize, i64) {
    let mut best = (0usize, i64::MIN);
    let mut other = i64::MIN;
    for (j, c) in v.iter().enumerate() {
        let z = dot(y, c);
        if z > best.1 {
            other = best.1;
            best = (j, z)
        } else if z > other {
            other = z
        }
    }
    (best.0, best.1 - other)
}
fn decode(k: &Transform, mem: &[i32; D], values: &[[i32; D]; N_CODES]) -> (usize, i64) {
    let y = unbind(k, mem);
    score(&y, values)
}
fn hash_data(x: &[i32; D]) -> String {
    let mut h = Sha256::new();
    for v in x {
        h.update(v.to_le_bytes());
    }
    format!("{:x}", h.finalize())
}
fn family(seed: u64) -> ([Transform; ACTORS], [[i32; D]; N_CODES]) {
    let keys = std::array::from_fn(actor_key);
    let codes = std::array::from_fn(|id| value_code(seed, id));
    (keys, codes)
}
fn sample(
    seed: u64,
    n: usize,
    trial: usize,
    keys: &[Transform; ACTORS],
    values: &[[i32; D]; N_CODES],
) -> Receipt {
    let mut s = mix(seed ^ ((n as u64) << 32) ^ trial as u64);
    let mut aa: Vec<usize> = (0..ACTORS).collect();
    let mut vv: Vec<usize> = (0..N_CODES).collect();
    for i in (1..ACTORS).rev() {
        s = mix(s);
        aa.swap(i, (s as usize) % (i + 1));
    }
    for i in (1..N_CODES).rev() {
        s = mix(s);
        vv.swap(i, (s as usize) % (i + 1));
    }
    let (actors, vals) = (&aa[..n], &vv[..n]);
    let mut mem = [0; D];
    for (&a, &v) in actors.iter().zip(vals) {
        let z = bind(&keys[a], &values[v]);
        for j in 0..D {
            mem[j] += z[j];
        }
    }
    let mut rev = [0; D];
    for (&a, &v) in actors.iter().zip(vals).rev() {
        let z = bind(&keys[a], &values[v]);
        for j in 0..D {
            rev[j] += z[j];
        }
    }
    assert_eq!(mem, rev, "source order invariance");
    let mut correct = 0;
    let mut swapped_correct = 0;
    let mut blind_correct = 0;
    let mut margins = Vec::with_capacity(n);
    let mut seen = std::collections::HashSet::new();
    for (&a, &v) in actors.iter().zip(vals) {
        assert!(seen.insert(a));
        let (prediction, margin) = decode(&keys[a], &mem, values);
        correct += usize::from(prediction == v);
        margins.push(margin);
        let blind = decode(&keys[0], &mem, values).0;
        blind_correct += usize::from(blind == v);
        let wrong = actors[(actors.iter().position(|x| *x == a).unwrap() + 1) % n];
        // At n=1 no alternate actor is defined, so deliberately use another actor outside the memory.
        let wrong = if n == 1 { (a + 1) % ACTORS } else { wrong };
        swapped_correct += usize::from(decode(&keys[wrong], &mem, values).0 == v);
    }
    assert!(correct <= n);
    let memory_digest = hash_data(&mem);
    Receipt {
        seed,
        load: n,
        trial,
        correct,
        blind_correct,
        swapped_correct,
        all_correct: correct == n,
        all_order_equal: true,
        min_margin: *margins.iter().min().unwrap(),
        memory_digest,
        actor_ids: actors.to_vec(),
        value_ids: vals.to_vec(),
    }
}
#[derive(Serialize)]
struct Receipt {
    seed: u64,
    load: usize,
    trial: usize,
    correct: usize,
    blind_correct: usize,
    swapped_correct: usize,
    all_correct: bool,
    all_order_equal: bool,
    min_margin: i64,
    memory_digest: String,
    actor_ids: Vec<usize>,
    value_ids: Vec<usize>,
}
fn validate(keys: &[Transform; ACTORS], values: &[[i32; D]; N_CODES]) {
    for (a, k) in keys.iter().enumerate() {
        let mut seen = [false; D];
        for &t in &k.to {
            assert!(!seen[t]);
            seen[t] = true;
        }
        assert!(k.sign.iter().all(|&s| s == 1 || s == -1));
        for (id, v) in values.iter().enumerate() {
            let z = bind(k, v);
            assert_eq!(unbind(k, &z), *v, "inverse a={a} v={id}");
        }
    }
    for (i, a) in values.iter().enumerate() {
        for (j, b) in values.iter().enumerate().skip(i + 1) {
            assert_ne!(a, b, "code collision {i}/{j}");
        }
    }
}
fn main() {
    let out = io::stdout();
    let mut out = io::BufWriter::new(out.lock());
    let mut receipts = 0;
    for &seed in &SEEDS {
        let (keys, values) = family(seed);
        validate(&keys, &values);
        for &n in &LOADS {
            for trial in 0..TRIALS {
                let z = sample(seed, n, trial, &keys, &values);
                writeln!(out, "{}", serde_json::to_string(&z).unwrap()).unwrap();
                receipts += 1;
            }
        }
    }
    out.flush().unwrap();
    eprintln!("S23 complete {receipts} integer trials");
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_binding_inverse() {
        let (k, v) = family(11);
        validate(&k, &v);
    }
    #[test]
    fn commutative_source_order() {
        let (k, v) = family(23);
        for n in [1, 2, 4, 8, 16] {
            for trial in 0..20 {
                assert!(sample(23, n, trial, &k, &v).all_order_equal);
            }
        }
    }
    #[test]
    fn one_fact_always_exact() {
        for seed in SEEDS {
            let (k, v) = family(seed);
            for trial in 0..TRIALS {
                assert!(sample(seed, 1, trial, &k, &v).all_correct);
            }
        }
    }
}
