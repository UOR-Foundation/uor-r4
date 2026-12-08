//! AR-016 all-source integer geometric coverage research primitive.
//! This is NOT the native trained serving reader, and does not use a target.
pub const MASS_Q15: i64 = 32_768;
pub const BASE: i64 = 65_536;
pub const MAX_ENTRIES: usize = 64;
pub fn weights(scores: &[i32]) -> Vec<i32> {
    assert!(
        !scores.is_empty() && scores.len() <= MAX_ENTRIES,
        "AR016 refuses empty or more than 64 visible sources"
    );
    let lo = i64::from(*scores.iter().min().unwrap());
    let shifted = scores
        .iter()
        .map(|&s| BASE + i64::from(s) - lo)
        .collect::<Vec<_>>();
    assert!(shifted.iter().all(|&x| x > 0));
    let total = shifted.iter().sum::<i64>();
    assert!(total > 0);
    let mut out = shifted
        .iter()
        .map(|&x| (x * MASS_Q15 / total) as i32)
        .collect::<Vec<_>>();
    let mut remain = (MASS_Q15 - out.iter().map(|&x| i64::from(x)).sum::<i64>()) as usize;
    let mut order = (0..scores.len()).collect::<Vec<_>>();
    order.sort_by(|&a, &b| {
        (shifted[b] * MASS_Q15 % total)
            .cmp(&(shifted[a] * MASS_Q15 % total))
            .then_with(|| a.cmp(&b))
    });
    assert!(remain <= scores.len());
    for &ix in order.iter().take(remain) {
        out[ix] += 1;
        remain -= 1;
    }
    assert_eq!(remain, 0);
    assert_eq!(out.iter().map(|&x| i64::from(x)).sum::<i64>(), MASS_Q15);
    assert!(
        out.iter().all(|&x| x > 0),
        "all original source entries must remain covered"
    );
    out
}
pub fn perturb(scores: &[i32], index: usize, delta: i32) -> Vec<i32> {
    let mut v = scores.to_vec();
    v[index] = v[index]
        .checked_add(delta)
        .expect("finite-score perturbation overflow");
    weights(&v)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn full_support_exact_mass_offset_and_monotonicity() {
        let z = [-90000, -50000, 0, 25000, 84000];
        let a = weights(&z);
        assert!(a.iter().all(|&w| w > 0));
        assert_eq!(a.iter().sum::<i32>(), 32768);
        assert_eq!(weights(&z.map(|x| x + 250000)), a);
        assert!(a[4] > a[0]);
        assert!(perturb(&z, 0, 1024)[0] > a[0]);
        assert!(perturb(&z, 0, -1024)[0] < a[0]);
    }
    #[test]
    fn identical_scores_and_strict_bounds() {
        assert_eq!(weights(&[0, 0]), vec![16384, 16384]);
        assert_eq!(weights(&[0]), vec![32768]);
        let z = (0..64).map(|i| i * 3000 - 95000).collect::<Vec<_>>();
        assert!(weights(&z).iter().all(|&w| w > 0));
    }
    #[test]
    #[should_panic(expected = "AR016 refuses")]
    fn refuse_invalid_context_length() {
        weights(&[1; 65]);
    }
}
