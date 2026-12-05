//! AR026c causal fixed-point prediction ranking, one margin update per coordinate.
use super::*;
pub const MARGIN: u64 = 256;

pub fn contrastive_train(
    w: &mut [i32; 128],
    rows: &[&Row],
    wrong: bool,
    floors: &[i32; DIM],
) -> (u64, u64, u64, u64, u64) {
    let mut sum = 0u64;
    let mut updates = 0u64;
    let mut pairs = 0u64;
    let mut activated = 0u64;
    let mut projected = 0u64;
    for _ in 0..EPOCHS {
        for row in rows {
            for &h in &H {
                for t in 0..row.q.len() - h {
                    let x = &row.q[t];
                    let pos = &row.q[t + h];
                    let neg = &row.q[(t + h + 7) % row.q.len()];
                    let (positive, negative) = if wrong { (neg, pos) } else { (pos, neg) };
                    let y = predict(w, x);
                    let lp = loss(&y, positive);
                    let ln = loss(&y, negative);
                    sum += lp;
                    pairs += 1;
                    if lp + MARGIN <= ln {
                        continue;
                    }
                    activated += 1;
                    for d in 0..DIM {
                        let err_pos = (positive[d] - y[d]).signum();
                        let err_neg = (negative[d] - y[d]).signum();
                        let direction = err_pos - err_neg;
                        if direction == 0 {
                            continue;
                        }
                        let source = x[(d + DIM - 1) % DIM].signum();
                        w[d] = (w[d] + direction * source).clamp(-4096, 4096);
                        w[64 + d] = (w[64 + d] + direction).clamp(-4096, 4096);
                        updates += 1;
                        if w[d].abs() < floors[d] {
                            w[d] = if w[d] < 0 { -floors[d] } else { floors[d] };
                            projected += 1;
                        }
                    }
                }
            }
        }
    }
    (sum, updates, pairs, activated, projected)
}

pub fn evaluate_ranking(arm: &str, w: &[i32; 128], rows: &[&Row], h: usize) -> Value {
    let mut pairs = 0u64;
    let mut correct = 0u64;
    let mut margin_pass = 0u64;
    let mut ties = 0u64;
    let mut pos_loss = 0u64;
    let mut neg_loss = 0u64;
    for row in rows {
        for t in 0..row.q.len() - h {
            let x = &row.q[t];
            let plus = &row.q[t + h];
            let minus = &row.q[(t + h + 7) % row.q.len()];
            let pred = if arm == "zero" {
                [0i32; DIM]
            } else {
                predict(w, x)
            };
            let dp = loss(&pred, plus);
            let dn = loss(&pred, minus);
            pairs += 1;
            pos_loss += dp;
            neg_loss += dn;
            correct += u64::from(dp < dn);
            ties += u64::from(dp == dn);
            margin_pass += u64::from(dp + MARGIN <= dn);
        }
    }
    json!({"stage":"strict_ranking","arm":arm,"horizon":h,
  "pairs":pairs,"correct_order":correct,
  "margin_pass":margin_pass,"exact_distance_ties":ties,
  "true_future_total_L1":pos_loss,"negative_total_L1":neg_loss})
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn signed_direction_is_antisymmetric() {
        let pred = 0i32;
        let pos = 1i32;
        let neg = -1i32;
        assert_eq!((pos - pred).signum() - (neg - pred).signum(), 2);
        assert_eq!((neg - pred).signum() - (pos - pred).signum(), -2);
    }
}
