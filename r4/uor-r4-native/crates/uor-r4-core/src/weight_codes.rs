pub const E8_ROOT_COUNT: usize = 240;
pub const E8_ZERO_INDEX: u8 = 240;
pub const E8_TYPE_A_COUNT: usize = 112;
pub const E8_TYPE_B_COUNT: usize = 128;

pub const HOPF_2I_COUNT: usize = 120;
pub const HOPF_BASE_COUNT: usize = 30;
pub const HOPF_FIBER_COUNT: usize = 4;

/// Canonical 240-root E8 codebook.
pub struct E8RootTable {
    /// 240 x 8 entries in 2x integer units: {-2, -1, 0, +1, +2}. Actual root = val / 2.
    pub roots_2x: [[i8; 8]; E8_ROOT_COUNT],
    /// Type A sparse index lookup: (i, j, sign_i, sign_j) for indices 0..112.
    pub type_a_pairs: [(u8, u8, i8, i8); E8_TYPE_A_COUNT],
}

impl E8RootTable {
    pub fn build() -> Self {
        let mut roots_2x = [[0i8; 8]; E8_ROOT_COUNT];
        let mut type_a_pairs = [(0u8, 0u8, 0i8, 0i8); E8_TYPE_A_COUNT];

        // Type A: 112 roots of (±1, ±1, 0^6) -> 2x units (±2, ±2, 0^6)
        let mut idx = 0usize;
        for i in 0..8usize {
            for j in (i + 1)..8usize {
                for s in 0..4usize {
                    let si: i8 = if (s & 2) == 0 { 1 } else { -1 };
                    let sj: i8 = if (s & 1) == 0 { 1 } else { -1 };
                    roots_2x[idx][i] = si * 2;
                    roots_2x[idx][j] = sj * 2;
                    type_a_pairs[idx] = (i as u8, j as u8, si, sj);
                    idx += 1;
                }
            }
        }

        // Type B: 128 roots of (±1/2)^8 with even number of negative entries -> 2x units (±1)^8
        for mask7 in 0..E8_TYPE_B_COUNT {
            let mut neg_count = 0usize;
            let row = &mut roots_2x[E8_TYPE_A_COUNT + mask7];
            for k in 0..7usize {
                let neg = ((mask7 >> k) & 1) == 1;
                if neg {
                    neg_count += 1;
                }
                row[k] = if neg { -1 } else { 1 };
            }
            row[7] = if (neg_count & 1) == 1 { -1 } else { 1 };
        }

        Self {
            roots_2x,
            type_a_pairs,
        }
    }

    /// Exact add-only integer dot product returning `2 * (r · x)` using ONLY adds, subs, and shifts.
    #[inline]
    pub fn dot_2x_add_only(&self, root_idx: u8, x: &[i32; 8]) -> i64 {
        let idx = root_idx as usize;
        if idx >= E8_ROOT_COUNT {
            return 0;
        }
        if idx < E8_TYPE_A_COUNT {
            let (i, j, si, sj) = self.type_a_pairs[idx];
            let a = if si > 0 { x[i as usize] as i64 } else { -(x[i as usize] as i64) };
            let b = if sj > 0 { x[j as usize] as i64 } else { -(x[j as usize] as i64) };
            return (a + b) << 1;
        }
        let r = &self.roots_2x[idx];
        let mut acc: i64 = 0;
        for k in 0..8 {
            acc += if r[k] > 0 { x[k] as i64 } else { -(x[k] as i64) };
        }
        acc
    }
}

/// Canonical 120-icosian 2I (H4 / 600-cell) codebook over Z[phi] with exact 30 x 4 Hopf cosets.
pub struct Hopf2ICodebook {
    pub z_phi_a: [[i8; 4]; HOPF_2I_COUNT],
    pub z_phi_b: [[i8; 4]; HOPF_2I_COUNT],
    pub base_idx: [u8; HOPF_2I_COUNT],
    pub fiber_idx: [u8; HOPF_2I_COUNT],
    pub coset_table: [[u8; HOPF_FIBER_COUNT]; HOPF_BASE_COUNT],
}

const EVEN_PERMS_4: [[usize; 4]; 12] = [
    [0, 1, 2, 3],
    [0, 2, 3, 1],
    [0, 3, 1, 2],
    [1, 0, 3, 2],
    [1, 2, 0, 3],
    [1, 3, 2, 0],
    [2, 0, 1, 3],
    [2, 1, 3, 0],
    [2, 3, 0, 1],
    [3, 0, 2, 1],
    [3, 1, 0, 2],
    [3, 2, 1, 0],
];

#[inline]
fn right_mul_c4(v: [i8; 4], phase: usize) -> [i8; 4] {
    let [w, x, y, z] = v;
    match phase {
        0 => [w, x, y, z],
        1 => [-x, w, z, -y],
        2 => [-w, -x, -y, -z],
        _ => [x, -w, -z, y],
    }
}

impl Hopf2ICodebook {
    pub fn build() -> Self {
        let mut z_phi_a = [[0i8; 4]; HOPF_2I_COUNT];
        let mut z_phi_b = [[0i8; 4]; HOPF_2I_COUNT];
        let mut count = 0usize;

        let mut push = |a: [i8; 4], b: [i8; 4]| {
            for k in 0..count {
                if z_phi_a[k] == a && z_phi_b[k] == b {
                    return;
                }
            }
            z_phi_a[count] = a;
            z_phi_b[count] = b;
            count += 1;
        };

        // 8 axis quaternions
        for axis in 0..4 {
            for s in [1i8, -1i8] {
                let mut a = [0i8; 4];
                a[axis] = s * 2;
                push(a, [0; 4]);
            }
        }
        // 16 half-integer quaternions
        for mask in 0..16u8 {
            let a = [
                if (mask & 1) != 0 { -1 } else { 1 },
                if (mask & 2) != 0 { -1 } else { 1 },
                if (mask & 4) != 0 { -1 } else { 1 },
                if (mask & 8) != 0 { -1 } else { 1 },
            ];
            push(a, [0; 4]);
        }
        // 96 golden quaternions
        for perm in EVEN_PERMS_4 {
            for sm in 0..8u8 {
                let s0: i8 = if (sm & 1) != 0 { -1 } else { 1 };
                let s1: i8 = if (sm & 2) != 0 { -1 } else { 1 };
                let s2: i8 = if (sm & 4) != 0 { -1 } else { 1 };
                let base_a = [0i8, s1, -s2, 0];
                let base_b = [s0, 0, s2, 0];
                let mut a = [0i8; 4];
                let mut b = [0i8; 4];
                for k in 0..4 {
                    a[perm[k]] = base_a[k];
                    b[perm[k]] = base_b[k];
                }
                push(a, b);
            }
        }
        assert_eq!(count, HOPF_2I_COUNT);

        // The 30 left cosets q C4 each contain four right products q, qi, -q, -qi.
        let mut visited = [false; HOPF_2I_COUNT];
        let mut base_idx = [0u8; HOPF_2I_COUNT];
        let mut fiber_idx = [0u8; HOPF_2I_COUNT];
        let mut coset_table = [[0u8; HOPF_FIBER_COUNT]; HOPF_BASE_COUNT];
        let mut next_base = 0usize;

        for i in 0..HOPF_2I_COUNT {
            if visited[i] {
                continue;
            }
            let b_id = next_base;
            next_base += 1;
            for ph in 0..HOPF_FIBER_COUNT {
                let ar = right_mul_c4(z_phi_a[i], ph);
                let br = right_mul_c4(z_phi_b[i], ph);
                let target = (0..HOPF_2I_COUNT)
                    .find(|&j| z_phi_a[j] == ar && z_phi_b[j] == br)
                    .expect("2I must be closed under C4 right multiplication");
                visited[target] = true;
                base_idx[target] = b_id as u8;
                fiber_idx[target] = ph as u8;
                coset_table[b_id][ph] = target as u8;
            }
        }
        assert_eq!(next_base, HOPF_BASE_COUNT);

        Self {
            z_phi_a,
            z_phi_b,
            base_idx,
            fiber_idx,
            coset_table,
        }
    }

    /// Return (a, b) in Z[φ] with 2(q·x) = a + bφ.
    #[inline]
    pub fn dot_2x_zphi_add_only(&self, idx: u8, x: &[i32; 4]) -> (i64, i64) {
        let a = &self.z_phi_a[idx as usize];
        let b = &self.z_phi_b[idx as usize];
        let mut acc_a = 0i64;
        let mut acc_b = 0i64;
        for k in 0..4 {
            let xv = x[k] as i64;
            match a[k] {
                1 => acc_a += xv,
                -1 => acc_a -= xv,
                2 => acc_a += xv << 1,
                -2 => acc_a -= xv << 1,
                _ => {}
            }
            match b[k] {
                1 => acc_b += xv,
                -1 => acc_b -= xv,
                _ => {}
            }
        }
        (acc_a, acc_b)
    }
}
