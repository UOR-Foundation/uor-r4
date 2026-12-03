//! S38 native task-independent geometric operator and optimizer diagnostic.
//! Uses floating point nowhere in the native forward/backward/optimizer.
//! This harness reports integer finite-difference observations, NOT exact derivatives.
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{env, fs};
use uor_r4_native_vector::{
    butterfly_rotor::{splitmix64, ButterflyLinear, LiftingButterfly},
    butterfly_rotor_v3::{rmsnorm_backward_fast_q15, rmsnorm_forward_fast_q15},
    butterfly_rotor_v4::{ButterflyV4AdamState, ButterflyV4Grad, ButterflyV4Model},
};

const MODEL_SHA: &str = "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e";
const TOK_SHA: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const AMPS: [i32; 3] = [1024, 16384, 131072];
const DIMS: [usize; 3] = [8, 64, 256];
const MAGNITUDES: [i64; 8] = [0, 1, 4, 16, 64, 256, 4096, 1048576];
fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn emit(v: Value) {
    println!("{v}")
}
fn fixture(d: usize, seed: u64, amp: i32) -> (Vec<i32>, Vec<i32>) {
    let x = (0..d)
        .map(|i| {
            let r = splitmix64(seed.wrapping_mul(0x9E3779B97F4A7C15) ^ (i as u64 + 1));
            (r % ((2 * amp as u64) + 1)) as i32 - amp
        })
        .collect();
    let dy = (0..d)
        .map(|i| {
            let r = splitmix64(seed ^ (i as u64).wrapping_mul(0xBF58476D1CE4E5B9) ^ 0xABCD);
            (r % 4097) as i32 - 2048
        })
        .collect();
    (x, dy)
}
fn dot(a: &[i32], b: &[i32]) -> i128 {
    a.iter()
        .zip(b)
        .map(|(&x, &y)| i128::from(x) * i128::from(y))
        .sum()
}
fn norm_sq(x: &[i32]) -> i128 {
    dot(x, x)
}
fn sign(v: i128) -> i8 {
    if v > 0 {
        1
    } else if v < 0 {
        -1
    } else {
        0
    }
}
fn abs_i128(v: i128) -> i128 {
    if v < 0 {
        -v
    } else {
        v
    }
}
fn ppm_error(observed: i128, expected: i128) -> i128 {
    abs_i128(observed - expected) * 1_000_000 / (abs_i128(observed).max(abs_i128(expected)).max(1))
}
fn probe(expected: i128, observed: i128) -> Value {
    json!({"predicted":expected.to_string(),"observed":observed.to_string(),
        "nonzero_both":expected!=0&&observed!=0,
        "sign_match":expected!=0&&observed!=0&&sign(expected)==sign(observed),
        "relative_error_ppm":ppm_error(observed,expected).to_string(),
        "observed_zero":observed==0,"predicted_zero":expected==0})
}
fn native_butterfly_probe(d: usize, seed: u64, amp: i32) -> Value {
    let (x, dy) = fixture(d, seed, amp);
    let b = LiftingButterfly::new_seeded(d, seed ^ 0x5555, 12288).unwrap();
    let mut y = x.clone();
    b.forward_inplace(&mut y).unwrap();
    let mut dx = dy.clone();
    let mut adj_y = y.clone();
    let mut g = vec![0i64; b.shears.len()];
    b.backward_inplace(&mut adj_y, &mut dx, &mut g).unwrap();
    let recovered_by_backward = adj_y == x;
    let mut inv = y.clone();
    b.inverse_inplace(&mut inv).unwrap();
    let original_energy = norm_sq(&x);
    let after_energy = norm_sq(&y);
    let mut inputs = Vec::new();
    let mut params = Vec::new();
    for j in 0..4 {
        let pos = (j * d) / 4;
        let mut xp = x.clone();
        let mut xm = x.clone();
        xp[pos] += 256;
        xm[pos] -= 256;
        b.forward_inplace(&mut xp).unwrap();
        b.forward_inplace(&mut xm).unwrap();
        let observed = dot(&dy, &xp) - dot(&dy, &xm);
        let expected = 512i128 * i128::from(dx[pos]);
        inputs.push(probe(expected, observed));

        let k = (j * b.shears.len()) / 4;
        let mut plus = b.clone();
        let mut minus = b.clone();
        plus.shears[k] += 64;
        minus.shears[k] -= 64;
        let mut yp = x.clone();
        let mut ym = x.clone();
        plus.forward_inplace(&mut yp).unwrap();
        minus.forward_inplace(&mut ym).unwrap();
        let observed = dot(&dy, &yp) - dot(&dy, &ym);
        // grad_shears is already per integer i16 shear increment.
        let expected = 128i128 * i128::from(g[k]);
        params.push(probe(expected, observed));
    }
    json!({"stage":"butterfly","dim":d,"seed":seed,"amplitude":amp,
        "inverse_exact":inv==x,"backward_activation_recovery_exact":recovered_by_backward,
        "energy_before":original_energy.to_string(),"energy_after":after_energy.to_string(),
        "relative_squared_energy_error_ppm":(abs_i128(after_energy-original_energy)*1_000_000/original_energy.max(1)).to_string(),
        "input_probes":inputs,"parameter_probes":params})
}
fn native_linear_probe(d: usize, seed: u64, amp: i32) -> Value {
    let (x, dy) = fixture(d, seed, amp);
    let lin = ButterflyLinear::new_seeded(d, seed ^ 0xE1E1, 12288).unwrap();
    let (y, z) = lin.forward(&x).unwrap();
    let mut grad = lin.zero_grad();
    let dx = lin.backward(&y, &z, &dy, &mut grad).unwrap();
    let mut inputs = Vec::new();
    let mut params = Vec::new();
    for j in 0..4 {
        let pos = (j * d) / 4;
        let mut xp = x.clone();
        let mut xm = x.clone();
        xp[pos] += 256;
        xm[pos] -= 256;
        let obs = dot(&dy, &lin.forward(&xp).unwrap().0) - dot(&dy, &lin.forward(&xm).unwrap().0);
        inputs.push(probe(512i128 * i128::from(dx[pos]), obs));
        let k = (j * lin.b_in.shears.len()) / 4;
        let mut lp = lin.clone();
        let mut lm = lin.clone();
        lp.b_in.shears[k] += 64;
        lm.b_in.shears[k] -= 64;
        let obs = dot(&dy, &lp.forward(&x).unwrap().0) - dot(&dy, &lm.forward(&x).unwrap().0);
        params.push(probe(128i128 * i128::from(grad.b_in[k]), obs));
    }
    json!({"stage":"butterfly_linear","dim":d,"seed":seed,"amplitude":amp,
        "input_probes":inputs,"parameter_probes":params,
        "input_gradient_zero_coords":dx.iter().filter(|&&v|v==0).count(),
        "weight_gradient_zero_coords":grad.b_in.iter().filter(|&&v|v==0).count()})
}
fn native_norm_probe(d: usize, seed: u64, amp: i32) -> Value {
    let (x, dy) = fixture(d, seed, amp);
    let gain = vec![4096i16; d];
    let (y, rms) = rmsnorm_forward_fast_q15(&x, &gain);
    let mut gain_grad = vec![0i64; d];
    let dx = rmsnorm_backward_fast_q15(&x, &gain, rms, &dy, &mut gain_grad);
    let mut inputs = Vec::new();
    for j in 0..4 {
        let pos = (j * d) / 4;
        let mut xp = x.clone();
        let mut xm = x.clone();
        xp[pos] += 256;
        xm[pos] -= 256;
        let obs = dot(&dy, &rmsnorm_forward_fast_q15(&xp, &gain).0)
            - dot(&dy, &rmsnorm_forward_fast_q15(&xm, &gain).0);
        inputs.push(probe(512i128 * i128::from(dx[pos]), obs));
    }
    let twice = x.iter().map(|&v| 2 * v).collect::<Vec<_>>();
    let (ytwice, _) = rmsnorm_forward_fast_q15(&twice, &gain);
    let radial_variation = y
        .iter()
        .zip(&ytwice)
        .map(|(&a, &b)| i128::from((a - b).abs()))
        .sum::<i128>();
    json!({"stage":"rmsnorm","dim":d,"seed":seed,"amplitude":amp,
        "rms":rms,"input_probes":inputs,
        "radial_adjoint_dot":dot(&x,&dx).to_string(),
        "radial_relative_ppm":(abs_i128(dot(&x,&dx))*1_000_000/
            (x.iter().zip(&dx).map(|(&a,&b)|i128::from(a).abs()*i128::from(b).abs()).sum::<i128>()).max(1)).to_string(),
        "scale2_output_l1_integer_delta":radial_variation.to_string(),
        "input_gradient_zero_coords":dx.iter().filter(|&&v|v==0).count()})
}
fn optimizer_probe(
    orig: &ButterflyV4Model,
    magnitude: i64,
    negative: bool,
    zero: [i16; 9],
) -> Vec<Value> {
    let mut model = orig.clone();
    let mut adam = ButterflyV4AdamState::zeros_for(&model);
    let mut receipts = Vec::new();
    for step in 1..=8 {
        let mut g = ButterflyV4Grad::zeros_for(&model);
        g.g_kv.as_mut().expect("frozen V4 has KV").wq.b_in[0] =
            if negative { -magnitude } else { magnitude };
        let original = model.kv.as_ref().unwrap().wq.b_in.shears[0];
        model.apply_adamw_step(&g, &mut adam, 512, 20, 16, true, true, 38);
        let updated = model.kv.as_ref().unwrap().wq.b_in.shears[0];
        let m = adam.kv.as_ref().unwrap().wq.m_b_in[0];
        let v = adam.kv.as_ref().unwrap().wq.v_b_in[0];
        receipts.push(
            json!({"stage":"optimizer","magnitude":magnitude,"negative":negative,"step":step,
            "before":original,"after":updated,"zero_reference":zero[step],
            "net_vs_zero":i32::from(updated)-i32::from(zero[step]),
            "adam_first_moment":m,"adam_second_moment":v}),
        );
    }
    receipts
}
fn main() {
    let args: Vec<String> = env::args().collect();
    assert_eq!(args.len(), 3, "S38 FROZEN_CHECKPOINT TOKENIZER");
    let mb = fs::read(&args[1]).unwrap();
    let tb = fs::read(&args[2]).unwrap();
    assert_eq!(sha(&mb), MODEL_SHA);
    assert_eq!(sha(&tb), TOK_SHA);
    emit(
        json!({"stage":"inputs","schema":"ncq001s38/operator-learning-audit/1",
        "checkpoint_sha256":MODEL_SHA,"tokenizer_sha256":TOK_SHA,
        "base_is_before_s37":true,"original_s21_test_opened":false,
        "semantic_training_or_source_oracle":false,
        "dimensions":DIMS,"amplitudes":AMPS,"seeds":12,"probes_per_sample":4,
        "input_step":256,"parameter_step":64,"fixed_shear_init":12288,
        "optimizer_steps":8,"optimizer_magnitudes":MAGNITUDES,
        "seed_optimizer":38,"lr_q8":512,"wd_shift":20,"eps":16}),
    );
    for &d in &DIMS {
        for seed in 0..12u64 {
            for &amp in &AMPS {
                emit(native_butterfly_probe(d, seed, amp));
                emit(native_linear_probe(d, seed, amp));
                emit(native_norm_probe(d, seed, amp));
            }
        }
    }
    let orig = ButterflyV4Model::from_bytes(&mb).unwrap();
    assert_eq!(sha(&orig.to_bytes()), MODEL_SHA);
    let mut control = orig.clone();
    let mut adam = ButterflyV4AdamState::zeros_for(&control);
    let mut zero = [0i16; 9];
    zero[0] = control.kv.as_ref().unwrap().wq.b_in.shears[0];
    for step in 1..=8 {
        let g = ButterflyV4Grad::zeros_for(&control);
        control.apply_adamw_step(&g, &mut adam, 512, 20, 16, true, true, 38);
        zero[step] = control.kv.as_ref().unwrap().wq.b_in.shears[0];
    }
    for &magnitude in &MAGNITUDES {
        for negative in [false, true] {
            for r in optimizer_probe(&orig, magnitude, negative, zero) {
                emit(r)
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sign_and_ppm_are_integer() {
        assert_eq!(sign(-5), -1);
        assert_eq!(sign(7), 1);
        assert_eq!(ppm_error(120, 120), 0);
    }
    #[test]
    fn deterministic_fixture() {
        let a = fixture(64, 3, 1024);
        assert_eq!(a, fixture(64, 3, 1024));
        assert_eq!(a.0.len(), 64);
    }
}
