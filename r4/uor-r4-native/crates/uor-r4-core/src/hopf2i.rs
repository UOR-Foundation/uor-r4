use crate::weight_codes::{Hopf2ICodebook, HOPF_2I_COUNT};
use std::collections::VecDeque;

/// Generator count of the 600-cell (`2I ⊂ S³`) Cayley graph (nearest neighbors at angle π/5).
pub const HOPF_2I_GEN_COUNT: usize = 12;

/// Exact Hamilton product of two elements in `(Z[φ])^4` stored as `2 * q = a + b * φ`.
/// Returns exact integer `a, b` of `2 * (q1 * q2)` (zero floats, zero rounding).
#[inline]
pub fn zphi_quat_mul_2x(
    a1: [i8; 4],
    b1: [i8; 4],
    a2: [i8; 4],
    b2: [i8; 4],
) -> ([i8; 4], [i8; 4]) {
    #[inline]
    fn qmul(u: [i32; 4], v: [i32; 4]) -> [i32; 4] {
        [
            u[0] * v[0] - u[1] * v[1] - u[2] * v[2] - u[3] * v[3],
            u[0] * v[1] + u[1] * v[0] + u[2] * v[3] - u[3] * v[2],
            u[0] * v[2] - u[1] * v[3] + u[2] * v[0] + u[3] * v[1],
            u[0] * v[3] + u[1] * v[2] - u[2] * v[1] + u[3] * v[0],
        ]
    }
    let a1i = a1.map(|x| x as i32);
    let b1i = b1.map(|x| x as i32);
    let a2i = a2.map(|x| x as i32);
    let b2i = b2.map(|x| x as i32);

    let a1a2 = qmul(a1i, a2i);
    let b1b2 = qmul(b1i, b2i);
    let a1b2 = qmul(a1i, b2i);
    let b1a2 = qmul(b1i, a2i);

    let mut a_out = [0i8; 4];
    let mut b_out = [0i8; 4];
    for k in 0..4 {
        let num_a = a1a2[k] + b1b2[k];
        let num_b = a1b2[k] + b1a2[k] + b1b2[k];
        debug_assert_eq!(num_a & 1, 0, "4*q_a must be even in Z[phi]");
        debug_assert_eq!(num_b & 1, 0, "4*q_b must be even in Z[phi]");
        a_out[k] = (num_a >> 1) as i8;
        b_out[k] = (num_b >> 1) as i8;
    }
    (a_out, b_out)
}

/// Complete finite-group multiplication table, inverse table, 12-generator 600-cell edges,
/// and exact `120 × 120` Cayley word-metric geodesic distance lookup table on `2I`.
pub struct Hopf2IGroupAlgebra {
    pub identity_idx: u8,
    pub antipode_idx: u8,
    pub mul_table: [[u8; HOPF_2I_COUNT]; HOPF_2I_COUNT],
    pub inv_table: [u8; HOPF_2I_COUNT],
    pub generators_12: [u8; HOPF_2I_GEN_COUNT],
    pub cayley_dist: [[u8; HOPF_2I_COUNT]; HOPF_2I_COUNT],
    pub diameter: u8,
}

impl Hopf2IGroupAlgebra {
    pub fn build(cb: &Hopf2ICodebook) -> Self {
        let find_idx = |a: [i8; 4], b: [i8; 4]| -> u8 {
            (0..HOPF_2I_COUNT)
                .find(|&j| cb.z_phi_a[j] == a && cb.z_phi_b[j] == b)
                .expect("2I must be closed under Z[phi] Hamilton product") as u8
        };

        let identity_idx = find_idx([2, 0, 0, 0], [0, 0, 0, 0]);
        let antipode_idx = find_idx([-2, 0, 0, 0], [0, 0, 0, 0]);

        let mut mul_table = [[0u8; HOPF_2I_COUNT]; HOPF_2I_COUNT];
        for i in 0..HOPF_2I_COUNT {
            for j in 0..HOPF_2I_COUNT {
                let (ao, bo) = zphi_quat_mul_2x(
                    cb.z_phi_a[i],
                    cb.z_phi_b[i],
                    cb.z_phi_a[j],
                    cb.z_phi_b[j],
                );
                mul_table[i][j] = find_idx(ao, bo);
            }
        }

        let mut inv_table = [0u8; HOPF_2I_COUNT];
        for i in 0..HOPF_2I_COUNT {
            let ca = [
                cb.z_phi_a[i][0],
                -cb.z_phi_a[i][1],
                -cb.z_phi_a[i][2],
                -cb.z_phi_a[i][3],
            ];
            let cb_v = [
                cb.z_phi_b[i][0],
                -cb.z_phi_b[i][1],
                -cb.z_phi_b[i][2],
                -cb.z_phi_b[i][3],
            ];
            inv_table[i] = find_idx(ca, cb_v);
        }

        // The 12 nearest neighbors of identity (real part = phi/2 -> a[0]=0, b[0]=1)
        let mut gens = Vec::with_capacity(HOPF_2I_GEN_COUNT);
        for i in 0..HOPF_2I_COUNT {
            if cb.z_phi_a[i][0] == 0 && cb.z_phi_b[i][0] == 1 {
                gens.push(i as u8);
            }
        }
        assert_eq!(
            gens.len(),
            HOPF_2I_GEN_COUNT,
            "600-cell identity must have exact 12 generators at angle pi/5"
        );
        let mut generators_12 = [0u8; HOPF_2I_GEN_COUNT];
        generators_12.copy_from_slice(&gens);

        // Exact BFS from identity using the 12 symmetric generators; bi-invariance fills all pairs.
        let mut dist_from_id = [u8::MAX; HOPF_2I_COUNT];
        let mut queue = VecDeque::new();
        dist_from_id[identity_idx as usize] = 0;
        queue.push_back(identity_idx);
        while let Some(u) = queue.pop_front() {
            let du = dist_from_id[u as usize];
            for &g in &generators_12 {
                let v = mul_table[u as usize][g as usize];
                if dist_from_id[v as usize] == u8::MAX {
                    dist_from_id[v as usize] = du + 1;
                    queue.push_back(v);
                }
            }
        }
        let diameter = dist_from_id.iter().copied().fold(0, u8::max);
        assert!(
            dist_from_id.iter().all(|&d| d != u8::MAX),
            "600-cell Cayley graph must be connected"
        );

        let mut cayley_dist = [[0u8; HOPF_2I_COUNT]; HOPF_2I_COUNT];
        for a in 0..HOPF_2I_COUNT {
            let a_inv = inv_table[a] as usize;
            for b in 0..HOPF_2I_COUNT {
                let rel = mul_table[a_inv][b] as usize;
                cayley_dist[a][b] = dist_from_id[rel];
            }
        }

        Self {
            identity_idx,
            antipode_idx,
            mul_table,
            inv_table,
            generators_12,
            cayley_dist,
            diameter,
        }
    }

    #[inline]
    pub fn geodesic_distance(&self, a: u8, b: u8) -> u8 {
        self.cayley_dist[a as usize][b as usize]
    }

    #[inline]
    pub fn cayley_hop_neighbors(&self, idx: u8) -> [u8; HOPF_2I_GEN_COUNT] {
        let mut out = [0u8; HOPF_2I_GEN_COUNT];
        for (k, &g) in self.generators_12.iter().enumerate() {
            out[k] = self.mul_table[idx as usize][g as usize];
        }
        out
    }
}
