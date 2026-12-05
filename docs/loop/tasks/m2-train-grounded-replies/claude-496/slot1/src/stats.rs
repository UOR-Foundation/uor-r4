//! Scoring, reference rows, controls, Wilson bounds and exact McNemar. Integer only (bignum tails).
use crate::data::*;
use crate::model::*;
use serde_json::{json, Value};
use std::collections::HashMap;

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

/// Selection result per item. None = rejected / nothing.
fn sel(p: &Params, it: &Item, mode: Mode, use_tau: bool, q: Option<&[i32; D]>, perm: Option<&mut Rng>) -> Option<usize> {
    let o = run(p, it, mode, q, perm);
    if use_tau && o.dmin > p.tau {
        None
    } else {
        o.best
    }
}

fn r1_params(p: &Params) -> Params {
    Params { m_g: vec![1; D], m_k: vec![1; D], m_q: vec![1; D], theta: 0, mu: p.mu.clone(), c: i32::MAX / 4, tau: i64::MAX }
}

pub fn report(p: &Params, items: &[Item], init_p: &Params, label: &str) -> Value {
    let real: Vec<&Item> = items.iter().filter(|i| i.real).collect();
    let nosrc: Vec<&Item> = items.iter().filter(|i| !i.real).collect();
    let ok = |it: &Item, s: Option<usize>| s.is_some() && s == it.gold;
    let r1p = r1_params(p);
    let by_id: HashMap<&str, usize> = items.iter().enumerate().map(|(i, it)| (it.id.as_str(), i)).collect();

    let mut full = vec![false; real.len()];
    let mut full_notau = vec![false; real.len()];
    let mut r1 = vec![false; real.len()];
    let mut r2 = vec![false; real.len()];
    let mut r3 = vec![false; real.len()];
    let mut gate_only = vec![false; real.len()];
    let mut nogate = vec![false; real.len()];
    let mut shuf = vec![false; real.len()];
    let mut randq = vec![false; real.len()];
    let mut sels: HashMap<String, Option<usize>> = HashMap::new();
    let mut rng = Rng(0xC0FFEE);
    for (k, it) in real.iter().enumerate() {
        let s = sel(p, it, Mode::Full, true, None, None);
        sels.insert(it.id.clone(), s);
        full[k] = ok(it, s);
        full_notau[k] = ok(it, sel(p, it, Mode::Full, false, None, None));
        r1[k] = ok(it, sel(&r1p, it, Mode::NoGate, false, None, None));
        r2[k] = it.native_rank1.is_some() && it.native_rank1 == it.gold;
        r3[k] = ok(it, sel(init_p, it, Mode::Full, false, None, None));
        gate_only[k] = ok(it, sel(p, it, Mode::GateOnly, false, None, None));
        nogate[k] = ok(it, sel(p, it, Mode::NoGate, false, None, None));
        shuf[k] = ok(it, sel(p, it, Mode::Full, false, None, Some(&mut rng)));
        let other = &real[(k + 1) % real.len()];
        randq[k] = ok(it, sel(p, it, Mode::Full, false, Some(&other.q), None));
    }
    let cnt = |v: &[bool]| v.iter().filter(|&&x| x).count() as u64;
    let n = real.len() as u64;
    let ord = |v: &[bool], o: i64| {
        let idx: Vec<usize> = (0..real.len()).filter(|&i| real[i].order == o).collect();
        bin(idx.iter().filter(|&&i| v[i]).count() as u64, idx.len() as u64)
    };
    // pairs: both twins right
    let (mut pn, mut pk, mut swap_n, mut swap_k) = (0u64, 0u64, 0u64, 0u64);
    for (k, it) in real.iter().enumerate() {
        if it.order != 0 {
            continue;
        }
        if let Some(&j) = by_id.get(it.twin.as_str()) {
            if let Some(kj) = real.iter().position(|x| x.id == items[j].id) {
                pn += 1;
                pk += (full[k] && full[kj]) as u64;
                let (a, b) = (sels.get(&it.id).cloned().flatten(), sels.get(&real[kj].id).cloned().flatten());
                swap_n += 1;
                swap_k += (a.is_some() && b.is_some() && a != b) as u64;
            }
        }
    }
    let mc = |a: &[bool], b: &[bool], den: u32| {
        let (mut x, mut y) = (0u64, 0u64);
        for i in 0..a.len() {
            x += (a[i] && !b[i]) as u64;
            y += (!a[i] && b[i]) as u64;
        }
        mcnemar(x, y, den)
    };
    let ns_ok = nosrc.iter().filter(|it| sel(p, it, Mode::Full, true, None, None).is_none()).count() as u64;
    let gold_missing = real.iter().filter(|i| i.gold_missing).count();
    let mean_cand = if real.is_empty() { 0 } else { real.iter().map(|i| i.steps.len()).sum::<usize>() / real.len() };
    json!({
        "panel": label, "tau": p.tau, "theta": p.theta, "c": p.c,
        "n_real": n, "n_nosrc": nosrc.len(), "gold_not_a_candidate": gold_missing, "mean_candidates": mean_cand,
        "model_selection": bin(cnt(&full), n),
        "model_selection_no_tau": bin(cnt(&full_notau), n),
        "order0": ord(&full, 0), "order1": ord(&full, 1),
        "pairs_both_right": bin(pk, pn),
        "actor_swap_changes_selection": bin(swap_k, swap_n),
        "nosource_rejected": bin(ns_ok, nosrc.len() as u64),
        "R1_averaged_read": bin(cnt(&r1), n),
        "R2_native_read": bin(cnt(&r2), n),
        "R3_untrained_masks": bin(cnt(&r3), n),
        "attrib_i_trained_gate_ones_keys": bin(cnt(&gate_only), n),
        "attrib_ii_every_candidate_trained_masks": bin(cnt(&nogate), n),
        "control_shuffled_key": bin(cnt(&shuf), n),
        "control_random_frame_query": bin(cnt(&randq), n),
        "mcnemar_model_vs_R1_p001": mc(&full, &r1, 100),
        "mcnemar_model_vs_R2_p001": mc(&full, &r2, 100),
        "mcnemar_model_vs_attrib_i_p001": mc(&full, &gate_only, 100),
        "mcnemar_model_vs_attrib_ii_p001": mc(&full, &nogate, 100),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mcnemar_exact() {
        assert_eq!(mcnemar(20, 2, 100)["significant_gain"], true); // p ~ 0.0002
        assert_eq!(mcnemar(5, 3, 100)["significant_gain"], false);
        assert_eq!(mcnemar(2, 20, 100)["significant_gain"], false); // wrong direction
        assert_eq!(mcnemar(12, 2, 100)["significant_gain"], false); // two-sided p = 0.0129
        assert_eq!(mcnemar(13, 2, 100)["significant_gain"], true); // p = 0.0074
        let w = wilson(400, 400);
        assert!(w.0 > 9900);
    }
}
