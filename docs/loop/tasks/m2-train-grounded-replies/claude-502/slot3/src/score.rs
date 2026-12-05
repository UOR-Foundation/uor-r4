//! Rows, controls and gates (claude-502, no write gate). Integer only. Prediction paths use `Obs` only; labels score them.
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
    let mut r3 = Params { m: init_masks(seed), mu: p.mu.clone(), c: p.c, tau: i64::MAX };
    r3.tau = choose_tau(&r3, train);
    r3
}
/// R4 token identity: the model's own selected question position p; the slot is the lowest passage position whose token
/// equals the token at p; no match = reject; payload from the trained pointer. Label-free.
pub fn predict_r4(p: &Params, o: &Obs) -> Pred {
    let pr = predict(p, o);
    let qp = match pr.qpos {
        Some(q) => q,
        None => return none_pred(),
    };
    match (0..o.qstart).find(|&t| o.ids[t] == o.ids[qp]) {
        None => none_pred(),
        Some(t) => Pred { slot: Some(t), qpos: Some(qp), payload: window_best(p, o, t), dmin: 0, rejected: false },
    }
}
pub fn pred_line(pr: &Pred) -> String {
    format!("{:?},{:?},{:?},{},{}", pr.slot, pr.qpos, pr.payload, pr.dmin, pr.rejected)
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
/// derangement of 0..a seeded by the item id (a >= 2): sigma has no fixed point
pub fn derangement(a: usize, seed: u64) -> Vec<usize> {
    let mut order: Vec<usize> = (0..a).collect();
    let mut r = Rng(seed);
    for i in (1..a).rev() {
        order.swap(i, r.below(i + 1));
    }
    let mut sigma = vec![0usize; a];
    for i in 0..a {
        sigma[order[i]] = order[(i + 1) % a];
    }
    sigma
}
/// control 1: the keys at the true name-ends are deranged among themselves (labels build the control; scoring only);
/// every other passage position keeps its key; rejection off.
fn shuffled_keys_payload(p: &Params, it: &Item, salt: u64) -> Option<usize> {
    let (o, l) = (&it.obs, &it.lab);
    let (qs, ts) = (qcands(o), tcands(o));
    let sigma = derangement(l.name_ends.len(), hid(&o.id, salt));
    let src: Vec<usize> = ts.iter().map(|&t| match l.name_ends.iter().position(|&x| x == t) {
        Some(i) => l.name_ends[sigma[i]],
        None => t,
    }).collect();
    let keys: Vec<[i32; D]> = src.iter().map(|&t| masked(&p.m[K], &o.frames[t], &p.mu, p.c)).collect();
    let (mut bt, mut bd) = (0usize, i64::MAX);
    for (j, k) in keys.iter().enumerate() {
        for &qp in &qs {
            let d = l1(&masked(&p.m[Q], &o.frames[qp], &p.mu, p.c), k);
            if d < bd {
                bd = d;
                bt = j;
            }
        }
    }
    window_best(p, o, ts[bt])
}
/// Full scoring of one item set. `train` only builds R3's tau by the same TRAIN rule.
pub fn score(p: &Params, seed: u64, items: &[Item], stripped: &[Item], train: &[Item]) -> Value {
    let real: Vec<usize> = (0..items.len()).filter(|&i| items[i].lab.real).collect();
    let nos: Vec<usize> = (0..items.len()).filter(|&i| !items[i].lab.real).collect();
    let gold = |i: usize| gold_of(&items[i].lab);
    let ok = |ps: &[Pred]| -> Vec<bool> { (0..items.len()).map(|i| items[i].lab.real && correct(&ps[i], gold(i))).collect() };
    let full = all_preds(p, items, &|p, o| predict(p, o));
    let ones = all_preds(p, items, &|p, o| predict_ones(p, o));
    let r4 = all_preds(p, items, &|p, o| predict_r4(p, o));
    let r3p = r3_params(p, seed, train);
    let r3 = all_preds(&r3p, items, &|p, o| predict(p, o));
    let r0: Vec<Pred> = items.iter().map(|it| if it.lab.real { predict_oracle(p, it) } else { none_pred() }).collect();
    let r2: Vec<bool> = (0..items.len()).map(|i| items[i].lab.real && items[i].obs.native_best.is_some() && items[i].obs.native_best == gold(i)).collect();
    let (okf, ok0, oko, ok4, ok3) = (ok(&full), ok(&r0), ok(&ones), ok(&r4), ok(&r3));
    let cnt = |v: &[bool]| real.iter().filter(|&&i| v[i]).count() as u64;
    let n = real.len() as u64;
    let reach = real.iter().filter(|&&i| {
        let l = &items[i].lab;
        l.asked.map_or(false, |a| window(&items[i].obs, l.name_ends[a]).contains(&l.value_steps[a]))
    }).count() as u64;
    let gold_slot = |k: usize| items[k].lab.asked.map(|a| items[k].lab.name_ends[a]);
    let twin = |i: usize| real.iter().copied().find(|&j| j != i && !items[i].lab.pair.is_empty() && items[j].lab.pair == items[i].lab.pair);
    let (mut pairs, mut both, mut sw_den, mut sw_ok) = (0u64, 0u64, 0u64, 0u64);
    for &i in &real {
        if items[i].lab.order != 0 {
            continue;
        }
        if let Some(j) = twin(i) {
            pairs += 1;
            if okf[i] && okf[j] {
                both += 1;
            }
            // control 3 (named-actor swap): where the first-asked twin selects its own gold slot, the second must select its own
            if full[i].slot.is_some() && full[i].slot == gold_slot(i) {
                sw_den += 1;
                if full[j].slot.is_some() && full[j].slot == gold_slot(j) {
                    sw_ok += 1;
                }
            }
        }
    }
    let sum_inv: u64 = real.iter().map(|&i| 10000 / items[i].lab.name_ends.len().max(1) as u64).sum();
    let chance_bp = if n > 0 { sum_inv / n } else { 0 };
    // control 1
    let c1: Vec<bool> = (0..items.len()).map(|i| {
        let it = &items[i];
        if !it.lab.real {
            return false;
        }
        if it.lab.name_ends.len() < 2 {
            let mut q = p.clone();
            q.tau = i64::MAX;
            return correct(&predict(&q, &it.obs), gold(i));
        }
        let pl = shuffled_keys_payload(p, it, 11);
        pl.is_some() && pl == gold(i)
    }).collect();
    // control 2: the query is built from one seeded random passage position (not a question position), rejection off
    let c2: Vec<bool> = (0..items.len()).map(|i| {
        let it = &items[i];
        if !it.lab.real || it.obs.qstart == 0 {
            return false;
        }
        let o = &it.obs;
        let qp = Rng(hid(&o.id, 23)).below(o.qstart);
        let ts: Vec<usize> = tcands(o).into_iter().filter(|&t| t != qp).collect();
        correct(&read(p, o, &[qp], &ts, &p.m[K], &p.m[Q], false), gold(i))
    }).collect();
    // best always-k-th-actor policy (labels, scoring only): the k-th true name-end with the trained pointer
    let mut best_k = 0u64;
    for k in 0..5usize {
        let kk = real.iter().filter(|&&i| items[i].lab.name_ends.get(k).map_or(false, |&t| { let pl = window_best(p, &items[i].obs, t); pl.is_some() && pl == gold(i) })).count() as u64;
        best_k = best_k.max(kk);
    }
    let best_k_bp = if n > 0 { best_k * 10000 / n } else { 0 };
    let nrej = nos.iter().filter(|&&i| full[i].rejected).count() as u64;
    // label strip
    let strip_ok = preds_hash(&full) == preds_hash(&all_preds(p, stripped, &|p, o| predict(p, o)))
        && preds_hash(&ones) == preds_hash(&all_preds(p, stripped, &|p, o| predict_ones(p, o)))
        && preds_hash(&r4) == preds_hash(&all_preds(p, stripped, &|p, o| predict_r4(p, o)))
        && preds_hash(&r3) == preds_hash(&all_preds(&r3p, stripped, &|p, o| predict(p, o)));
    let (b_full, c1b, c2b, nb) = (bin(cnt(&okf), n), bin(cnt(&c1), n), bin(cnt(&c2), n), bin(nrej, nos.len() as u64));
    let lo = |v: &Value| v["lo_bp"].as_i64().unwrap();
    let hi = |v: &Value| v["hi_bp"].as_i64().unwrap();
    let (m_r2, m_r3, m_r4, m_c1) = (mcn(&okf, &r2, &real), mcn(&okf, &ok3, &real), mcn(&okf, &ok4, &real), mcn(&okf, &c1, &real));
    let g1 = lo(&b_full) >= 8000;
    let g3 = pairs > 0 && both * 100 >= pairs * 70;
    let g4 = [&m_r2, &m_r3, &m_r4].iter().all(|m| m["significant_gain"] == true);
    let ctl1 = hi(&c1b) < 2500 && m_c1["significant_gain"] == true;
    let ctl2 = hi(&c2b) <= (chance_bp as i64).max(best_k_bp as i64) + 1000;
    let ctl3 = sw_den > 0 && sw_ok * 100 >= sw_den * 90;
    let ctl4 = lo(&nb) >= 8000;
    let slot_ok = real.iter().filter(|&&i| full[i].slot.is_some() && full[i].slot == gold_slot(i)).count() as u64;
    json!({
        "n_real": n, "n_nosrc": nos.len(), "reachable_label": bin(reach, n), "slot_is_asked_name_end": bin(slot_ok, n),
        "rows": {"full": b_full, "r0_oracle_positions": bin(cnt(&ok0), n), "ones_masks_attribution": bin(cnt(&oko), n),
                 "r2_native": bin(cnt(&r2), n), "r3_untrained": bin(cnt(&ok3), n), "r4_token_identity": bin(cnt(&ok4), n)},
        "pairs_both_right": {"pairs": pairs, "both": both},
        "mcnemar_full_vs": {"r2": m_r2, "r3": m_r3, "r4": m_r4, "shuffled_keys": m_c1},
        "controls": {"shuffled_keys": c1b, "chance_sum_inv_a_bp": chance_bp, "random_passage_query": c2b, "best_always_kth_actor_bp": best_k_bp,
                     "swap": {"den": sw_den, "ok": sw_ok}, "nosrc_rejection": nb},
        "pass_flags": {"g1_lower_bound_ge_80": g1, "g3_pairs_ge_70": g3, "g4_mcnemar_r2_r3_r4": g4, "ctl_shuffled": ctl1, "ctl_random_query": ctl2,
                       "ctl_swap_ge_90": ctl3, "ctl_nosrc_lb_ge_80": ctl4, "label_strip_identical": strip_ok},
        "pass_without_strict_panel": g1 && g3 && g4 && ctl1 && ctl2 && ctl3 && ctl4 && strip_ok,
        "pred_hashes": {"full": preds_hash(&full), "ones": preds_hash(&ones), "r4": preds_hash(&r4), "r3": preds_hash(&r3)}
    })
}
/// strict panel: slot-correct count over the surviving rows; the caller fixes the denominator (24) and counts dropped items wrong
pub const STRICT_DEN: usize = 24;
pub const STRICT_BAR: usize = 17;
pub fn strict(p: &Params, items: &[Item]) -> Value {
    assert!(items.len() <= STRICT_DEN, "strict panel has more rows than its fixed denominator");
    let k = items.iter().filter(|it| correct(&predict(p, &it.obs), gold_of(&it.lab))).count();
    json!({"correct": k, "rows": items.len(), "denominator": STRICT_DEN, "dropped_counted_wrong": STRICT_DEN - items.len(), "g2_strict_ge_17_of_24": k >= STRICT_BAR, "ids_correct": items.iter().filter(|it| correct(&predict(p, &it.obs), gold_of(&it.lab))).map(|it| it.obs.id.clone()).collect::<Vec<_>>()})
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
        assert!(v["rows"]["full"]["point_bp"].as_u64().unwrap() >= 9000);
        assert!(v["rows"]["r0_oracle_positions"]["point_bp"].as_u64().unwrap() >= 9500);
        assert_eq!(f["ctl_shuffled"], true);
        assert_eq!(f["ctl_random_query"], true);
        assert_eq!(f["ctl_swap_ge_90"], true);
        assert_eq!(f["ctl_nosrc_lb_ge_80"], true);
        assert_eq!(f["label_strip_identical"], true);
        assert!(v["rows"]["r3_untrained"]["point_bp"].as_u64().unwrap() < v["rows"]["full"]["point_bp"].as_u64().unwrap());
    }
    #[test]
    fn derangement_has_no_fixed_point() {
        for a in 2..7usize {
            for s in 0..50u64 {
                let sg = derangement(a, splitmix(s));
                assert!((0..a).all(|x| sg[x] != x));
                let mut t = sg.clone();
                t.sort();
                assert_eq!(t, (0..a).collect::<Vec<_>>());
            }
        }
    }
    #[test]
    fn label_strip_detects_a_label_leak() {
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
            if let (Some(t), Some(q)) = (pr.slot, pr.qpos) {
                assert_eq!(it.obs.ids[t], it.obs.ids[q]);
            }
        }
    }
}
