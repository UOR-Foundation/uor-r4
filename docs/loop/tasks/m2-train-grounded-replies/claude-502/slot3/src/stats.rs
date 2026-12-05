//! Wilson bounds and exact McNemar (copied from claude-496/slot1 stats.rs). Integer only (bignum tails).
use serde_json::{json, Value};

fn isqrt(n: u128) -> u128 {
    if n == 0 {
        return 0;
    }
    let mut x = n;
    let mut y = (x + 1) / 2;
    while y < x {
        x = y;
        y = (x + n / x) / 2;
    }
    x
}
pub fn wilson(k: u64, n: u64) -> (i64, i64) {
    if n == 0 {
        return (0, 10000);
    }
    let (k, n) = (k as u128, n as u128);
    let z2: u128 = 38416;
    let v = z2 + 4 * k * (n - k) * 10000 / n;
    let s = isqrt(v * 10000);
    let zs = 19600 * s;
    let mid = (2 * k * 10000 + z2) * 10000;
    let den = 2 * (n * 10000 + z2);
    let lo = if mid > zs { (mid - zs) / den } else { 0 };
    let hi = ((mid + zs) / den).min(10000);
    (lo as i64, hi as i64)
}
pub fn bin(k: u64, n: u64) -> Value {
    let (lo, hi) = wilson(k, n);
    json!({"k": k, "n": n, "point_bp": if n > 0 { k * 10000 / n } else { 0 }, "lo_bp": lo, "hi_bp": hi})
}

// ---- tiny bignum (little-endian u32 limbs) ----
type Big = Vec<u32>;
fn trim(a: &mut Big) {
    while a.len() > 1 && *a.last().unwrap() == 0 {
        a.pop();
    }
}
fn mul_small(a: &Big, m: u32) -> Big {
    let mut c = 0u64;
    let mut r: Big = a
        .iter()
        .map(|&x| {
            let t = x as u64 * m as u64 + c;
            c = t >> 32;
            t as u32
        })
        .collect();
    if c > 0 {
        r.push(c as u32);
    }
    trim(&mut r);
    r
}
fn div_small(a: &Big, d: u32) -> Big {
    let mut rem = 0u64;
    let mut r = vec![0u32; a.len()];
    for i in (0..a.len()).rev() {
        let t = (rem << 32) | a[i] as u64;
        r[i] = (t / d as u64) as u32;
        rem = t % d as u64;
    }
    trim(&mut r);
    r
}
fn add(a: &Big, b: &Big) -> Big {
    let n = a.len().max(b.len());
    let mut c = 0u64;
    let mut r = Vec::with_capacity(n + 1);
    for i in 0..n {
        let t = *a.get(i).unwrap_or(&0) as u64 + *b.get(i).unwrap_or(&0) as u64 + c;
        r.push(t as u32);
        c = t >> 32;
    }
    if c > 0 {
        r.push(c as u32);
    }
    r
}
fn cmp(a: &Big, b: &Big) -> std::cmp::Ordering {
    let (mut a, mut b) = (a.clone(), b.clone());
    trim(&mut a);
    trim(&mut b);
    a.len().cmp(&b.len()).then_with(|| a.iter().rev().cmp(b.iter().rev()))
}
fn pow2(n: usize) -> Big {
    let mut r = vec![0u32; n / 32 + 1];
    r[n / 32] = 1 << (n % 32);
    r
}

/// Exact McNemar: b = model right/ref wrong, c = model wrong/ref right. Two-sided p < 1/den ?
pub fn mcnemar(b: u64, c: u64, den: u32) -> Value {
    let n = (b + c) as usize;
    let m = b.min(c) as usize;
    // tail = sum_{k<=m} C(n,k)
    let mut term: Big = vec![1];
    let mut tail: Big = vec![1];
    for k in 0..m {
        term = div_small(&mul_small(&term, (n - k) as u32), (k + 1) as u32);
        tail = add(&tail, &term);
    }
    // p = 2*tail / 2^n ; p < 1/den  <=>  2*den*tail < 2^n
    let lhs = mul_small(&tail, 2 * den);
    let sig = b > c && cmp(&lhs, &pow2(n)) == std::cmp::Ordering::Less;
    json!({"b_model_only": b, "c_ref_only": c, "p_lt_1_over": den, "significant_gain": sig})
}

