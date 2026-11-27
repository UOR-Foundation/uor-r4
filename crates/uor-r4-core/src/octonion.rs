//! Cayley–Dickson doubling: R -> C -> H -> O.
//!
//! The writer's ports are 8-dimensional, so the algebra that fits them is the octonions, the last
//! normed division algebra (Hurwitz: 1, 2, 4, 8 only). One product gives the two quantities a
//! geometric attention needs at once:
//!
//!   Re(a * conj(b)) = <a, b>            the similarity (exactly the inner product)
//!   |a * conj(b)|   = |a| |b|          the norm is multiplicative, so a score cannot blow up
//!   Im(a * conj(b))                    the orientation of b relative to a
//!
//! Every structure constant is +1, -1 or 0, so the product is adds and sign flips: no matmul, and
//! exact on Z/256Z once the inputs are integers.
//!
//! Doubling is implemented at each level rather than from a table, so the sign convention is the one
//! the tests pin: (a0, a1)(b0, b1) = (a0 b0 - conj(b1) a1, b1 a0 + a1 conj(b0)).
//!
//! Limits, recorded rather than discovered later:
//! - octonions are **not associative** (they are alternative: any two elements generate an
//!   associative subalgebra). A single product is safe; composition of three must be written with
//!   explicit parentheses.
//! - sedenions (16) have **zero divisors**, so |ab| = |a||b| fails and two distinct codes can score
//!   as "identical". Do not go past 8 dimensions for a scoring algebra.

pub type C = [f64; 2];
pub type H = [f64; 4];
pub type O = [f64; 8];

pub fn conj2(a: &C) -> C {
    [a[0], -a[1]]
}

pub fn conj4(a: &H) -> H {
    [a[0], -a[1], -a[2], -a[3]]
}

pub fn conj8(a: &O) -> O {
    [a[0], -a[1], -a[2], -a[3], -a[4], -a[5], -a[6], -a[7]]
}

pub fn mul2(a: &C, b: &C) -> C {
    [a[0] * b[0] - a[1] * b[1], a[0] * b[1] + a[1] * b[0]]
}

pub fn mul4(a: &H, b: &H) -> H {
    let (a0, a1) = ([a[0], a[1]], [a[2], a[3]]);
    let (b0, b1) = ([b[0], b[1]], [b[2], b[3]]);
    let left = mul2(&a0, &b0);
    let cross = mul2(&conj2(&b1), &a1);
    let right = mul2(&b1, &a0);
    let back = mul2(&a1, &conj2(&b0));
    [
        left[0] - cross[0],
        left[1] - cross[1],
        right[0] + back[0],
        right[1] + back[1],
    ]
}

pub fn mul8(a: &O, b: &O) -> O {
    let (a0, a1) = ([a[0], a[1], a[2], a[3]], [a[4], a[5], a[6], a[7]]);
    let (b0, b1) = ([b[0], b[1], b[2], b[3]], [b[4], b[5], b[6], b[7]]);
    let left = mul4(&a0, &b0);
    let cross = mul4(&conj4(&b1), &a1);
    let right = mul4(&b1, &a0);
    let back = mul4(&a1, &conj4(&b0));
    [
        left[0] - cross[0],
        left[1] - cross[1],
        left[2] - cross[2],
        left[3] - cross[3],
        right[0] + back[0],
        right[1] + back[1],
        right[2] + back[2],
        right[3] + back[3],
    ]
}

pub fn norm2_8(a: &O) -> f64 {
    a.iter().map(|v| v * v).sum()
}

pub fn dot8(a: &O, b: &O) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

/// `Re(a * conj(b))`, which the test below pins to the inner product.
pub fn similarity(a: &O, b: &O) -> f64 {
    mul8(a, &conj8(b))[0]
}

/// Cayley–Dickson transport: rotate a value by the relative orientation of a query and a key.
///
///     transport(q, k, v) = (q * conj(k)) * v
///
/// `q * conj(k)` is the similarity (its real part) plus a rotation (the imaginary part); multiplying `v`
/// by it turns the value by the relative orientation before it is accumulated. This is the operator a
/// dot-product mixer does not have: it couples positions by a rotation, not only by a scalar weight.
///
/// Two identities decide whether it is worth anything, and both are tested below:
/// - `transport(q, k, k) = |k|^2 q`: transporting the key itself collapses to the similarity (this is
///   alternativity, `(a b) b = a (b b)`), so the operator is only non-trivial for a value that is not
///   the key.
/// - `|transport(q, k, v)| = |q| |k| |v|`: composition, so a transported value cannot grow.
pub fn transport8(q: &O, k: &O, v: &O) -> O {
    mul8(&mul8(q, &conj8(k)), v)
}

/// The 8-bit code of an octonion: the sign of each component. In a hypercube index this is the cell
/// id -- 2^8 = 256 cells, which is exactly the writer's `CELLS`.
pub fn code8(a: &O) -> u8 {
    let mut code = 0u8;
    for (bit, v) in a.iter().enumerate() {
        if *v < 0.0 {
            code |= 1 << bit;
        }
    }
    code
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(seed: u64) -> O {
        let mut s = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
        let mut next = || {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            (s as f64 / u64::MAX as f64) * 2.0 - 1.0
        };
        let mut o = [0.0f64; 8];
        for v in o.iter_mut() {
            *v = next();
        }
        o
    }

    #[test]
    fn the_conjugate_product_is_the_inner_product() {
        for seed in 1..50u64 {
            let a = sample(seed);
            let b = sample(seed + 1000);
            let got = similarity(&a, &b);
            let want = dot8(&a, &b);
            assert!((got - want).abs() < 1e-12, "{got} vs {want}");
        }
    }

    #[test]
    fn the_octonion_norm_is_multiplicative() {
        for seed in 1..50u64 {
            let a = sample(seed);
            let b = sample(seed + 77);
            let lhs = norm2_8(&mul8(&a, &b));
            let rhs = norm2_8(&a) * norm2_8(&b);
            assert!((lhs - rhs).abs() < 1e-10 * rhs.max(1.0), "{lhs} vs {rhs}");
        }
    }

    #[test]
    fn a_times_its_conjugate_is_real() {
        let a = sample(3);
        let p = mul8(&a, &conj8(&a));
        for i in 1..8 {
            assert!(p[i].abs() < 1e-12, "component {i} = {}", p[i]);
        }
        assert!((p[0] - norm2_8(&a)).abs() < 1e-12);
    }

    #[test]
    fn quaternions_are_associative_and_octonions_are_not() {
        let (a, b, c) = (sample(11), sample(12), sample(13));
        let h = |s: &O| [s[0], s[1], s[2], s[3]];
        let left = mul4(&mul4(&h(&a), &h(&b)), &h(&c));
        let right = mul4(&h(&a), &mul4(&h(&b), &h(&c)));
        for i in 0..4 {
            assert!((left[i] - right[i]).abs() < 1e-12, "quaternions must associate");
        }
        // The octonions are alternative, not associative: some triple must differ.
        let mut differed = false;
        for seed in 1..40u64 {
            let (a, b, c) = (sample(seed), sample(seed + 1), sample(seed + 2));
            let l = mul8(&mul8(&a, &b), &c);
            let r = mul8(&a, &mul8(&b, &c));
            if l.iter().zip(&r).any(|(x, y)| (x - y).abs() > 1e-9) {
                differed = true;
                break;
            }
        }
        assert!(differed, "octonion multiplication should not be associative");
    }

    #[test]
    fn a_complex_subalgebra_multiplies_like_complex_numbers() {
        // Embedding C in O must preserve the product: (a0 + i a1)(b0 + i b1).
        let (a0, a1, b0, b1) = (0.7f64, -0.4, 0.2, 0.9);
        let mut a = [0.0; 8];
        let mut b = [0.0; 8];
        a[0] = a0;
        a[1] = a1;
        b[0] = b0;
        b[1] = b1;
        let p = mul8(&a, &b);
        let q = mul2(&[a0, a1], &[b0, b1]);
        assert!((p[0] - q[0]).abs() < 1e-12 && (p[1] - q[1]).abs() < 1e-12);
        for i in 2..8 {
            assert!(p[i].abs() < 1e-12);
        }
    }

    #[test]
    fn transporting_the_key_is_the_similarity() {
        // Alternativity: (q conj(k)) k = |k|^2 q. If this failed, the operator would be doing something
        // other than the algebra says.
        for seed in 1..20u64 {
            let q = sample(seed);
            let k = sample(seed + 500);
            let got = mul8(&mul8(&q, &conj8(&k)), &k);
            let k2 = norm2_8(&k);
            for i in 0..8 {
                assert!((got[i] - k2 * q[i]).abs() < 1e-10 * k2.max(1.0), "component {i}");
            }
        }
    }

    #[test]
    fn transporting_a_different_value_is_not_scalar_weighting() {
        // The whole claim: with v distinct from q and k, the transport is not dot(q,k) * v.
        let mut differed = 0;
        for seed in 1..40u64 {
            let q = sample(seed);
            let k = sample(seed + 900);
            let v = sample(seed + 1800);
            let t = transport8(&q, &k, &v);
            let w = dot8(&q, &k);
            let scaled: O = std::array::from_fn(|i| w * v[i]);
            let gap: f64 = t.iter().zip(&scaled).map(|(a, b)| (a - b) * (a - b)).sum();
            let size: f64 = t.iter().map(|a| a * a).sum();
            if gap > 0.1 * size.max(1e-12) {
                differed += 1;
            }
        }
        assert!(differed >= 30, "transport collapsed to scalar weighting in {differed}/39 cases");
    }

    #[test]
    fn a_transported_value_cannot_grow() {
        for seed in 1..30u64 {
            let q = sample(seed);
            let k = sample(seed + 40);
            let v = sample(seed + 80);
            let lhs = norm2_8(&transport8(&q, &k, &v));
            let rhs = norm2_8(&q) * norm2_8(&k) * norm2_8(&v);
            assert!((lhs - rhs).abs() < 1e-9 * rhs.max(1.0), "{lhs} vs {rhs}");
        }
    }

    #[test]
    fn the_code_is_the_sign_pattern_and_has_256_values() {
        let mut a = [0.0f64; 8];
        a[0] = -1.0;
        a[3] = -2.0;
        assert_eq!(code8(&a), 0b0000_1001);
        a[7] = -1.0;
        assert_eq!(code8(&a), 0b1000_1001);
        assert!(code8(&[1.0; 8]) == 0);
        assert!(code8(&[-1.0; 8]) == 255);
    }
}
