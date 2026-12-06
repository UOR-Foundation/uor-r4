use super::*;
use uor_r4_native_vector::butterfly_rotor_v4::ButterflyV4Config;
use uor_r4_native_vector::LossKind;

fn tiny() -> ButterflyV4Model {
    ButterflyV4Model::new(ButterflyV4Config {
        vocab: 256,
        dim: 32,
        layers: 1,
        reglu_branches: 2,
        pkm_heads: 4,
        pkm_sub_keys: 4,
        loss_kind: LossKind::HuiBelkinRescaledSquare { pos_weight_k: 64 },
        seed: 20261206,
    })
    .unwrap()
}

fn next(s: &mut u64) -> u64 {
    *s = s.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *s;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

fn random_read(d: usize, w: usize, seed: u64) -> ReadF {
    let mut s = seed;
    let mut row = |n: usize| -> Vec<f32> { (0..n).map(|_| (next(&mut s) % 2001) as f32 / 5000.0 - 0.2).collect() };
    ReadF { d, w, k: row((w + 1) * VOCAB * d), q: row(w * VOCAB * d) }
}

fn text(n: usize, vocab: u64, seed: u64) -> Vec<u16> {
    let mut s = seed;
    let mut v = vec![BOS];
    v.extend((1..n).map(|_| 2 + (next(&mut s) % (vocab - 2)) as u16));
    v
}

fn table(arm: Arm, vote: u8, g: u16) -> Table {
    let bins = if arm == Arm::ED { 4 } else { 8 };
    let nb = arm.buckets();
    Table { arm, se: vec![0; bins - 1], me: vec![0; bins - 1], vote: vec![vote; nb], g: vec![g; nb], n: vec![0; nb], hits: vec![0; nb] }
}

#[test]
fn isqrt_is_the_floor_root() {
    let mut s = 1u64;
    for i in 0..2000u32 {
        let n = if i < 100 { u128::from(i) } else { (u128::from(next(&mut s)) << (i % 60)) | u128::from(next(&mut s)) };
        let r = isqrt(n);
        assert!(r * r <= n && (r + 1) * (r + 1) > n, "{n}");
    }
}

#[test]
fn integer_keys_track_the_float_keys() {
    let rf = random_read(32, 4, 5);
    let ri = ReadI::from_float(&rf);
    let rec = text(400, 300, 9);
    let (a, b) = (all_keys(&Keys::I(&ri), &rec), all_keys(&Keys::F(&rf), &rec));
    let same = a.iter().zip(&b).filter(|(x, y)| x == y).count();
    assert!(a.iter().zip(&b).all(|(&x, &y)| (i32::from(x) - i32::from(y)).abs() <= 1));
    assert!(same * 100 >= a.len() * 97, "{same} of {}", a.len());
}

#[test]
fn exact_vote_and_distance() {
    let rf = random_read(16, 2, 1);
    let rec = [0u16, 5, 6, 7, 8, 9, 5, 6, 7, 8, 9];
    let v = record_votes(&Keys::F(&rf), &rec);
    let at = v[9];
    assert_eq!((at.el, at.ec, at.eb), (4, 9, 0));
    assert_eq!(v[0].el, 0);
    assert_eq!(v[0].dc, NOVOTE);
}

#[test]
fn a_vote_reads_nothing_at_or_after_its_target() {
    let rf = random_read(16, 4, 3);
    let ri = ReadI::from_float(&rf);
    let rec = text(120, 40, 11);
    for keys in [Keys::I(&ri), Keys::F(&rf)] {
        let v = record_votes(&keys, &rec);
        for t in [1usize, 2, 17, 60, 119] {
            let mut other = rec.clone();
            for (i, x) in other.iter_mut().enumerate().skip(t) {
                *x = 2 + ((i * 7 + 3) % 38) as u16;
            }
            assert_eq!(record_votes(&keys, &other)[t - 1], v[t - 1], "target {t}");
        }
    }
}

#[test]
fn mass_formula() {
    let m = 12_345_678_901u64;
    assert_eq!(mix_mass(m, 0, true), m);
    assert_eq!(mix_mass(m, 0, false), m);
    assert_eq!(mix_mass(m, 256, true), (m + Q48) / 2);
    assert_eq!(mix_mass(m, 256, false), m / 2);
    assert_eq!(mix_mass(1, 511, false), 1);
    assert_eq!(mix_mass(Q48, 511, true), Q48);
}

#[test]
fn constants_follow_the_hit_rate() {
    let (mut votes, mut y, mut masses) = (Vec::new(), Vec::new(), Vec::new());
    for i in 0..4000usize {
        let sure = i % 2 == 0;
        votes.push(Vote { el: 0, eb: 0, ec: NOVOTE, dc: 7, ds: if sure { 1000 } else { 10 }, dm: 5 });
        y.push(if sure { 7 } else { 8 });
        masses.push(Q48 / 100);
    }
    let t = fit_table(Arm::D, &votes, &y, &masses, &|_| true);
    assert!(t.pick(&votes[0]) == (7, 511), "{:?}", t.pick(&votes[0]));
    assert_eq!(t.pick(&votes[1]).1, 0);
    let none = Vote { el: 0, eb: 0, ec: NOVOTE, dc: NOVOTE, ds: i32::MIN, dm: 0 };
    assert_eq!(table(Arm::D, 1, 300).pick(&none), (NOVOTE, 300));
    assert_eq!(table(Arm::D, 1, 300).pick_served(&none), (NOVOTE, 0));
    let back = Table::from_json(Arm::D, &t.json()).unwrap();
    assert_eq!(back, t);
    // The two-fold use of the same constants gives the formula's masses.
    let rec: Vec<u32> = (0..4000u32).map(|i| i / 3).collect();
    let out = two_fold(Arm::D, &votes, &y, &rec, &masses);
    assert_eq!(out[0], mix_mass(Q48 / 100, 511, true));
    assert_eq!(out[1], Q48 / 100);
}

#[test]
fn the_distribution_is_the_served_one_and_sums_to_one() {
    let model = tiny();
    let prep = ButterflyV4Prepared::from_model(&model).unwrap();
    let h = Head::new(&model, &prep);
    let rec = text(60, 256, 4);
    let mut sess = prep.new_session();
    let mut dist = Dist::new();
    for i in 0..rec.len() - 1 {
        prep.step_greedy(rec[i], &mut sess).unwrap();
        dist.fill(&h, &sess).unwrap();
        let total: u128 = (0..VOCAB).map(|s| u128::from(dist.mass(s))).sum();
        assert_eq!(total, u128::from(Q48));
        let served = prep
            .target_q48_mass_with_votes(sess.last_hidden_coarse_q15(), sess.last_hidden_fine_q15(), rec[i + 1], None)
            .unwrap();
        assert_eq!(dist.mass(h.slot(rec[i + 1])).max(1), served);
    }
}

#[test]
fn the_mixed_distribution_sums_to_one_and_scores_by_the_formula() {
    let model = tiny();
    let prep = ButterflyV4Prepared::from_model(&model).unwrap();
    let h = Head::new(&model, &prep);
    let rec = text(200, 256, 8);
    let plain = score_record(&h, &rec, None, 0).unwrap();
    for g in [0u16, 8, 256, 511] {
        let pd: Vec<(u16, u16)> = (1..rec.len()).map(|t| (rec[t], g)).collect();
        let pe: Vec<(u16, u16)> = (1..rec.len()).map(|t| (if t % 2 == 0 { rec[t] } else { rec[t] ^ 1 }, g)).collect();
        let s = score_record(&h, &rec, Some([&pd, &pe]), 0).unwrap();
        assert_eq!(s.base, plain.base);
        assert_eq!(s.summed, 4);
        assert_eq!(s.sum_bad, [0, 0]);
        for i in 0..s.base.len() {
            assert_eq!(s.mix[0][i], mix_mass(s.base[i], u64::from(g), true));
            assert_eq!(s.mix[1][i], mix_mass(s.base[i], u64::from(g), i % 2 == 1));
        }
    }
}

#[test]
fn weight_zero_is_the_stock_decoder() {
    let model = tiny();
    let prep = ButterflyV4Prepared::from_model(&model).unwrap();
    let h = Head::new(&model, &prep);
    let rf = random_read(16, 4, 2);
    let ri = ReadI::from_float(&rf);
    let keys = Keys::I(&ri);
    let prefix = text(30, 256, 6);
    let stock = reply(&h, &keys, None, &prefix, 20).unwrap();
    let zero = reply(&h, &keys, Some(&table(Arm::ED, 0, 0)), &prefix, 20).unwrap();
    assert_eq!(stock.ids, zero.ids);
    assert_eq!(stock.stop, zero.stop);
    assert!(zero.source.iter().all(|&s| s == 0));
    // The same loop written out with the served steps only.
    let mut sess = prep.new_session();
    let mut next = BOS;
    for &id in &prefix {
        next = prep.step_greedy(id, &mut sess).unwrap();
    }
    let mut ids = Vec::new();
    for _ in 0..20 {
        if next == EOS || next == BOS {
            break;
        }
        ids.push(next);
        next = prep.step_greedy(next, &mut sess).unwrap();
    }
    assert_eq!(stock.ids, ids);
}

#[test]
fn the_decoder_emits_a_sure_vote() {
    let model = tiny();
    let prep = ButterflyV4Prepared::from_model(&model).unwrap();
    let h = Head::new(&model, &prep);
    let rf = random_read(16, 4, 2);
    let ri = ReadI::from_float(&rf);
    let keys = Keys::I(&ri);
    let prefix = [0u16, 40, 41, 42, 43, 44, 45, 46, 40, 41];
    let r = reply(&h, &keys, Some(&table(Arm::ED, 0, 511)), &prefix, 5).unwrap();
    assert_eq!(r.ids, vec![42, 43, 44, 45, 46]);
    let stock = reply(&h, &keys, None, &prefix, 5).unwrap();
    for i in 0..5 {
        assert_eq!(r.source[i] == 0, stock.ids.get(i) == Some(&r.ids[i]) && r.ids[..i] == stock.ids[..i] || r.source[i] == 0);
    }
    assert!(r.source.iter().any(|&s| s == 1));
}

#[test]
fn fit_records_sharing_a_window_with_the_scored_set_are_skipped() {
    let dev = text(200, 4000, 21);
    let avoid = window_set(&dev, &records(&dev));
    let clean = text(150, 4000, 22);
    let mut dirty = text(150, 4000, 23);
    dirty[40..110].copy_from_slice(&dev[100..170]);
    let mut tail = vec![7u16, 8, 9];
    tail.extend(&clean);
    tail.extend(&dirty);
    let (recs, skipped) = clean_tail_records(&tail, &avoid, 1);
    assert_eq!((recs, skipped), (vec![(3, 153)], 1));
    assert!(!shares_window(&clean, &avoid));
    // A short record of the scored set is found whole.
    let short = [BOS, 9, 8, 7];
    let avoid = window_set(&short, &records(&short));
    assert!(shares_window(&short, &avoid));
    assert!(!shares_window(&[BOS, 9, 8, 6], &avoid));
}
