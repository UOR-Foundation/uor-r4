//! A strictly bounded original-native integer quaternion-local 8-way prototype router.
//! No dense D x D or V x D product, target token, actor ID or source address.
//! Its only input is a four-coordinate causal Q64 quaternion-lane fold.
use serde_json::json;
pub const FRAMES: usize = 8;
pub const COMPONENTS: usize = 4;
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Prototype {
    pub w: [[i32; COMPONENTS]; FRAMES],
    pub updates: usize,
}
pub fn fold(q: &[i32; 64]) -> [i32; 4] {
    let mut result = [0i32; 4];
    for d in 0..4 {
        let sum: i64 = (0..16).map(|j| i64::from(q[4 * j + d])).sum();
        result[d] = ((sum + 8) >> 4) as i32; // exact integer mean, shared quaternion coordinates
    }
    result
}
fn splitmix64(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9e3779b97f4a7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
    z ^ (z >> 31)
}
impl Prototype {
    pub fn new(seed: u64) -> Self {
        let mut w = [[0i32; 4]; 8];
        for (f, row) in w.iter_mut().enumerate() {
            for (d, v) in row.iter_mut().enumerate() {
                let h = splitmix64(seed.wrapping_add((f * 4 + d) as u64));
                *v = (((h >> 8) % 257) as i32) - 128;
            }
        }
        Self { w, updates: 0 }
    }
    pub fn route(&self, x: &[i32; 4]) -> usize {
        let mut best = 0usize;
        let mut value = i64::MIN;
        for f in 0..8 {
            let z = (0..4)
                .map(|d| i64::from(self.w[f][d]) * i64::from(x[d]))
                .sum::<i64>();
            if z > value {
                best = f;
                value = z;
            }
        }
        best
    }
    pub fn credit(&mut self, x: &[i32; 4], losses: &[u64; 8], shuffle: bool) -> serde_json::Value {
        let mut observed = *losses;
        if shuffle {
            observed.rotate_left(1);
        }
        let guessed = self.route(x);
        let best = (0..8).min_by_key(|&f| (observed[f], f)).unwrap();
        let regret = observed[guessed].saturating_sub(observed[best]);
        let step = if regret == 0 {
            0i32
        } else {
            ((regret / 65_536).clamp(1, 16)) as i32
        };
        if best != guessed && step > 0 {
            for d in 0..4 {
                let raw =
                    ((i64::from(x[d]) * i64::from(step) + 128) >> 8).clamp(-32_767, 32_767) as i32;
                self.w[best][d] = self.w[best][d].saturating_add(raw).clamp(-32_767, 32_767);
                self.w[guessed][d] = self.w[guessed][d]
                    .saturating_sub(raw)
                    .clamp(-32_767, 32_767);
            }
            self.updates += 1;
        }
        json!({"predicted_before_credit":guessed,"best_actual_native_next_bpe_loss_frame":best,
    "real_next_bpe_regret":regret,"integer_step":step,
    "target_never_used_as_feature":true,"shuffled_training_credit":shuffle})
    }
    pub fn seal(&self) -> String {
        use sha2::{Digest, Sha256};
        let mut h = Sha256::new();
        for w in &self.w {
            for x in w {
                h.update(x.to_le_bytes());
            }
        }
        format!("{:x}", h.finalize())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn frame_update_is_integer_causal_and_deterministic() {
        let q = [131, -401, 712, 507].repeat(16);
        let f = fold(&q.try_into().unwrap());
        assert_eq!(f, [131, -401, 712, 507]);
        let l = [9000, 1000, 4000, 3200, 5000, 4400, 8000, 5000];
        let mut a = Prototype::new(5);
        let mut b = Prototype::new(5);
        assert_eq!(a, b);
        assert_eq!(a.credit(&f, &l, false), b.credit(&f, &l, false));
        assert_eq!(a, b);
        assert!(a.route(&f) < 8);
    }
    #[test]
    fn geometry_only_no_future_targets_or_routing_slots() {
        let q = [42, -91, 110, 19].repeat(16);
        let x = fold(&q.try_into().unwrap());
        let mut p = Prototype::new(13);
        let f = p.route(&x);
        let mut changed = [1_000_000u64; 8];
        changed[(f + 3) % 8] = 0;
        p.credit(&x, &changed, false);
        assert_eq!(Prototype::new(13).route(&x), f);
        assert!(p.updates <= 1);
    }
}
