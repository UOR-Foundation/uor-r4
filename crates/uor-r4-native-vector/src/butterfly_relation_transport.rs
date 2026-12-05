//! AR027: opt-in 64-dimensional native-integer geometric transport of Q/K.
//! Historical UORBFY04 codec deliberately does not serialize this research sidecar.
//! Input-conditioned semantics must still be learned by the original WQ/WK paths.
use crate::butterfly_rotor::ACT_CLAMP;

pub const RELATION_PAIRS: usize = 32;
const ONE: i64 = 32768;
const HALF: i64 = 16384;

/// Each parameter is a signed Q15 Cayley half-angle for a plane in 64D.
/// Applying opposite signed rotations to queries and physical keys makes their
/// original integer dot scores non-invariant while preserving all coordinates.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RelationTransport {
    pub half_angles_q15: [i16; RELATION_PAIRS],
}

impl Default for RelationTransport {
    fn default() -> Self {
        Self {
            half_angles_q15: [0; RELATION_PAIRS],
        }
    }
}

impl RelationTransport {
    pub fn new(half_angles_q15: [i16; RELATION_PAIRS]) -> crate::Result<Self> {
        if half_angles_q15.iter().any(|&x| i32::from(x).abs() > 8192) {
            return Err(crate::Error::Invalid(
                "AR027 half angle exceeds research bound 8192 Q15".to_string(),
            ));
        }
        Ok(Self { half_angles_q15 })
    }

    /// Cayley rational orthogonal rotation in the plane, rounded only on output.
    /// In the exact real model c²+s² = 1, c=(1-t²)/(1+t²), s=2t/(1+t²).
    pub fn coefficients_q15(&self, pair: usize, direction: i32) -> (i64, i64) {
        let t = i64::from(self.half_angles_q15[pair]) * i64::from(direction);
        if t == 0 {
            return (ONE, 0);
        }
        let t2 = t * t;
        let denom = ONE * ONE + t2;
        let cos = (ONE * (ONE * ONE - t2) + denom / 2) / denom;
        let sine_num = 2 * ONE * ONE * t;
        let sine = if sine_num >= 0 {
            (sine_num + denom / 2) / denom
        } else {
            -((-sine_num + denom / 2) / denom)
        };
        (cos, sine)
    }

    /// No coordinate drops, no softmax, no dense matrix multiplication.
    pub fn apply_head(&self, raw: &[i32; 64], direction: i32) -> [i32; 64] {
        let mut out = [0i32; 64];
        for p in 0..RELATION_PAIRS {
            let x = i64::from(raw[2 * p]);
            let y = i64::from(raw[2 * p + 1]);
            let (c, s) = self.coefficients_q15(p, direction);
            let a =
                ((c * x - s * y + HALF) >> 15).clamp(-i64::from(ACT_CLAMP), i64::from(ACT_CLAMP));
            let b =
                ((s * x + c * y + HALF) >> 15).clamp(-i64::from(ACT_CLAMP), i64::from(ACT_CLAMP));
            out[2 * p] = a as i32;
            out[2 * p + 1] = b as i32;
        }
        out
    }

    pub fn apply_heads(&self, values: &mut [i32], direction: i32) {
        for head in values.chunks_exact_mut(64) {
            let mut source = [0i32; 64];
            source.copy_from_slice(head);
            head.copy_from_slice(&self.apply_head(&source, direction));
        }
    }

    /// Straight-through integer adjoint: transpose of quantized rotation for
    /// input, central finite difference over theta±32 for angular parameters.
    /// Angle gradient is an explicit surrogate of the piecewise-rounding map,
    /// not a differentiable exact gradient through integer rounding or top-k.
    pub fn backward_head(
        &self,
        raw: &[i32; 64],
        output_adjoint: &[i32; 64],
        direction: i32,
        theta_grad: &mut [i64; RELATION_PAIRS],
    ) -> [i32; 64] {
        let mut input_adjoint = [0i32; 64];
        for pair in 0..RELATION_PAIRS {
            let (c, s) = self.coefficients_q15(pair, direction);
            let dx = i64::from(output_adjoint[2 * pair]);
            let dy = i64::from(output_adjoint[2 * pair + 1]);
            input_adjoint[2 * pair] = ((c * dx + s * dy + HALF) >> 15)
                .clamp(-i64::from(ACT_CLAMP), i64::from(ACT_CLAMP))
                as i32;
            input_adjoint[2 * pair + 1] = ((-s * dx + c * dy + HALF) >> 15)
                .clamp(-i64::from(ACT_CLAMP), i64::from(ACT_CLAMP))
                as i32;

            let at = i32::from(self.half_angles_q15[pair]);
            // Central-difference derivative in the half-angle integer unit.
            let up = (at + 32).clamp(-8192, 8192) as i16;
            let down = (at - 32).clamp(-8192, 8192) as i16;
            if up == down {
                continue;
            }
            let mut perturbed = self.clone();
            perturbed.half_angles_q15[pair] = up;
            let result_up = perturbed.apply_head(raw, direction);
            perturbed.half_angles_q15[pair] = down;
            let result_down = perturbed.apply_head(raw, direction);
            let dx_dtheta = i64::from(result_up[2 * pair]) - i64::from(result_down[2 * pair]);
            let dy_dtheta =
                i64::from(result_up[2 * pair + 1]) - i64::from(result_down[2 * pair + 1]);
            let numerator = i64::from(output_adjoint[2 * pair]) * dx_dtheta
                + i64::from(output_adjoint[2 * pair + 1]) * dy_dtheta;
            theta_grad[pair] += numerator / i64::from(i32::from(up) - i32::from(down));
        }
        input_adjoint
    }

    pub fn backward_heads(
        &self,
        raw: &[i32],
        grad: &mut [i32],
        direction: i32,
        theta_grad: &mut [i64; RELATION_PAIRS],
    ) {
        for (input, g) in raw.chunks_exact(64).zip(grad.chunks_exact_mut(64)) {
            let mut source = [0i32; 64];
            let mut adj = [0i32; 64];
            source.copy_from_slice(input);
            adj.copy_from_slice(g);
            g.copy_from_slice(&self.backward_head(&source, &adj, direction, theta_grad));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_identity_over_64_dimensions() {
        let t = RelationTransport::default();
        let x = std::array::from_fn(|i| (i as i32 - 31) * 5371);
        assert_eq!(t.apply_head(&x, 1), x);
        assert_eq!(t.apply_head(&x, -1), x);
    }

    #[test]
    fn opposite_orientations_are_nontrivial_and_nearly_reversible() {
        let mut a = [0; 32];
        a[0] = 4096;
        a[1] = -2048;
        let t = RelationTransport::new(a).unwrap();
        let mut v = [0i32; 64];
        v[0] = 14000;
        v[1] = 9000;
        v[2] = -10000;
        v[3] = 7000;
        let q = t.apply_head(&v, 1);
        let k = t.apply_head(&v, -1);
        assert_ne!(q, k);
        let restored = t.apply_head(&q, -1);
        assert!(v.iter().zip(restored).all(|(a, b)| a.abs_diff(b) <= 2));
    }

    #[test]
    fn reject_angle_over_bound_and_zero_adjoint() {
        let mut a = [0; 32];
        a[0] = 8193;
        assert!(RelationTransport::new(a).is_err());
        let t = RelationTransport::default();
        let v = [3000i32; 64];
        let mut grad = [0; 32];
        let back = t.backward_head(&v, &[0; 64], 1, &mut grad);
        assert_eq!(back, [0; 64]);
        assert_eq!(grad, [0; 32]);
    }
}
