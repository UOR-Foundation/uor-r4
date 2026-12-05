//! Independent pure integer variance-floor projection for the AR026b auxiliary head.
//! Training-only moments, no future/strict sample statistics, no original model BPTT.
use super::*;

#[derive(Clone)]
pub struct FloorEvidence {
    pub floor: [i32; DIM],
    pub source_v: [i128; DIM],
    pub target_v: [i128; DIM],
    pub pairs: i128,
    pub saturated: usize,
}

pub fn floors(rows: &[&Row]) -> FloorEvidence {
    let mut sx = [0i128; DIM];
    let mut sy = [0i128; DIM];
    let mut sx2 = [0i128; DIM];
    let mut sy2 = [0i128; DIM];
    let mut n = 0i128;
    for row in rows {
        for &h in &H {
            for t in 0..row.q.len() - h {
                let input = &row.q[t];
                let target = &row.q[t + h];
                n += 1;
                for d in 0..DIM {
                    let x = i128::from(input[(d + DIM - 1) % DIM]);
                    let y = i128::from(target[d]);
                    sx[d] += x;
                    sy[d] += y;
                    sx2[d] += x * x;
                    sy2[d] += y * y;
                }
            }
        }
    }
    assert_eq!(n, 11448, "train horizon rows fixed");
    let mut vs = [0i128; DIM];
    let mut vy = [0i128; DIM];
    let mut floor = [128i32; DIM];
    let mut saturated = 0;
    for d in 0..DIM {
        vs[d] = n * sx2[d] - sx[d] * sx[d];
        vy[d] = n * sy2[d] - sy[d] * sy[d];
        assert!(vs[d] >= 0 && vy[d] >= 0);
        let target = 16384i128.checked_mul(vy[d]).unwrap();
        let source = vs[d].max(1);
        let mut lo = 0i128;
        let mut hi = 1024i128;
        if target > hi * hi * source {
            saturated += 1;
            lo = 1024;
        } else {
            while lo < hi {
                let mid = (lo + hi) / 2;
                if mid * mid * source >= target {
                    hi = mid;
                } else {
                    lo = mid + 1;
                }
            }
        }
        floor[d] = (lo.max(128).min(1024)) as i32;
    }
    FloorEvidence {
        floor,
        source_v: vs,
        target_v: vy,
        pairs: n,
        saturated,
    }
}
pub fn hash_i32(w: &[i32]) -> String {
    sha(&w.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>())
}
pub fn hash_variance(v: &[i128; DIM]) -> String {
    sha(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>())
}
/// Uses the exact AR026 residual update, PLUS a post-update projected gain floor.
pub fn train_projected(
    w: &mut [i32; 128],
    rows: &[&Row],
    wrong: bool,
    floors: &[i32; DIM],
) -> (u64, u64, u64, u64) {
    let mut losses = 0u64;
    let mut updates = 0u64;
    let mut pairs = 0u64;
    let mut projections = 0u64;
    for _ in 0..EPOCHS {
        for row in rows {
            for &h in &H {
                for t in 0..row.q.len() - h {
                    let x = &row.q[t];
                    let target = if wrong {
                        &row.q[(t + h + 7) % row.q.len()]
                    } else {
                        &row.q[t + h]
                    };
                    let y = predict(w, x);
                    losses += loss(&y, target);
                    pairs += 1;
                    for d in 0..DIM {
                        let err = target[d] - y[d];
                        if err.abs() <= 32 {
                            continue;
                        }
                        let s = err.signum();
                        let input = x[(d + DIM - 1) % DIM].signum();
                        w[d] = (w[d] + s * input).clamp(-4096, 4096);
                        w[64 + d] = (w[64 + d] + s).clamp(-4096, 4096);
                        updates += 1;
                        if w[d].abs() < floors[d] {
                            w[d] = if w[d] < 0 { -floors[d] } else { floors[d] };
                            projections += 1;
                        }
                    }
                }
            }
        }
    }
    (losses, updates, pairs, projections)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn projection_does_not_change_native_predictor() {
        let mut w = initial_weights();
        let mut x = [0i32; DIM];
        x[63] = 40;
        assert_eq!(predict(&w, &x)[0], 40);
        let floor = 320;
        w[0] = floor;
        assert_eq!(predict(&w, &x)[0], 50);
    }
    #[test]
    fn weights_hash_matches_bytes() {
        let a = [256i32; DIM];
        assert_eq!(hash_i32(&a).len(), 64);
    }
}
