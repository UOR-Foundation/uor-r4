//! Rows, controls and gates (claude-501). Integer only. Prediction paths use `Obs` only; labels score them.
use crate::data::*;
use crate::model::*;
use crate::rng::{splitmix, Rng};
use crate::stats::*;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

fn hid(id: &str, salt: u64) -> u64 {
    let h = Sha256::digest(id.as_bytes());
    splitmix(u64::from_le_bytes(h[..8].try_into().unwrap()) ^ salt)
}
pub fn r3_params(p: &Params, seed: u64, train: &[Item]) -> Params {
    let mut r3 = Params { m: init_masks(seed), theta: 0, mu: p.mu.clone(), c: p.c, tau: i64::MAX };
    r3.tau = choose_tau(&r3, train);
    r3
}
/// R4: the model's own query position and written slots; a slot is selected iff its token equals the token at the query position
pub fn predict_r4(p: &Params, o: &Obs) -> Pred {
    let gd = gdots(p, o);
    let wr = written_of(p, &gd, o, Mode::Gate);
    let qp = qpos_of(&gd, o);
    let tok = o.ids[qp];
    match wr.iter().find(|&&t| o.ids[t] == tok) {
        None => Pred { slot: None, payload: None, dmin: i64::MAX, rejected: true },
        Some(&t) => Pred { slot: Some(t), payload: window_best(p, o, t, &wr, true), dmin: 0, rejected: false },
    }
}
pub fn predict_native(it: &Item) -> Option<usize> {
    it.obs.native_best
}
pub fn pred_line(pr: &Pred) -> String {
    format!("{:?},{:?},{},{}", pr.slot, pr.payload, pr.dmin, pr.rejected)
}
pub fn preds_hash(ps: &[Pred]) -> String {
    let s: String = ps.iter().map(|p| pred_line(p) + "\n").collect();
    format!("{:x}", Sha256::digest(s.as_bytes()))
}
fn all_preds(p: &Params, items: &[Item], f: &dyn Fn(&Params, &Obs) -> Pred) -> Vec<Pred> {
    items.iter().map(|it| f(p, &it.obs)).collect()
}
fn mcn(a: &[bool], b: &[bool], idx: &[usize]) -> Value {
    let (mut x, mut y) = (0u64, 0u64);
    for &i in idx {
        if a[i] && !b[i] {
            x += 1
        }
        if !a[i] && b[i] {
            y += 1
        }
    }
    mcnemar(x, y, 100)
}
fn derange_pick(p: &Params, it: &Item, wr: &[usize], qp: usize, salt: u64) -> Option<usize> {
    let o = &it.obs;
    let a = wr.len();
    let q = masked(&p.m[Q], &o.frames[qp], &p.mu, p.c);
    let mut order: Vec<usize> = (0..a).collect();
    let mut r = Rng(hid(&o.id, salt));
    for i in (1..a).rev() {
        order.swap(i, r.below(i + 1));
    }
    // sigma(order[i]) = order[(i+1)%a]: slot order[i] carries the key of slot sigma(order[i])
    let mut sigma = vec![0usize; a];
    for i in 0..a {
        sigma[order[i]] = order[(i + 1) % a];
    }
    let (mut best, mut bd) = (0usize, i64::MAX);
    for s in 0..a {
        let d = l1(&q, &masked(&p.m[K], &o.frames[wr[sigma[s]]], &p.mu, p.c));
        if d < bd {
            bd = d;
            best = s;
        }
    }
    window_best(p, o, wr[best], wr, true)
}
/// Full scoring of one item set (H2 block 1 or an A2 set). `train` is only used to build R3's tau (its own TRAIN rule).
pub fn score(p: &Params, seed: u64, items: &[Item], stripped: &[Item], train: &[Item]) -> Value {
    let real: Vec<usize> = (0..items.len()).filter(|&i| items[i].lab.real).collect();
    let nos: Vec<usize> = (0..items.len()).filter(|&i| !items[i].lab.real).collect();
    let gold = |i: usize| gold_of(&items[i].lab);
    let ok = |ps: &[Pred]| -> Vec<bool> { (0..items.len()).map(|i| items[i].lab.real && correct(&ps[i], gold(i))).collect() };
    let full = all_preds(p, items, &|p, o| predict(p, o, Mode::Gate));
    let gate_only = all_preds(p, items, &|p, o| predict(p, o, Mode::GateOnly));
    let every = all_preds(p, items, &|p, o| predict(p, o, Mode::Every));
    let r4 = all_preds(p, items, &|p, o| predict_r4(p, o));
    let r3p = r3_params(p, seed, train);
    let r3 = all_preds(&r3p, items, &|p, o| predict(p, o, Mode::Gate));
    let r0: Vec<Pred> = items.iter().map(|it| if it.lab.real { predict_oracle(p, it) } else { Pred { slot: None, payload: None, dmin: i64::MAX, rejected: true } }).collect();
    let r2: Vec<bool> = (0..items.len()).map(|i| items[i].lab.real && predict_native(&items[i]).is_some() && predict_native(&items[i]) == gold(i)).collect();
    let (okf, ok0, okg, oke, ok4, ok3) = (ok(&full), ok(&r0), ok(&gate_only), ok(&every), ok(&r4), ok(&r3));
    let cnt = |v: &[bool]| real.iter().filter(|&&i| v[i]).count() as u64;
    let n = real.len() as u64;
    // reachability (labels)
    let reach = real.iter().filter(|&&i| {
        let l = &items[i].lab;
        l.asked.map_or(false, |a| window(&items[i].obs, l.name_ends[a], &l.name_ends, true).contains(&l.value_steps[a]))
    }).count() as u64;
    // pairs
    let mut pairs = 0u64;
    let mut both = 0u64;
    for &i in &real {
        let l = &items[i].lab;
        if l.order == 0 {
            if let Some(j) = real.iter().find(|&&j| items[j].obs.id != items[i].obs.id && !l.pair.is_empty() && items[j].lab.pair == l.pair) {
                pairs += 1;
                if okf[i] && okf[*j] {
                    both += 1;
                }
            }
        }
    }
    // chance levels (labels, scoring only)
    let sum_inv: u64 = real.iter().map(|&i| 10000 / items[i].lab.name_ends.len().max(1) as u64).sum();
    let chance_bp = if n > 0 { sum_inv / n } else { 0 };
    // control 1: shuffled keys (reject off)
    let c1: Vec<bool> = (0..items.len()).map(|i| {
        let it = &items[i];
        if !it.lab.real {
            return false;
        }
        let gd = gdots(p, &it.obs);
        let wr = written_of(p, &gd, &it.obs, Mode::Gate);
        if wr.len() < 2 {
            let mut q = p.clone();
            q.tau = i64::MAX;
            return correct(&predict(&q, &it.obs, Mode::Gate), gold(i));
        }
        let pl = derange_pick(p, it, &wr, qpos_of(&gd, &it.obs), 11);
        pl.is_some() && pl == gold(i)
    }).collect();
    // control 2: same-passage random-frame query (G below theta), reject off; plus best always-k-th-written policy
    let c2: Vec<bool> = (0..items.len()).map(|i| {
        let it = &items[i];
        if !it.lab.real {
            return false;
        }
        let o = &it.obs;
        let gd = gdots(p, o);
        let wr = written_of(p, &gd, o, Mode::Gate);
        let cand: Vec<usize> = (0..o.qstart).filter(|&t| gd[t] < p.theta).collect();
        if cand.is_empty() || wr.is_empty() {
            return false;
        }
        let qp = cand[Rng(hid(&o.id, 23)).below(cand.len())];
        let pr = read(p, o, &wr, qp, true, &p.m[K], &p.m[Q], false);
        correct(&pr, gold(i))
    }).collect();
    let mut best_k = 0u64;
    for k in 0..5usize {
        let kk = real.iter().filter(|&&i| {
            let o = &items[i].obs;
            let gd = gdots(p, o);
            let wr = written_of(p, &gd, o, Mode::Gate);
            wr.get(k).map_or(false, |&t| { let pl = window_best(p, o, t, &wr, true); pl.is_some() && pl == gold(i) })
        }).count() as u64;
        best_k = best_k.max(kk);
    }
    let best_k_bp = if n > 0 { best_k * 10000 / n } else { 0 };
    // control 3: named-actor swap
    let (mut sw_den, mut sw_ok) = (0u64, 0u64);
    for &i in &real {
        let l = &items[i].lab;
        if l.order != 0 || l.pair.is_empty() {
            continue;
        }
        let j = match real.iter().find(|&&j| items[j].obs.id != items[i].obs.id && items[j].lab.pair == l.pair) {
            Some(&j) => j,
            None => continue,
        };
        let is_gold_slot = |k: usize| full[k].slot.is_some() && full[k].slot == items[k].lab.asked.map(|a| items[k].lab.name_ends[a]);
        if is_gold_slot(i) {
            sw_den += 1;
            if is_gold_slot(j) {
                sw_ok += 1;
            }
        }
    }
    // no-source rejection
    let nrej = nos.iter().filter(|&&i| full[i].rejected).count() as u64;
    // label strip: predictions from rows with every label field removed are byte-identical (R0 excepted)
    let sfull = all_preds(p, stripped, &|p, o| predict(p, o, Mode::Gate));
    let sgo = all_preds(p, stripped, &|p, o| predict(p, o, Mode::GateOnly));
    let sev = all_preds(p, stripped, &|p, o| predict(p, o, Mode::Every));
    let s4 = all_preds(p, stripped, &|p, o| predict_r4(p, o));
    let s3 = all_preds(&r3p, stripped, &|p, o| predict(p, o, Mode::Gate));
    let strip_ok = preds_hash(&full) == preds_hash(&sfull) && preds_hash(&gate_only) == preds_hash(&sgo) && preds_hash(&every) == preds_hash(&sev)
        && preds_hash(&r4) == preds_hash(&s4) && preds_hash(&r3) == preds_hash(&s3);
    let b_full = bin(cnt(&okf), n);
    let c1b = bin(cnt(&c1), n);
    let c2b = bin(cnt(&c2), n);
    let nb = bin(nrej, nos.len() as u64);
    let lo = |v: &Value| v["lo_bp"].as_i64().unwrap();
    let hi = |v: &Value| v["hi_bp"].as_i64().unwrap();
    let m_r2 = mcn(&okf, &r2, &real);
    let m_r3 = mcn(&okf, &ok3, &real);
    let m_r4 = mcn(&okf, &ok4, &real);
    let m_c1 = mcn(&okf, &c1, &real);
    let g1 = lo(&b_full) >= 8000;
    let g3 = pairs > 0 && both * 100 >= pairs * 70;
    let g4 = [&m_r2, &m_r3, &m_r4].iter().all(|m| m["significant_gain"] == true);
    let ctl1 = hi(&c1b) < 2500 && m_c1["significant_gain"] == true;
    let ctl2 = hi(&c2b) <= (chance_bp as i64).max(best_k_bp as i64) + 1000;
    let ctl3 = sw_den > 0 && sw_ok * 100 >= sw_den * 90;
    let ctl4 = lo(&nb) >= 8000;
    json!({
        "n_real": n, "n_nosrc": nos.len(), "reachable_label": bin(reach, n),
        "rows": {"full": b_full, "r0_oracle_name_ends": bin(cnt(&ok0), n), "gate_only_attribution": bin(cnt(&okg), n),
                 "every_candidate_attribution": bin(cnt(&oke), n), "r2_native": bin(cnt(&r2), n), "r3_untrained": bin(cnt(&ok3), n), "r4_token_identity": bin(cnt(&ok4), n)},
        "pairs_both_right": {"pairs": pairs, "both": both},
        "mcnemar_full_vs": {"r2": m_r2, "r3": m_r3, "r4": m_r4, "shuffled_keys": m_c1},
        "controls": {"shuffled_keys": c1b, "chance_sum_inv_a_bp": chance_bp, "random_frame_query": c2b, "best_always_kth_bp": best_k_bp,
                     "swap": {"den": sw_den, "ok": sw_ok}, "nosrc_rejection": nb},
        "pass_flags": {"g1_lower_bound_ge_80": g1, "g3_pairs_ge_70": g3, "g4_mcnemar_r2_r3_r4": g4, "ctl_shuffled": ctl1, "ctl_random_frame": ctl2,
                       "ctl_swap_ge_90": ctl3, "ctl_nosrc_lb_ge_80": ctl4, "label_strip_identical": strip_ok},
        "pass_without_strict_panel": g1 && g3 && g4 && ctl1 && ctl2 && ctl3 && ctl4 && strip_ok,
        "pred_hashes": {"full": preds_hash(&full), "gate_only": preds_hash(&gate_only), "every": preds_hash(&every), "r4": preds_hash(&r4), "r3": preds_hash(&r3)}
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::synth;
    #[test]
    fn controls_behave_on_planted_structure() {
        let (p, tr, va) = synth::trained();
        let v = score(&p, 3, &va, &synth::stripped(&va), &tr);
        eprintln!("{}", serde_json::to_string_pretty(&v).unwrap());
        let f = &v["pass_flags"];
        assert_eq!(v["rows"]["r0_oracle_name_ends"]["k"], v["rows"]["r0_oracle_name_ends"]["n"], "oracle row on planted data");
        assert!(v["rows"]["full"]["point_bp"].as_u64().unwrap() >= 9000);
        // shuffled keys must fall to or below chance + margin, and the model must beat it
        assert_eq!(f["ctl_shuffled"], true);
        assert_eq!(f["ctl_random_frame"], true);
        assert_eq!(f["ctl_swap_ge_90"], true);
        assert_eq!(f["label_strip_identical"], true);
        // untrained masks and the token-identity row are reported; R4 is exact here because synthetic name tokens are unique
        assert!(v["rows"]["r3_untrained"]["point_bp"].as_u64().unwrap() < v["rows"]["full"]["point_bp"].as_u64().unwrap());
    }
    #[test]
    fn derangement_has_no_fixed_point() {
        // mirror of derange_pick's construction
        for a in 2..7usize {
            for s in 0..50u64 {
                let mut order: Vec<usize> = (0..a).collect();
                let mut r = Rng(splitmix(s));
                for i in (1..a).rev() {
                    order.swap(i, r.below(i + 1));
                }
                let mut sigma = vec![0usize; a];
                for i in 0..a {
                    sigma[order[i]] = order[(i + 1) % a];
                }
                assert!((0..a).all(|x| sigma[x] != x));
            }
        }
    }
    #[test]
    fn label_strip_detects_a_label_leak() {
        // a prediction that used labels would differ on stripped items: the oracle row does, by design
        let (p, _tr, va) = synth::trained();
        let st = synth::stripped(&va);
        let a: Vec<Pred> = va.iter().filter(|i| i.lab.real).map(|i| predict_oracle(&p, i)).collect();
        let b: Vec<Pred> = st.iter().zip(va.iter()).filter(|(_, v)| v.lab.real).map(|(s, _)| predict_oracle(&p, s)).collect();
        assert_ne!(preds_hash(&a), preds_hash(&b));
    }
    #[test]
    fn token_identity_row_selects_matching_token_only() {
        let (p, _tr, va) = synth::trained();
        for it in va.iter().filter(|i| i.lab.real) {
            let pr = predict_r4(&p, &it.obs);
            if let Some(t) = pr.slot {
                let gd = gdots(&p, &it.obs);
                assert_eq!(it.obs.ids[t], it.obs.ids[qpos_of(&gd, &it.obs)]);
            }
        }
    }
}
