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
    /// AR027b opt-in per-plane local conditioning over native Q/K coordinates.
    /// No actor IDs, source-address oracle or future-token inputs.
    pub local_conditioner: Option<[[i16; 2]; RELATION_PAIRS]>,
    /// AR027e bounded fixed-degree pre-rotation neighbor coupling. None preserves legacy.
    /// Fixed stride is a topology control, never a source-address or actor lookup.
    pub cross_plane_stride: Option<usize>,
}

impl Default for RelationTransport {
    fn default() -> Self {
        Self {
            half_angles_q15: [0; RELATION_PAIRS],
            local_conditioner: None,
            cross_plane_stride: None,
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
        Ok(Self { half_angles_q15, local_conditioner: None, cross_plane_stride: None })
    }

    pub fn enable_local_conditioner(&mut self) -> crate::Result<()> {
        if self.local_conditioner.is_some() {
            return Err(crate::Error::Invalid("local relation conditioner already enabled".into()));
        }
        self.local_conditioner = Some([[0; 2]; RELATION_PAIRS]);
        Ok(())
    }

    /// Enable fixed-degree ring Laplacian transport. Only experimentally frozen strides.
    pub fn enable_cross_plane_coupling(&mut self, stride: usize) -> crate::Result<()> {
        if !matches!(stride, 1 | 7) || self.cross_plane_stride.is_some() {
            return Err(crate::Error::Invalid(
                "AR027e requires unused fixed plane stride 1 or 7".into()));
        }
        self.cross_plane_stride = Some(stride);
        Ok(())
    }

    const COUPLE_SHIFT: u32 = 2;

    /// Integer T_s = I + L_s/4 with output clamp; fixed two neighbors per plane.
    fn cross_plane_forward(raw: &[i32;64], stride: usize) -> [i32;64] {
        let limit = i64::from(ACT_CLAMP);
        std::array::from_fn(|i| {
            let p = i/2;
            let j = i%2;
            let x = i64::from(raw[i]);
            let prev = i64::from(raw[2*((p+RELATION_PAIRS-stride)%RELATION_PAIRS)+j]);
            let next = i64::from(raw[2*((p+stride)%RELATION_PAIRS)+j]);
            let lap = 2*x-prev-next;
            (x + (lap >> Self::COUPLE_SHIFT)).clamp(-limit,limit) as i32
        })
    }

    /// Clipping-aware symmetric straight-through adjoint of I+L_s/4.
    /// Rounding and hard top-k are explicitly NOT treated as smooth.
    fn cross_plane_backward(raw: &[i32;64], outgoing: &[i32;64], stride: usize) -> [i32;64] {
        let limit = i64::from(ACT_CLAMP);
        let clipped = std::array::from_fn::<i64,64,_>(|i| {
            let p = i/2;
            let j = i%2;
            let x = i64::from(raw[i]);
            let prev = i64::from(raw[2*((p+RELATION_PAIRS-stride)%RELATION_PAIRS)+j]);
            let next = i64::from(raw[2*((p+stride)%RELATION_PAIRS)+j]);
            let projected = x + ((2*x-prev-next)>>Self::COUPLE_SHIFT);
            if projected.abs() >= limit {0} else {i64::from(outgoing[i])}
        });
        std::array::from_fn(|i| {
            let p = i/2;
            let j = i%2;
            let a = clipped[i];
            let prev = clipped[2*((p+RELATION_PAIRS-stride)%RELATION_PAIRS)+j];
            let next = clipped[2*((p+stride)%RELATION_PAIRS)+j];
            (a + ((2*a-prev-next)>>Self::COUPLE_SHIFT)).clamp(-limit,limit) as i32
        })
    }

    /// Current (causal) original projected state supplies each plane's angle.
    /// Normalized by two Q15 scales (>>17) so the small integer gradient step
    /// can be evaluated without dense runtime matmul.
    pub fn conditioned_angle(&self, pair: usize, x: i32, y: i32) -> i16 {
        let mut theta = i64::from(self.half_angles_q15[pair]);
        if let Some(weights) = &self.local_conditioner {
            theta += (i64::from(weights[pair][0]) * i64::from(x)
                + i64::from(weights[pair][1]) * i64::from(y)) >> 17;
        }
        theta.clamp(-8192, 8192) as i16
    }

    pub fn coefficients_for_q15_angle(half_angle: i16, direction: i32) -> (i64, i64) {
        let t = i64::from(half_angle) * i64::from(direction);
        if t == 0 { return (ONE, 0); }
        let t2 = t * t;
        let denom = ONE * ONE + t2;
        let cos = (ONE * (ONE * ONE - t2) + denom / 2) / denom;
        let sine_num = 2 * ONE * ONE * t;
        let sine = if sine_num >= 0 {
            (sine_num + denom / 2) / denom
        } else { -((-sine_num + denom / 2) / denom) };
        (cos, sine)
    }

    /// Cayley rational orthogonal rotation in the plane, rounded only on output.
    /// In the exact real model c²+s² = 1, c=(1-t²)/(1+t²), s=2t/(1+t²).
    pub fn coefficients_q15(&self, pair: usize, direction: i32) -> (i64, i64) {
        Self::coefficients_for_q15_angle(self.half_angles_q15[pair], direction)
    }

    /// No coordinate drops, no normalized exponential, no dense matrix multiplication.
    pub fn apply_head(&self, raw: &[i32; 64], direction: i32) -> [i32; 64] {
        let coupled;
        let raw = if let Some(stride) = self.cross_plane_stride {
            coupled = Self::cross_plane_forward(raw, stride);
            &coupled
        } else { raw };
        let mut out = [0i32; 64];
        for p in 0..RELATION_PAIRS {
            let x = i64::from(raw[2 * p]);
            let y = i64::from(raw[2 * p + 1]);
            let angle = self.conditioned_angle(p, raw[2*p], raw[2*p+1]);
            let (c, s) = Self::coefficients_for_q15_angle(angle, direction);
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
    /// input plus conditioning chain term, analytic Cayley angular surrogate.
    /// Angle gradient is an explicit surrogate of the piecewise-rounding map,
    /// not a differentiable exact gradient through integer rounding or top-k.
    pub fn backward_head(
        &self,
        raw: &[i32; 64],
        output_adjoint: &[i32; 64],
        direction: i32,
        theta_grad: &mut [i64; RELATION_PAIRS],
    ) -> [i32; 64] {
        let original_raw = raw;
        let coupled;
        let inner_raw = if let Some(stride) = self.cross_plane_stride {
            coupled = Self::cross_plane_forward(raw,stride);
            &coupled
        } else { raw };
        let raw = inner_raw;
        let mut input_adjoint = [0i32; 64];
        for pair in 0..RELATION_PAIRS {
            let (c, s) = Self::coefficients_for_q15_angle(
                self.conditioned_angle(pair, raw[2*pair], raw[2*pair+1]), direction);
            let mut dx = i64::from(output_adjoint[2 * pair]);
            let mut dy = i64::from(output_adjoint[2 * pair + 1]);
            let px = i64::from(raw[2*pair]);
            let py = i64::from(raw[2*pair+1]);
            let lim = i64::from(ACT_CLAMP);
            if ((c*px-s*py+HALF)>>15).abs() >= lim { dx=0; }
            if ((s*px+c*py+HALF)>>15).abs() >= lim { dy=0; }
            input_adjoint[2 * pair] = ((c * dx + s * dy + HALF) >> 15)
                .clamp(-i64::from(ACT_CLAMP), i64::from(ACT_CLAMP))
                as i32;
            input_adjoint[2 * pair + 1] = ((-s * dx + c * dy + HALF) >> 15)
                .clamp(-i64::from(ACT_CLAMP), i64::from(ACT_CLAMP))
                as i32;

            let at = i32::from(self.half_angles_q15[pair]);
            // Analytic straight-through derivative in integer half-angle units.
            let x = i64::from(raw[2*pair]);
            let y = i64::from(raw[2*pair+1]);
            let offset = self.local_conditioner.as_ref().map_or(0, |w|
                (i64::from(w[pair][0])*x+i64::from(w[pair][1])*y)>>17);
            let t = i64::from(self.conditioned_angle(pair, x as i32, y as i32));
            let active = i64::from(at)+offset;
            let zx = (c*x-s*y+HALF)>>15;
            let zy = (s*x+c*y+HALF)>>15;
            let limit = i64::from(ACT_CLAMP);
            let gx = if zx.abs() < limit {dx} else {0};
            let gy = if zy.abs() < limit {dy} else {0};
            let numerator = 2*i128::from(ONE)*i128::from(direction)*
                (i128::from(gy)*i128::from(zx)-i128::from(gx)*i128::from(zy) );
            let local_angle_grad = if active.abs() >= 8192 {0} else {
                (numerator / i128::from(ONE*ONE+t*t)) as i64
            };
            theta_grad[pair] += local_angle_grad;
            // Straight-through chain term for the input-conditioned angle.
            // Accumulate before clipping; wide intermediate avoids overflow.
            if let Some(w) = &self.local_conditioner {
                let limit = i64::from(ACT_CLAMP);
                for (j, direct) in [(0, (c*dx+s*dy+HALF)>>15),
                                    (1, (-s*dx+c*dy+HALF)>>15)] {
                    let chain = ((i128::from(local_angle_grad)
                        * i128::from(w[pair][j])) >> 17) as i64;
                    input_adjoint[2*pair+j] = (direct+chain).clamp(-limit,limit) as i32;
                }
            }

        }
        if let Some(stride) = self.cross_plane_stride {
            Self::cross_plane_backward(original_raw, &input_adjoint, stride)
        } else { input_adjoint }
    }

    pub fn backward_heads_conditioned(
        &self, raw: &[i32], grad: &mut [i32], direction: i32,
        theta_grad: &mut [i64; RELATION_PAIRS],
        conditioner_grad: &mut [[i64; 2]; RELATION_PAIRS],
    ) {
        for (input, g) in raw.chunks_exact(64).zip(grad.chunks_exact_mut(64)) {
            let mut source = [0i32;64];
            let mut adj = [0i32;64];
            source.copy_from_slice(input);
            adj.copy_from_slice(g);
            let mut local=[0i64; RELATION_PAIRS];
            g.copy_from_slice(&self.backward_head(&source, &adj, direction, &mut local));
            let conditioned = self.cross_plane_stride
                .map(|stride|Self::cross_plane_forward(&source,stride))
                .unwrap_or(source);
            for pair in 0..RELATION_PAIRS {
                theta_grad[pair] += local[pair];
                conditioner_grad[pair][0] += (local[pair] * i64::from(conditioned[2*pair])) >> 17;
                conditioner_grad[pair][1] += (local[pair] * i64::from(conditioned[2*pair+1])) >> 17;
            }
        }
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
mod ar027e_tests {
    use super::*;
    #[test]
    fn disabled_transport_exact_legacy() {
        let raw=std::array::from_fn(|i|(i as i32-31)*103);
        let plain=RelationTransport::default();
        assert_eq!(plain.cross_plane_stride,None);
        assert_eq!(plain.apply_head(&raw,1),raw);
        assert_eq!(plain.apply_head(&raw,-1),raw);
    }
    #[test]
    fn constant_and_alternating_modes() {
        let x=[1234i32;64];
        assert_eq!(RelationTransport::cross_plane_forward(&x,1),x);
        let v=std::array::from_fn(|i|if i/2%2==0 {1000} else {-1000});
        assert_eq!(RelationTransport::cross_plane_forward(&v,1),v.map(|x|2*x));
        assert_eq!(RelationTransport::cross_plane_forward(&v,7),v.map(|x|2*x));
    }
    #[test]
    fn fixed_degree_and_bounds() {
        let mut t=RelationTransport::default();
        assert!(t.enable_cross_plane_coupling(0).is_err());
        t.enable_cross_plane_coupling(1).unwrap();
        assert!(t.enable_cross_plane_coupling(7).is_err());
        let raw=std::array::from_fn(|i|if i%2==0 {ACT_CLAMP} else {-ACT_CLAMP});
        assert!(t.apply_head(&raw,1).iter().all(|v|v.abs()<=ACT_CLAMP));
    }
    #[test]
    fn integer_adjoint_finite_difference_sign_and_clamp() {
        let mut t=RelationTransport::default();
        t.enable_cross_plane_coupling(1).unwrap();
        let mut raw=[0i32;64];
        raw[0]=4000;raw[2]=-1500;raw[62]=1600;
        let mut cot=[0i32;64];cot[0]=1000;cot[2]=400;
        let mut th=[0i64;32];
        let adj=t.backward_head(&raw,&cot,1,&mut th);
        let objective=|x:&[i32;64]| {
            let y=t.apply_head(x,1);
            y.iter().zip(cot.iter()).map(|(&a,&g)|i64::from(a)*i64::from(g)).sum::<i64>()
        };
        let mut plus=raw;plus[0]+=32;
        let mut minus=raw;minus[0]-=32;
        assert_eq!((objective(&plus)-objective(&minus)).signum(),
            i64::from(adj[0]).signum());
        assert_ne!(adj[2],0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Post-native-run arithmetic robustness test; no experimental retraining.
    #[test]
    fn ar027b_local_conditioning_adjoint_matches_integer_finite_difference_sign() {
        let mut transport=RelationTransport::default();
        transport.enable_local_conditioner().unwrap();
        let mut raw=[0i32; 64];
        raw[0]=34_000; raw[1]=19_000;
        let mut adj=[0i32; 64];
        adj[0]=45_000; adj[1]=-20_000;
        let mut theta=[0i64;RELATION_PAIRS];
        let mut weights=[[0i64;2];RELATION_PAIRS];
        let mut out=adj;
        transport.backward_heads_conditioned(&raw,&mut out,1,&mut theta,&mut weights);
        assert_ne!(weights[0][0],0);
        let mut plus=transport.clone();
        let mut minus=transport.clone();
        plus.local_conditioner.as_mut().unwrap()[0][0]=128;
        minus.local_conditioner.as_mut().unwrap()[0][0]=-128;
        let score=|t:&RelationTransport| {
            let y=t.apply_head(&raw,1);
            i64::from(y[0])*i64::from(adj[0]) + i64::from(y[1])*i64::from(adj[1])
        };
        let empirical=score(&plus)-score(&minus);
        assert_ne!(empirical,0);
        assert_eq!(empirical.signum(),weights[0][0].signum());
    }

    #[test]
    fn ar027b_zero_conditioner_identical_and_causal_nonlinearity() {
        let mut original=RelationTransport::new([0;RELATION_PAIRS]).unwrap();
        let v=std::array::from_fn(|i|(i as i32-30)*5371);
        let old=original.apply_head(&v,1);
        original.enable_local_conditioner().unwrap();
        assert_eq!(old,original.apply_head(&v,1));
        let t=original.local_conditioner.as_mut().unwrap();
        t[0]=[1024,-1024];
        let changed=original.apply_head(&v,1);
        assert_ne!(old,changed);
        let mut alternate=v;
        alternate[0]=-alternate[0];
        assert_ne!(original.conditioned_angle(0,v[0],v[1]),
                   original.conditioned_angle(0,alternate[0],alternate[1]));
        assert_eq!(original.apply_head(&v,1),changed);
        assert!(original.enable_local_conditioner().is_err());
    }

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
#[test]
fn conditioned_input_adjoint() {
    use super::*;
    for direction in [-1,1] {
        let mut t=RelationTransport::default();
        t.enable_local_conditioner().unwrap();
        t.local_conditioner.as_mut().unwrap()[0]=[8192,-4096];
        let mut x=[0;64]; x[0]=34000; x[1]=19000;
        let mut g=[0;64]; g[0]=45000; g[1]=-20000;
        let mut a=[0;32];
        let pred=t.backward_head(&x,&g,direction,&mut a);
        let score=|v:&[i32;64]| {let y=t.apply_head(v,direction); i64::from(y[0])*45000-i64::from(y[1])*20000};
        for j in 0..2 {
            let mut u=x; let mut l=x; u[j]+=256; l[j]-=256;
            let fd=(score(&u)-score(&l))/512;
            println!("dir={direction} axis={j} predicted={} finite_difference={fd}",pred[j]);
            assert!((i64::from(pred[j])-fd).abs() < 500);
        }
    }
}
#[test]
fn saturated_angle_chain_is_zero() {
use super::*;
for sign in [-1,1] {for direction in [-1,1] {
let mut t=RelationTransport::default();
t.local_conditioner=Some([[8192,0];32]);
let mut x=[0;64]; x[0]=sign*300000;
let mut g=[0;64]; g[0]=45000;g[1]=-20000;
let mut a=[0;32]; let pred=t.backward_head(&x,&g,direction,&mut a);
assert_eq!(a[0],0);
let mut fixed=RelationTransport::default();fixed.half_angles_q15[0]=sign as i16*8192;
assert_eq!(pred,fixed.backward_head(&x,&g,direction,&mut [0;32]));
}}
}

#[test]
fn randomized_interior() {
use super::*;
let mut seed=123456789u64;
let mut rand=|n:i32| {seed=seed.wrapping_mul(6364136223846793005).wrapping_add(1); ((seed>>32)%(2*n+1) as u64) as i32-n};
let mut maxerr=0f64;let mut sum=0f64;let mut count=0;let mut failures=0;
for _ in 0..1000 {
let mut t=RelationTransport::default();t.half_angles_q15[0]=rand(4000) as i16;
let mut w=[[0;2];32];w[0]=[rand(4096) as i16,rand(4096) as i16];t.local_conditioner=Some(w);
let mut x=[0;64];x[0]=rand(100000);x[1]=rand(100000);
let mut g=[0;64];g[0]=rand(100000);g[1]=rand(100000);
for dir in [-1,1] {
let pred=t.backward_head(&x,&g,dir,&mut [0;32]);
let score=|v:&[i32;64]|{let y=t.apply_head(v,dir);i64::from(y[0])*i64::from(g[0])+i64::from(y[1])*i64::from(g[1])};
for j in 0..2 {let mut u=x;let mut l=x;u[j]+=512;l[j]-=512;let fd=(score(&u)-score(&l))/1024;
let scale=(i64::from(g[0]).abs()+i64::from(g[1]).abs()).max(1) as f64;
let e=(i64::from(pred[j])-fd).abs() as f64/scale;maxerr=maxerr.max(e);sum+=e;count+=1;if e>0.02 {failures+=1;}
}
}}
println!("samples={count} max_normalized_error={maxerr} mean={} failures={failures}",sum/count as f64);assert_eq!(failures,0);
}
#[test]
fn output_clipping_probe(){
use super::*;
let mut t=RelationTransport::default();t.half_angles_q15[0]=4096;
let mut x=[0;64];x[0]=4194304;x[1]=-4194304;
let mut g=[0;64];g[0]=10000;
let y=t.apply_head(&x,1);assert_eq!(y[0],4194304);
let pred=t.backward_head(&x,&g,1,&mut [0;32]);println!("clipped output upstream={:?}",&pred[..2]);assert_eq!(&pred[..2],&[0,0]);
}

}
