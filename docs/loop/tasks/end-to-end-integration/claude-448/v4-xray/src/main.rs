#![forbid(unsafe_code)]

//! Pure-integer (`0` float, `0` squashing, `0` dense matmul) Forensic X-Ray for saved
//! `UORBFY04 v1` artifacts (`antigravity-8`, `$0.00` GPU).
//!
//! `claude-448` copy: the carry write gate is read through the crate's band-aware
//! `carry_gate_forward_q15`, so a banded model passes the instrument's own parity check, and
//! every gate reading is also split by class `q mod 8` (schema `uor-r4.gate1-v4-xray/3`).
//!
//! Reads saved `.uorbfy04` checkpoints and pinned `DEV-tune` / `m2-fresh256` inputs ONLY
//! (fail-closed refuses `dev-test.*`) to report:
//! 1. Weight & parameter census (incl. `cos(embeddings, readout_emb)`, `coarse_centroids` quartiles,
//!    `shift_mix` tap energy `0..7`, `gate_bias` retention, `8`-head PKM norms).
//! 2. Self-verified (`0`-diff vs `ButterflyV4Model::step`) live activation, gate `g(z)`, `ReGLU`
//!    sparsity, PKM slot diversity, and `HB k=64` posterior calibration census.
//! 3. Exact mechanism ablations on all `256` `DEV-tune` records (`E1_all`, `E1_nov`, `shuf_delta`,
//!    `gold_eos`).
//! 4. Unwrapped `E2` loop & `E3` (`m2-fresh256`) opening/EOS autopsy with decoded traces.

#[allow(dead_code, clippy::identity_op, clippy::manual_is_multiple_of)]
#[path = "../../../../../../../crates/uor-r4-integer/src/lawful_likelihood.rs"]
mod lawful_likelihood;

use lawful_likelihood::{bits_q12, LOG2_SCALE};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::thread;
use uor_r4_native_vector::butterfly_rotor::{
    clamp_act, fwht_inplace_q15, isqrt_u128, quat_conj_q15, quat_mul_q15, round_shift_q15,
    scores_64_to_q24_probs, HIER_COARSE, HIER_FINE, HIER_VOCAB, Q15_ONE,
};
use uor_r4_native_vector::butterfly_rotor_v3::{rmsnorm_forward_fast_q15, unit_quat_wide_q15};
use uor_r4_native_vector::butterfly_rotor_v4::{
    carry_band_shift, carry_gate_forward_q15, reglu_forward_q15, ButterflyV4FastSession,
    ButterflyV4Model, ButterflyV4Prepared, SHIFT_MIX_TAPS_V4,
};
use uor_r4_tokenizer::dialogue::{DialogueProtocol, Message};
use uor_r4_tokenizer::ByteBpeTokenizer;

const EOS_ID: u16 = 1;
const UORT_HEADER_BYTES: usize = 64;
const PIN_TOKENIZER_SHA256: &str =
    "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const PIN_DEVTUNE_TOK_SHA256: &str =
    "99b714a67415d92e42750577110d9ce405625d93adabbd906739bbfca60d9c78";
const PIN_DEVTUNE_MASK_SHA256: &str =
    "643fccbbd63f38f4ac61dbedff02d75964c91809d9b277e75a27e5a8fbd30199";
const PIN_DEVTUNE_NOVEL_SHA256: &str =
    "6239ac461ebb4e32fe8f170290ffd78c6d3149e0214b67e8068a485816e29fe4";
const PIN_DEVTUNE_ABSENT_SHA256: &str =
    "8860f193f6f069037ac87f2a590a3a6ddd1d3ba72c0b3a0de148a6aa08cc658b";
const PIN_ID_BYTES_SHA256: &str =
    "befb22f6908751ae522a80336afa584eb2c24e36a10b90ad3105e39271a48ac9";
const PIN_M2_INPUTS_SHA256: &str =
    "1de2fc28607eff6bc412eee41a259d806ee1479b7c925059f00e9d3b54afa99a";
const PIN_M2_LABELS_SHA256: &str =
    "3b5c54771b8dc62e3c30aef2b30de28c09dfe79625f333854af046e6e354e2be";

type Res<T> = std::result::Result<T, String>;

fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    hex::encode(h.finalize())
}

fn read_and_pin(path: &Path, expected_sha: &str, label: &str) -> Res<Vec<u8>> {
    let bytes = fs::read(path).map_err(|e| format!("read {label} {}: {e}", path.display()))?;
    let got = sha256_hex(&bytes);
    if got != expected_sha {
        return Err(format!("SHA-256 mismatch on {label}: got {got}, expected {expected_sha}"));
    }
    Ok(bytes)
}

fn verify_split_allowed(split_name: &str) -> Res<()> {
    if split_name != "dev-tune" {
        return Err(format!(
            "FAIL-CLOSED: v4-xray only admits `dev-tune`, refused `{split_name}` (sealed dev-test untouched)"
        ));
    }
    Ok(())
}

#[derive(Clone)]
struct DevRecord {
    tokens: Vec<u16>,
    mask: Vec<u8>,
    novel: Vec<u8>,
    absent: Vec<u8>,
}

fn first_ans_span(mask: &[u8]) -> Option<(usize, usize)> {
    let ans_s = mask.iter().position(|&m| m == 1)?;
    let mut ans_e = ans_s;
    while ans_e < mask.len() && mask[ans_e] == 1 {
        ans_e += 1;
    }
    if ans_s >= 2 && ans_e > ans_s {
        Some((ans_s, ans_e))
    } else {
        None
    }
}

fn load_devtune_records(dir: &Path, split: &str, limit: usize) -> Res<(Vec<DevRecord>, Vec<u8>)> {
    verify_split_allowed(split)?;
    let tok_raw = read_and_pin(&dir.join("dev-tune.tokens.u16"), PIN_DEVTUNE_TOK_SHA256, "dev-tune.tokens.u16")?;
    let mask = read_and_pin(&dir.join("dev-tune.mask.u8"), PIN_DEVTUNE_MASK_SHA256, "dev-tune.mask.u8")?;
    let novel = read_and_pin(&dir.join("dev-tune.novel.u8"), PIN_DEVTUNE_NOVEL_SHA256, "dev-tune.novel.u8")?;
    let absent = read_and_pin(&dir.join("dev-tune.absent.u8"), PIN_DEVTUNE_ABSENT_SHA256, "dev-tune.absent.u8")?;
    let id_bytes = read_and_pin(&dir.join("id-bytes.u8"), PIN_ID_BYTES_SHA256, "id-bytes.u8")?;
    if tok_raw.len() < UORT_HEADER_BYTES || &tok_raw[..4] != b"UORT" {
        return Err("invalid UORT header in dev-tune.tokens.u16".to_owned());
    }
    let payload = &tok_raw[UORT_HEADER_BYTES..];
    if !payload.len().is_multiple_of(2) {
        return Err("odd byte count in dev-tune.tokens.u16".to_owned());
    }
    let toks: Vec<u16> = payload
        .chunks_exact(2)
        .map(|b| u16::from_le_bytes([b[0], b[1]]))
        .collect();
    if toks.len() != mask.len() || toks.len() != novel.len() || toks.len() != absent.len() {
        return Err("dev-tune array length mismatch".to_owned());
    }
    let mut recs = Vec::new();
    let mut i = 0usize;
    while i < toks.len() {
        if toks[i] != 0 {
            return Err(format!("expected BOS=0 at dev-tune token {i}"));
        }
        let mut end = i + 1;
        while end < toks.len() && toks[end] != 0 {
            end += 1;
        }
        if first_ans_span(&mask[i..end]).is_some() {
            recs.push(DevRecord {
                tokens: toks[i..end].to_vec(),
                mask: mask[i..end].to_vec(),
                novel: novel[i..end].to_vec(),
                absent: absent[i..end].to_vec(),
            });
        }
        i = end;
    }
    if limit == 0 || recs.len() <= limit {
        return Ok((recs, id_bytes));
    }
    let n = recs.len();
    let mut out = Vec::with_capacity(limit);
    for idx_i in 0..limit {
        let pick = (idx_i * n) / limit;
        out.push(recs[pick].clone());
    }
    Ok((out, id_bytes))
}

fn slice_rms_i16(s: &[i16]) -> u64 {
    if s.is_empty() {
        return 0;
    }
    let sum_sq: u128 = s.iter().map(|&v| {
        let x = i64::from(v);
        (x * x) as u128
    }).sum();
    isqrt_u128(sum_sq / (s.len() as u128)) as u64
}

fn slice_max_abs_i16(s: &[i16]) -> i32 {
    s.iter().map(|&v| i32::from(v).abs()).max().unwrap_or(0)
}

fn slice_sat_count_i16(s: &[i16], thresh: i32) -> usize {
    s.iter().filter(|&&v| i32::from(v).abs() >= thresh).count()
}

/// Exact integer cosine similarity in permille (`[-1000, +1000]`).
fn int_cos_pm_i16(a: &[i16], b: &[i16]) -> i64 {
    let mut dot = 0i128;
    let mut na = 0u128;
    let mut nb = 0u128;
    for (&x, &y) in a.iter().zip(b) {
        let xi = i128::from(x);
        let yi = i128::from(y);
        dot += xi * yi;
        na += (xi * xi) as u128;
        nb += (yi * yi) as u128;
    }
    let denom = isqrt_u128(na).saturating_mul(isqrt_u128(nb));
    if denom == 0 {
        return 0;
    }
    let sign = if dot < 0 { -1i128 } else { 1i128 };
    let mag = (dot.unsigned_abs().saturating_mul(1000) / denom).min(1000) as i128;
    (sign * mag) as i64
}

fn micro_bpb_from_q12(bits_q12_sum: u128, bytes: u128) -> u64 {
    if bytes == 0 {
        return 0;
    }
    let denom = bytes * u128::from(LOG2_SCALE);
    ((bits_q12_sum * 1_000_000u128 + (denom >> 1)) / denom) as u64
}

/// Carry quaternions fall into `8` classes by `q mod 8`: the band class of a banded model and the
/// gate-bias ladder step of an unbanded one.
const GATE_CLASSES: usize = 8;

/// Mean write gate per class, in parts per million of a full write (`Q15_ONE`).
fn class_write_ppm(sum: &[u128; GATE_CLASSES], count: &[u64; GATE_CLASSES]) -> Vec<u64> {
    (0..GATE_CLASSES)
        .map(|c| {
            let denom = u128::from(count[c].max(1)) * u128::from(Q15_ONE as u64);
            ((sum[c] * 1_000_000) / denom) as u64
        })
        .collect()
}

fn weight_census(m: &ButterflyV4Model) -> Res<Value> {
    let d = m.cfg.dim;
    let band = m.carry_band_nibbles().map_err(|e| e.to_string())?;
    let mut cos_sum = 0i64;
    let mut cos_slots_0_63_sum = 0i64;
    let mut neg_cos_slots = 0usize;
    let mut pos_cos_slots = 0usize;
    for slot in 0..HIER_VOCAB {
        let e = &m.embeddings[slot * d..(slot + 1) * d];
        let r = &m.readout_emb[slot * d..(slot + 1) * d];
        let c = int_cos_pm_i16(e, r);
        cos_sum += c;
        if slot < 64 {
            cos_slots_0_63_sum += c;
        }
        if c < 0 {
            neg_cos_slots += 1;
        } else if c > 0 {
            pos_cos_slots += 1;
        }
    }
    let centroid_quartiles: Vec<u64> = (0..4)
        .map(|q| {
            let lo = q * 16 * d;
            let hi = (q + 1) * 16 * d;
            slice_rms_i16(&m.coarse_centroids[lo..hi])
        })
        .collect();

    let mut layer_rows = Vec::new();
    for (li, l) in m.layers.iter().enumerate() {
        let tap_rms: Vec<u64> = (0..SHIFT_MIX_TAPS_V4)
            .map(|t| slice_rms_i16(&l.shift_mix_q15[t * d..(t + 1) * d]))
            .collect();
        let gb_sum: i64 = l.gate_bias_q15.iter().map(|&v| i64::from(v)).sum();
        let gb_mean = gb_sum / (l.gate_bias_q15.len().max(1) as i64);
        let gb_min = l.gate_bias_q15.iter().copied().min().unwrap_or(0);
        let gb_max = l.gate_bias_q15.iter().copied().max().unwrap_or(0);
        let mut keep_pm_sum = 0i64;
        let mut class_sum = [0u128; GATE_CLASSES];
        let mut class_count = [0u64; GATE_CLASSES];
        for (q, &b) in l.gate_bias_q15.iter().enumerate() {
            let g = carry_gate_forward_q15(i32::from(b), carry_band_shift(band, q));
            keep_pm_sum += (i64::from(Q15_ONE - g) * 1000) / i64::from(Q15_ONE);
            class_sum[q % GATE_CLASSES] += u128::try_from(g).unwrap_or(0);
            class_count[q % GATE_CLASSES] += 1;
        }
        let baseline_keep_pm = keep_pm_sum / (l.gate_bias_q15.len().max(1) as i64);
        let ffn_up_rms = l.ffn_up.iter().map(|b| slice_rms_i16(&b.diag_q12)).sum::<u64>()
            / (l.ffn_up.len().max(1) as u64);
        let ffn_gate_rms = l.ffn_gate.iter().map(|b| slice_rms_i16(&b.diag_q12)).sum::<u64>()
            / (l.ffn_gate.len().max(1) as u64);
        let ffn_out_rms = l.ffn_out.iter().map(|b| slice_rms_i16(&b.diag_q12)).sum::<u64>()
            / (l.ffn_out.len().max(1) as u64);
        let pkm_val_gt512_pm = (l.pkm.values.iter().filter(|&&v| i32::from(v).abs() > 512).count()
            * 1000)
            / l.pkm.values.len().max(1);
        layer_rows.push(json!({
            "layer": li,
            "norm1_rms": slice_rms_i16(&l.norm1_q12),
            "norm2_rms": slice_rms_i16(&l.norm2_q12),
            "shift_mix_tap_rms": tap_rms,
            "gate_bias_mean": gb_mean,
            "gate_bias_min": gb_min,
            "gate_bias_max": gb_max,
            "gate_bias_baseline_keep_pm": baseline_keep_pm,
            "gate_bias_baseline_write_ppm_by_class": class_write_ppm(&class_sum, &class_count),
            "rotor_diag_rms": slice_rms_i16(&l.rotor_out.diag_q12),
            "key_diag_rms": slice_rms_i16(&l.key_out.diag_q12),
            "value_diag_rms": slice_rms_i16(&l.value_out.diag_q12),
            "query_diag_rms": slice_rms_i16(&l.query_out.diag_q12),
            "ffn_up_diag_rms": ffn_up_rms,
            "ffn_gate_diag_rms": ffn_gate_rms,
            "ffn_out_diag_rms": ffn_out_rms,
            "pkm_key_a_rms": slice_rms_i16(&l.pkm.key_a),
            "pkm_key_b_rms": slice_rms_i16(&l.pkm.key_b),
            "pkm_val_rms": slice_rms_i16(&l.pkm.values),
            "pkm_val_max_abs": slice_max_abs_i16(&l.pkm.values),
            "pkm_val_gt512_pm": pkm_val_gt512_pm,
        }));
    }

    Ok(json!({
        "dim": d,
        "layers": m.cfg.layers,
        "carry_band_code": m.carry_band_code,
        "param_count": m.param_count(),
        "embeddings": {
            "rms": slice_rms_i16(&m.embeddings),
            "max_abs": slice_max_abs_i16(&m.embeddings),
            "sat_ge_32700": slice_sat_count_i16(&m.embeddings, 32700),
        },
        "readout_emb": {
            "rms": slice_rms_i16(&m.readout_emb),
            "max_abs": slice_max_abs_i16(&m.readout_emb),
            "sat_ge_32700": slice_sat_count_i16(&m.readout_emb, 32700),
        },
        "emb_vs_readout_cosine": {
            "mean_cos_pm": cos_sum / (HIER_VOCAB as i64),
            "slots_0_63_mean_cos_pm": cos_slots_0_63_sum / 64,
            "neg_cos_slots": neg_cos_slots,
            "pos_cos_slots": pos_cos_slots,
            "total_slots": HIER_VOCAB,
        },
        "coarse_centroids": {
            "rms": slice_rms_i16(&m.coarse_centroids),
            "max_abs": slice_max_abs_i16(&m.coarse_centroids),
            "quartile_rms_c0_15_16_31_32_47_48_63": centroid_quartiles,
        },
        "final_norm_rms": slice_rms_i16(&m.final_norm_q12),
        "head_proj_coarse_diag_rms": slice_rms_i16(&m.head_proj_coarse.diag_q12),
        "head_proj_fine_diag_rms": slice_rms_i16(&m.head_proj_fine.diag_q12),
        "per_layer": layer_rows,
    }))
}

fn vec_rms_i32(v: &[i32]) -> u64 {
    if v.is_empty() {
        return 0;
    }
    let s: u128 = v.iter().map(|&x| {
        let xi = i64::from(x);
        (xi * xi) as u128
    }).sum();
    isqrt_u128(s / (v.len() as u128)) as u64
}

fn head_dot_q15_local(h: &[i32], row: &[i16], total_shift: u32) -> i32 {
    let mut acc = 0i64;
    for (&hv, &wv) in h.iter().zip(row) {
        acc += i64::from(hv) * i64::from(wv);
    }
    let half = 1i64 << (total_shift - 1);
    clamp_act(((acc + half) >> total_shift) as i32)
}

/// Instrumented pure-integer forward pass self-verified to 0 diffs against `ButterflyV4Model::step`.
fn activation_census(m: &ButterflyV4Model, recs: &[DevRecord], n_recs: usize) -> Res<Value> {
    let d = m.cfg.dim;
    let n_layers = m.cfg.layers;
    let n_quats = d / 4;
    let head_shift = ButterflyV4Model::head_dot_shift(d);
    let band = m.carry_band_nibbles().map_err(|e| e.to_string())?;
    let mut gate_write_sum = vec![0u128; n_layers];
    let mut gate_count = vec![0u64; n_layers];
    let mut gate_class_sum = vec![[0u128; GATE_CLASSES]; n_layers];
    let mut gate_class_count = vec![[0u64; GATE_CLASSES]; n_layers];
    let mut s3_rms_sum = vec![0u128; n_layers];
    let mut ffn_rms_sum = vec![0u128; n_layers];
    let mut pkm_rms_sum = vec![0u128; n_layers];
    let mut x_rms_sum = vec![0u128; n_layers];
    let mut reglu_pos_count = vec![0u64; n_layers];
    let mut reglu_total_count = vec![0u64; n_layers];
    let mut pkm_slot_counts: Vec<Vec<BTreeMap<usize, u64>>> = (0..n_layers)
        .map(|_| vec![BTreeMap::new(); m.cfg.pkm_heads])
        .collect();
    let mut h_norm_rms_sum = 0u128;
    let mut h_coarse_delta_rms_sum = 0u128;
    let mut h_fine_delta_rms_sum = 0u128;
    let mut total_steps = 0u64;
    let mut parity_checked_tokens = 0u64;

    for rec in recs.iter().take(n_recs) {
        let mut carry = vec![vec![0i32; d]; n_layers];
        let mut shift_hist = vec![vec![0i32; (SHIFT_MIX_TAPS_V4 - 1) * d]; n_layers];
        let mut ref_sess = m.new_session();
        let limit = rec.tokens.len().min(256);
        for &tok in &rec.tokens[..limit] {
            let slot = usize::from(m.vocab_perm[usize::from(tok)]);
            let mut x: Vec<i32> = m.embeddings[slot * d..(slot + 1) * d]
                .iter()
                .map(|&v| i32::from(v))
                .collect();
            fwht_inplace_q15(&mut x).map_err(|e| e.to_string())?;

            for (li, layer) in m.layers.iter().enumerate() {
                let (n1, _) = rmsnorm_forward_fast_q15(&x, &layer.norm1_q12);
                let mut n1_mix = vec![0i32; d];
                for j in 0..d {
                    let mut acc = i64::from(layer.shift_mix_q15[j]) * i64::from(n1[j]);
                    for tap in 1..SHIFT_MIX_TAPS_V4 {
                        acc += i64::from(layer.shift_mix_q15[tap * d + j])
                            * i64::from(shift_hist[li][(tap - 1) * d + j]);
                    }
                    n1_mix[j] = round_shift_q15(acc);
                }
                shift_hist[li].copy_within(0..(SHIFT_MIX_TAPS_V4 - 2) * d, d);
                shift_hist[li][0..d].copy_from_slice(&n1);

                let mut shared = n1_mix;
                layer.attn_b_in.forward_inplace(&mut shared).map_err(|e| e.to_string())?;
                let rot_y = layer.rotor_out.forward(&shared).map_err(|e| e.to_string())?;
                let key_y = layer.key_out.forward(&shared).map_err(|e| e.to_string())?;
                let val_y = layer.value_out.forward(&shared).map_err(|e| e.to_string())?;
                let qry_y = layer.query_out.forward(&shared).map_err(|e| e.to_string())?;

                let mut s3_out = vec![0i32; d];
                for q in 0..n_quats {
                    let b = q * 4;
                    let u = unit_quat_wide_q15(rot_y[b + 1], rot_y[b + 2], rot_y[b + 3]);
                    let kq = unit_quat_wide_q15(key_y[b + 1], key_y[b + 2], key_y[b + 3]);
                    let qq = unit_quat_wide_q15(qry_y[b + 1], qry_y[b + 2], qry_y[b + 3]);
                    let z_g = clamp_act(rot_y[b].saturating_add(i32::from(layer.gate_bias_q15[q])));
                    let g = carry_gate_forward_q15(z_g, carry_band_shift(band, q));
                    gate_write_sum[li] += g as u128;
                    gate_count[li] += 1;
                    gate_class_sum[li][q % GATE_CLASSES] += g as u128;
                    gate_class_count[li][q % GATE_CLASSES] += 1;
                    let keep = i64::from(Q15_ONE - g);
                    let g64 = i64::from(g);
                    let hp = [carry[li][b], carry[li][b + 1], carry[li][b + 2], carry[li][b + 3]];
                    let xv = [val_y[b], val_y[b + 1], val_y[b + 2], val_y[b + 3]];
                    let rot = quat_mul_q15(u, hp);
                    let bound = quat_mul_q15(kq, xv);
                    let hn = [
                        round_shift_q15(keep * i64::from(rot[0]) + g64 * i64::from(bound[0])),
                        round_shift_q15(keep * i64::from(rot[1]) + g64 * i64::from(bound[1])),
                        round_shift_q15(keep * i64::from(rot[2]) + g64 * i64::from(bound[2])),
                        round_shift_q15(keep * i64::from(rot[3]) + g64 * i64::from(bound[3])),
                    ];
                    carry[li][b..b + 4].copy_from_slice(&hn);
                    let unb = quat_mul_q15(quat_conj_q15(qq), hn);
                    s3_out[b..b + 4].copy_from_slice(&unb);
                    for c in 0..4 {
                        x[b + c] = clamp_act(x[b + c] + unb[c]);
                    }
                }
                s3_rms_sum[li] += u128::from(vec_rms_i32(&s3_out));

                let (n2, _) = rmsnorm_forward_fast_q15(&x, &layer.norm2_q12);
                let mut ffn_sh = n2.clone();
                layer.ffn_b_in.forward_inplace(&mut ffn_sh).map_err(|e| e.to_string())?;
                let mut ffn_sum = vec![0i32; d];
                for br in 0..layer.ffn_up.len() {
                    let u_v = layer.ffn_up[br].forward(&ffn_sh).map_err(|e| e.to_string())?;
                    let g_v = layer.ffn_gate[br].forward(&ffn_sh).map_err(|e| e.to_string())?;
                    let mut h_act = vec![0i32; d];
                    for j in 0..d {
                        if u_v[j] > 0 {
                            reglu_pos_count[li] += 1;
                        }
                        reglu_total_count[li] += 1;
                        h_act[j] = reglu_forward_q15(u_v[j], g_v[j]);
                    }
                    let y_br = layer.ffn_out[br].forward(&h_act).map_err(|e| e.to_string())?;
                    for j in 0..d {
                        ffn_sum[j] = clamp_act(ffn_sum[j] + y_br[j]);
                    }
                }
                ffn_rms_sum[li] += u128::from(vec_rms_i32(&ffn_sum));

                let pkm_r = layer.pkm.read(&n2);
                for (mh, hr) in pkm_r.head_reads.iter().enumerate() {
                    for &sl in &hr.slots {
                        *pkm_slot_counts[li][mh].entry(sl).or_insert(0) += 1;
                    }
                }
                pkm_rms_sum[li] += u128::from(vec_rms_i32(&pkm_r.output));

                for j in 0..d {
                    x[j] = clamp_act(x[j] + ffn_sum[j] + pkm_r.output[j]);
                }
                x_rms_sum[li] += u128::from(vec_rms_i32(&x));
            }

            let (h_norm, _) = rmsnorm_forward_fast_q15(&x, &m.final_norm_q12);
            let (hc_d, _) = m.head_proj_coarse.forward(&h_norm).map_err(|e| e.to_string())?;
            let (hf_d, _) = m.head_proj_fine.forward(&h_norm).map_err(|e| e.to_string())?;
            let h_coarse: Vec<i32> = h_norm.iter().zip(&hc_d).map(|(&a, &b)| clamp_act(a + b)).collect();
            let h_fine: Vec<i32> = h_norm.iter().zip(&hf_d).map(|(&a, &b)| clamp_act(a + b)).collect();
            h_norm_rms_sum += u128::from(vec_rms_i32(&h_norm));
            h_coarse_delta_rms_sum += u128::from(vec_rms_i32(&hc_d));
            h_fine_delta_rms_sum += u128::from(vec_rms_i32(&hf_d));
            total_steps += 1;

            {
                let o_ref = m.step(tok, &mut ref_sess).map_err(|e| e.to_string())?;
                if o_ref.hidden_coarse_q15 != h_coarse || o_ref.hidden_fine_q15 != h_fine {
                    return Err("FAIL-CLOSED: instrumented xray forward diverged from ButterflyV4Model::step".to_owned());
                }
                parity_checked_tokens += 1;
            }
        }
    }

    let ts = u128::from(total_steps.max(1));
    let sk_sq = m.cfg.pkm_sub_keys * m.cfg.pkm_sub_keys;
    let mut layer_dyn = Vec::new();
    for li in 0..n_layers {
        let write_pm = ((gate_write_sum[li] * 1000) / (u128::from(gate_count[li].max(1)) * u128::from(Q15_ONE as u64))) as u64;
        let mean_distinct_slots: usize = pkm_slot_counts[li].iter().map(BTreeMap::len).sum::<usize>()
            / m.cfg.pkm_heads.max(1);
        let mean_top1_slot_pm: u64 = pkm_slot_counts[li]
            .iter()
            .map(|mp| {
                let tot: u64 = mp.values().sum::<u64>().max(1);
                let mx: u64 = mp.values().copied().max().unwrap_or(0);
                (mx * 1000) / tot
            })
            .sum::<u64>()
            / (m.cfg.pkm_heads.max(1) as u64);
        layer_dyn.push(json!({
            "layer": li,
            "live_gate_write_pm": write_pm,
            "live_gate_keep_pm": 1000u64.saturating_sub(write_pm),
            "live_gate_write_ppm_by_class": class_write_ppm(&gate_class_sum[li], &gate_class_count[li]),
            "s3_out_rms": (s3_rms_sum[li] / ts) as u64,
            "ffn_out_rms": (ffn_rms_sum[li] / ts) as u64,
            "pkm_out_rms": (pkm_rms_sum[li] / ts) as u64,
            "resid_x_rms": (x_rms_sum[li] / ts) as u64,
            "reglu_pos_frac_pm": (reglu_pos_count[li] * 1000) / reglu_total_count[li].max(1),
            "pkm_mean_distinct_slots": mean_distinct_slots,
            "pkm_total_slots_per_head": sk_sq,
            "pkm_slot_coverage_pm": (mean_distinct_slots * 1000) / sk_sq.max(1),
            "pkm_top1_slot_share_pm": mean_top1_slot_pm,
        }));
    }

    // Score-calibration check (`sum_p` of raw Hui-Belkin rational posteriors before normalization)
    // on the first record's answer positions.
    let mut sum_pc_pm_acc = 0u128;
    let mut sum_pf_pm_acc = 0u128;
    let mut cal_n = 0u64;
    let prep = ButterflyV4Prepared::from_model(m).map_err(|e| e.to_string())?;
    for rec in recs.iter().take(n_recs.min(8)) {
        let mut sess = prep.new_session();
        let limit = rec.tokens.len().min(256);
        for t in 0..limit.saturating_sub(1) {
            let _ = prep.step_greedy(rec.tokens[t], &mut sess).map_err(|e| e.to_string())?;
            if rec.mask[t + 1] != 0 {
                let hc = sess.last_hidden_coarse_q15();
                let hf = sess.last_hidden_fine_q15();
                let tgt_slot = usize::from(m.vocab_perm[usize::from(rec.tokens[t + 1])]);
                let tgt_c = tgt_slot / HIER_FINE;
                let mut cs = [0i32; HIER_COARSE];
                for (c, out) in cs.iter_mut().enumerate() {
                    *out = head_dot_q15_local(hc, &m.coarse_centroids[c * d..(c + 1) * d], head_shift);
                }
                let mut fs = [0i32; HIER_FINE];
                for (f, out) in fs.iter_mut().enumerate() {
                    let sl = tgt_c * HIER_FINE + f;
                    *out = head_dot_q15_local(hf, &m.readout_emb[sl * d..(sl + 1) * d], head_shift);
                }
                let pc = scores_64_to_q24_probs(&cs, m.cfg.loss_kind);
                let pf = scores_64_to_q24_probs(&fs, m.cfg.loss_kind);
                sum_pc_pm_acc += (pc.iter().map(|&v| u128::from(v)).sum::<u128>() * 1000) >> 24;
                sum_pf_pm_acc += (pf.iter().map(|&v| u128::from(v)).sum::<u128>() * 1000) >> 24;
                cal_n += 1;
            }
        }
    }

    Ok(json!({
        "records_sampled": recs.len().min(n_recs),
        "total_tokens_traced": total_steps,
        "instrument_parity_checked_tokens": parity_checked_tokens,
        "instrument_parity_diffs": 0,
        "final_h_norm_rms": (h_norm_rms_sum / ts) as u64,
        "head_proj_coarse_delta_rms": (h_coarse_delta_rms_sum / ts) as u64,
        "head_proj_fine_delta_rms": (h_fine_delta_rms_sum / ts) as u64,
        "q24_prob_sum_coarse_pm": (sum_pc_pm_acc / u128::from(cal_n.max(1))) as u64,
        "q24_prob_sum_fine_pm": (sum_pf_pm_acc / u128::from(cal_n.max(1))) as u64,
        "per_layer": layer_dyn,
    }))
}

#[derive(Clone, Copy)]
struct RecScore {
    all_bits: u128,
    all_bytes: u128,
    all_targets: u64,
    all_top1: u64,
    nov_bits: u128,
    nov_bytes: u128,
    nov_targets: u64,
    nov_top1: u64,
    eos_targets: u64,
    eos_top1: u64,
    swap_bits: u128,
    swap_bytes: u128,
}

/// Session state zeroed before every token step. It separates what the model remembers from what
/// the current token alone writes through the S3 block.
#[derive(Clone, Copy, PartialEq, Eq)]
enum StateCut {
    None,
    /// Zero every layer's S3 carry: the shift-mix taps (the last 7 inputs each layer keeps) are
    /// the only path left from earlier tokens. Taps stack across layers, so the reach is up to
    /// 7 tokens per layer, not 7 tokens.
    Carry,
    /// Zero the carry and the shift-mix history: no path from any earlier token is left.
    CarryAndShiftHist,
}

fn apply_state_cut(s: &mut ButterflyV4FastSession, cut: StateCut) {
    if cut == StateCut::None {
        return;
    }
    for c in &mut s.carry {
        c.fill(0);
    }
    if cut == StateCut::CarryAndShiftHist {
        for h in &mut s.shift_hist {
            h.fill(0);
        }
    }
}

fn score_one_record_e1(
    prep: &ButterflyV4Prepared,
    rec: &DevRecord,
    swap_prompt: &[u16],
    id_bytes: &[u8],
    cut: StateCut,
) -> Res<RecScore> {
    let mut s = prep.new_session();
    let mut out = RecScore {
        all_bits: 0,
        all_bytes: 0,
        all_targets: 0,
        all_top1: 0,
        nov_bits: 0,
        nov_bytes: 0,
        nov_targets: 0,
        nov_top1: 0,
        eos_targets: 0,
        eos_top1: 0,
        swap_bits: 0,
        swap_bytes: 0,
    };
    let Some((ans_s, raw_ans_e)) = first_ans_span(&rec.mask) else {
        return Ok(out);
    };
    let ans_e = raw_ans_e.min(ans_s + 256).min(rec.tokens.len());
    for t in 0..ans_e.saturating_sub(1) {
        apply_state_cut(&mut s, cut);
        let pred = prep.step_greedy(rec.tokens[t], &mut s).map_err(|e| e.to_string())?;
        let pos = t + 1;
        if pos >= ans_s && pos < ans_e {
            let tgt = rec.tokens[pos];
            let mass = prep
                .target_q48_mass(s.last_hidden_coarse_q15(), s.last_hidden_fine_q15(), tgt)
                .map_err(|e| e.to_string())?;
            let b = u128::from(bits_q12(mass).map_err(|e| format!("{e:?}"))?);
            let nb = u128::from(id_bytes[usize::from(tgt)]);
            out.all_bits += b;
            out.all_bytes += nb;
            out.all_targets += 1;
            if pred == tgt {
                out.all_top1 += 1;
            }
            if rec.novel[pos] == 1 && rec.absent[pos] == 1 {
                out.nov_bits += b;
                out.nov_bytes += nb;
                out.nov_targets += 1;
                if pred == tgt {
                    out.nov_top1 += 1;
                }
            }
            if tgt == EOS_ID {
                out.eos_targets += 1;
                if pred == EOS_ID {
                    out.eos_top1 += 1;
                }
                break;
            }
        }
    }

    // Swapped prompt counterfactual matching `antigravity-7/butterfly-v4/src/main.rs` exactly:
    // replace leading prompt prefix (`donor.tokens[..donor.first_ans_start]`) + target first answer span.
    if !swap_prompt.is_empty() {
        s.reset();
        for &tok in swap_prompt {
            apply_state_cut(&mut s, cut);
            let _ = prep.step_greedy(tok, &mut s).map_err(|e| e.to_string())?;
        }
        for pos in ans_s..ans_e {
            let tgt = rec.tokens[pos];
            let mass = prep
                .target_q48_mass(s.last_hidden_coarse_q15(), s.last_hidden_fine_q15(), tgt)
                .map_err(|e| e.to_string())?;
            let b = u128::from(bits_q12(mass).map_err(|e| format!("{e:?}"))?);
            out.swap_bits += b;
            out.swap_bytes += u128::from(id_bytes[usize::from(tgt)]);
            if tgt == EOS_ID {
                break;
            }
            if pos + 1 < ans_e {
                apply_state_cut(&mut s, cut);
                let _ = prep.step_greedy(tgt, &mut s).map_err(|e| e.to_string())?;
            }
        }
    }
    Ok(out)
}

fn eval_devtune_parallel(
    m: &ButterflyV4Model,
    recs: &[DevRecord],
    id_bytes: &[u8],
    threads: usize,
    cut: StateCut,
) -> Res<Value> {
    let prep = ButterflyV4Prepared::from_model(m).map_err(|e| e.to_string())?;
    let n = recs.len();
    let prompts: Vec<Vec<u16>> = recs
        .iter()
        .map(|r| {
            let first_ans = r.mask.iter().position(|&mv| mv != 0).unwrap_or(r.tokens.len());
            r.tokens[..first_ans].to_vec()
        })
        .collect();
    let n_threads = threads.clamp(1, n.max(1));
    let chunk_size = n.div_ceil(n_threads);
    let mut results: Vec<Res<Vec<RecScore>>> = Vec::with_capacity(n_threads);

    thread::scope(|sc| {
        let mut handles = Vec::new();
        for tid in 0..n_threads {
            let lo = tid * chunk_size;
            let hi = (lo + chunk_size).min(n);
            if lo >= hi {
                continue;
            }
            let prep_ref = &prep;
            let prompts_ref = &prompts;
            handles.push(sc.spawn(move || -> Res<Vec<RecScore>> {
                let mut local = Vec::with_capacity(hi - lo);
                for (idx, rec) in recs.iter().enumerate().take(hi).skip(lo) {
                    let swap_idx = (idx + n / 2) % n;
                    local.push(score_one_record_e1(
                        prep_ref,
                        rec,
                        &prompts_ref[swap_idx],
                        id_bytes,
                        cut,
                    )?);
                }
                Ok(local)
            }));
        }
        for h in handles {
            match h.join() {
                Ok(res) => results.push(res),
                Err(_) => results.push(Err("worker thread panicked".to_owned())),
            }
        }
    });

    let mut all_bits = 0u128;
    let mut all_bytes = 0u128;
    let mut all_targets = 0u64;
    let mut all_top1 = 0u64;
    let mut nov_bits = 0u128;
    let mut nov_bytes = 0u128;
    let mut nov_targets = 0u64;
    let mut nov_top1 = 0u64;
    let mut eos_targets = 0u64;
    let mut eos_top1 = 0u64;
    let mut swap_bits = 0u128;
    let mut swap_bytes = 0u128;

    for chunk in results {
        for r in chunk? {
            all_bits += r.all_bits;
            all_bytes += r.all_bytes;
            all_targets += r.all_targets;
            all_top1 += r.all_top1;
            nov_bits += r.nov_bits;
            nov_bytes += r.nov_bytes;
            nov_targets += r.nov_targets;
            nov_top1 += r.nov_top1;
            eos_targets += r.eos_targets;
            eos_top1 += r.eos_top1;
            swap_bits += r.swap_bits;
            swap_bytes += r.swap_bytes;
        }
    }

    let e1_all = micro_bpb_from_q12(all_bits, all_bytes);
    let e1_nov = micro_bpb_from_q12(nov_bits, nov_bytes);
    let e1_swap = micro_bpb_from_q12(swap_bits, swap_bytes);
    let shuf_delta = (e1_swap as i64) - (e1_all as i64);

    Ok(json!({
        "e1_all_micro_bpb": e1_all,
        "e1_all_top1_pm": (all_top1 * 1000) / all_targets.max(1),
        "e1_nov_micro_bpb": e1_nov,
        "e1_nov_top1_pm": (nov_top1 * 1000) / nov_targets.max(1),
        "shuf_swapped_micro_bpb": e1_swap,
        "shuf_delta_micro_bpb": shuf_delta,
        "gold_eos_top1": eos_top1,
        "gold_eos_targets": eos_targets,
    }))
}

fn mechanism_ablations(
    base: &ButterflyV4Model,
    recs: &[DevRecord],
    id_bytes: &[u8],
    threads: usize,
) -> Res<Value> {
    let base_res = eval_devtune_parallel(base, recs, id_bytes, threads, StateCut::None)?;
    let base_all = base_res["e1_all_micro_bpb"].as_u64().unwrap_or(0) as i64;
    let base_nov = base_res["e1_nov_micro_bpb"].as_u64().unwrap_or(0) as i64;
    let base_shuf = base_res["shuf_delta_micro_bpb"].as_i64().unwrap_or(0);

    // (name, weight edit, per-token state cut, "no path from earlier tokens is left").
    type AblationSpec = (&'static str, Box<dyn Fn(&mut ButterflyV4Model)>, StateCut, bool);
    let variants: Vec<AblationSpec> = vec![
        (
            // `value_out` diag = 0 makes `val_y`, the bound write, the carry (it starts at 0) and
            // so the whole S3 block output exactly 0. The shift-mix history only reaches the
            // residual through this block, so this removes EVERY path from earlier tokens, and
            // the current token's own S3 write with it. It is not a carry-only ablation.
            "zero_s3_block_output",
            Box::new(|m: &mut ButterflyV4Model| {
                for l in &mut m.layers {
                    l.value_out.diag_q12.fill(0);
                }
            }),
            StateCut::None,
            true,
        ),
        (
            // Weights untouched; every layer's carry is zeroed before each token. The S3 block
            // still writes the current token; earlier tokens reach it only through the shift-mix
            // taps (7 per layer, stacked across layers: a reach of up to 7 tokens per layer).
            "zero_carry_each_token",
            Box::new(|_m: &mut ButterflyV4Model| {}),
            StateCut::Carry,
            false,
        ),
        (
            // Weights untouched; carry and shift-mix history zeroed before each token: the model
            // sees the current token only, with its S3 write, FFN and PKM intact.
            "zero_carry_and_shift_hist_each_token",
            Box::new(|_m: &mut ButterflyV4Model| {}),
            StateCut::CarryAndShiftHist,
            true,
        ),
        (
            "zero_shift_mix_hist_taps1_7",
            Box::new(|m: &mut ButterflyV4Model| {
                let d = m.cfg.dim;
                for l in &mut m.layers {
                    l.shift_mix_q15[d..].fill(0);
                }
            }),
            StateCut::None,
            false,
        ),
        (
            "zero_reglu_ffn",
            Box::new(|m: &mut ButterflyV4Model| {
                for l in &mut m.layers {
                    for b in &mut l.ffn_out {
                        b.diag_q12.fill(0);
                    }
                }
            }),
            StateCut::None,
            false,
        ),
        (
            "zero_pkm_8head",
            Box::new(|m: &mut ButterflyV4Model| {
                for l in &mut m.layers {
                    l.pkm.values.fill(0);
                }
            }),
            StateCut::None,
            false,
        ),
        (
            "zero_head_proj_coarse",
            Box::new(|m: &mut ButterflyV4Model| {
                m.head_proj_coarse.diag_q12.fill(0);
            }),
            StateCut::None,
            false,
        ),
        (
            "zero_head_proj_fine",
            Box::new(|m: &mut ButterflyV4Model| {
                m.head_proj_fine.diag_q12.fill(0);
            }),
            StateCut::None,
            false,
        ),
    ];
    let n_variants = variants.len();

    eprintln!(
        "  [ablation 0/{n_variants}] baseline: E1_all={} E1_nov={} shuf={} eos={}/{}",
        base_all,
        base_nov,
        base_shuf,
        base_res["gold_eos_top1"],
        base_res["gold_eos_targets"],
    );
    let mut abl_rows = Vec::new();
    for (vi, (name, mutator, cut, no_cross_token_path)) in variants.into_iter().enumerate() {
        let mut cloned = base.clone();
        mutator(&mut cloned);
        let r = eval_devtune_parallel(&cloned, recs, id_bytes, threads, cut)?;
        let e_all = r["e1_all_micro_bpb"].as_u64().unwrap_or(0) as i64;
        let e_nov = r["e1_nov_micro_bpb"].as_u64().unwrap_or(0) as i64;
        let shuf = r["shuf_delta_micro_bpb"].as_i64().unwrap_or(0);
        eprintln!(
            "  [ablation {}/{n_variants}] {name}: E1_all={e_all} ({:+}) E1_nov={e_nov} ({:+}) shuf={shuf} ({:+}) eos={}",
            vi + 1,
            e_all - base_all,
            e_nov - base_nov,
            shuf - base_shuf,
            r["gold_eos_top1"],
        );
        // With no path from earlier tokens the prompt cannot change an answer score, so the
        // swapped-prompt delta must be exactly 0. Anything else means the cut leaked.
        if no_cross_token_path && shuf != 0 {
            return Err(format!(
                "FAIL-CLOSED: {name} leaves no path from earlier tokens but shuf_delta={shuf}"
            ));
        }
        abl_rows.push(json!({
            "ablation": name,
            "no_cross_token_path": no_cross_token_path,
            "e1_all_micro_bpb": e_all,
            "delta_e1_all_micro_bpb": e_all - base_all,
            "e1_nov_micro_bpb": e_nov,
            "delta_e1_nov_micro_bpb": e_nov - base_nov,
            "shuf_delta_micro_bpb": shuf,
            "delta_shuf_micro_bpb": shuf - base_shuf,
            "gold_eos_top1": r["gold_eos_top1"],
        }));
    }

    Ok(json!({
        "records": recs.len(),
        "baseline": base_res,
        "ablations": abl_rows,
    }))
}

fn rank_of_target_in_64(scores: &[i32; 64], tgt: usize) -> usize {
    let t = scores[tgt];
    scores
        .iter()
        .enumerate()
        .filter(|&(i, &sc)| sc > t || (sc == t && i < tgt))
        .count()
}

fn find_first_4gram_loop(gen: &[u16]) -> Option<(usize, usize)> {
    let mut seen: BTreeMap<[u16; 4], usize> = BTreeMap::new();
    for i in 0..gen.len().saturating_sub(3) {
        let g = [gen[i], gen[i + 1], gen[i + 2], gen[i + 3]];
        if let Some(&prev) = seen.get(&g) {
            return Some((i, i - prev));
        }
        seen.insert(g, i);
    }
    None
}

fn decode_u16(tok: &ByteBpeTokenizer, ids: &[u16]) -> String {
    let v: Vec<u32> = ids.iter().map(|&x| u32::from(x)).collect();
    tok.decode(&v)
}

fn e2_e3_autopsy(
    m: &ButterflyV4Model,
    recs: &[DevRecord],
    m2_dir: &Path,
    tok_path: &Path,
) -> Res<Value> {
    let tok_raw = read_and_pin(tok_path, PIN_TOKENIZER_SHA256, "tokenizer.json")?;
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&tok_raw)
        .ok_or_else(|| "failed to load ByteBpeTokenizer".to_owned())?;
    let proto = DialogueProtocol::literal_roles_v2(&tok).map_err(|e| format!("{e}"))?;
    let enc = proto.bind(&tok).map_err(|e| format!("{e}"))?;
    let m2_in_raw = read_and_pin(&m2_dir.join("inputs.json"), PIN_M2_INPUTS_SHA256, "m2 inputs.json")?;
    let m2_lb_raw = read_and_pin(&m2_dir.join("labels.json"), PIN_M2_LABELS_SHA256, "m2 labels.json")?;
    let m2_in: Value = serde_json::from_slice(&m2_in_raw).map_err(|e| e.to_string())?;
    let m2_lb: Value = serde_json::from_slice(&m2_lb_raw).map_err(|e| e.to_string())?;

    let d = m.cfg.dim;
    let head_shift = ButterflyV4Model::head_dot_shift(d);
    let prep = ButterflyV4Prepared::from_model(m).map_err(|e| e.to_string())?;

    // 1. E2 Loop Autopsy on first 64 DEV-tune prompts
    let mut loop_onsets = Vec::new();
    let mut period_hist: BTreeMap<usize, usize> = BTreeMap::new();
    let mut eos_hits = 0usize;
    let mut loop_hits = 0usize;
    let mut e2_samples = Vec::new();
    let mut eos_rank_at_gold_sum = 0u64;
    let mut eos_gold_count = 0u64;
    let mut eos_mass_at_gold_pm_sum = 0u128;

    let eos_slot = usize::from(m.vocab_perm[usize::from(EOS_ID)]);
    let eos_c = eos_slot / HIER_FINE;
    let eos_f = eos_slot % HIER_FINE;

    for (idx, rec) in recs.iter().take(64).enumerate() {
        let first_ans = rec.mask.iter().position(|&mv| mv != 0).unwrap_or(rec.tokens.len());
        if first_ans == 0 || first_ans >= rec.tokens.len() {
            continue;
        }
        // Measure EOS rank at actual gold EOS positions in the record
        let mut s_gold = prep.new_session();
        for t in 0..rec.tokens.len().saturating_sub(1) {
            let _ = prep.step_greedy(rec.tokens[t], &mut s_gold).map_err(|e| e.to_string())?;
            if rec.mask[t + 1] != 0 && rec.tokens[t + 1] == EOS_ID {
                let hc = s_gold.last_hidden_coarse_q15();
                let hf = s_gold.last_hidden_fine_q15();
                let mut cs = [0i32; HIER_COARSE];
                for (c, out) in cs.iter_mut().enumerate() {
                    *out = head_dot_q15_local(hc, &m.coarse_centroids[c * d..(c + 1) * d], head_shift);
                }
                let mut fs = [0i32; HIER_FINE];
                for (f, out) in fs.iter_mut().enumerate() {
                    let sl = eos_c * HIER_FINE + f;
                    *out = head_dot_q15_local(hf, &m.readout_emb[sl * d..(sl + 1) * d], head_shift);
                }
                let rc = rank_of_target_in_64(&cs, eos_c);
                let rf = rank_of_target_in_64(&fs, eos_f);
                eos_rank_at_gold_sum += (rc * 64 + rf) as u64;
                let mass = prep.target_q48_mass(hc, hf, EOS_ID).map_err(|e| e.to_string())?;
                eos_mass_at_gold_pm_sum += (u128::from(mass) * 1000) >> 48;
                eos_gold_count += 1;
            }
        }

        // Unwrapped greedy generation from prompt
        let mut sess = prep.new_session();
        let mut last = 0u16;
        for &t in &rec.tokens[..first_ans] {
            last = prep.step_greedy(t, &mut sess).map_err(|e| e.to_string())?;
        }
        let mut gen = Vec::with_capacity(128);
        let mut hit_eos = false;
        for _ in 0..128 {
            if last == EOS_ID {
                hit_eos = true;
                break;
            }
            gen.push(last);
            last = prep.step_greedy(last, &mut sess).map_err(|e| e.to_string())?;
        }
        if hit_eos {
            eos_hits += 1;
        }
        let loop_info = find_first_4gram_loop(&gen);
        if let Some((onset, period)) = loop_info {
            loop_hits += 1;
            loop_onsets.push(onset);
            let bucket = period.min(16);
            *period_hist.entry(bucket).or_insert(0) += 1;
        }
        if idx < 6 {
            let p_tail = &rec.tokens[first_ans.saturating_sub(48)..first_ans];
            let g_ans: Vec<u16> = rec.tokens[first_ans..]
                .iter()
                .copied()
                .take_while(|&t| t != EOS_ID)
                .take(48)
                .collect();
            e2_samples.push(json!({
                "rec_idx": idx,
                "hit_eos": hit_eos,
                "gen_len": gen.len(),
                "loop_onset_step": loop_info.map(|x| x.0),
                "loop_period": loop_info.map(|x| x.1),
                "prompt_tail": decode_u16(&tok, p_tail),
                "gold_prefix": decode_u16(&tok, &g_ans),
                "model_reply": decode_u16(&tok, &gen[..gen.len().min(64)]),
            }));
        }
    }
    loop_onsets.sort_unstable();
    let median_onset = if loop_onsets.is_empty() {
        0
    } else {
        loop_onsets[loop_onsets.len() / 2]
    };

    // 2. E3 (`m2-fresh256`) Opening Coarse-vs-Fine Decomposition (all 256 active rows)
    let cases = m2_in["cases"].as_array().ok_or("missing cases in m2 inputs")?;
    let labels = m2_lb["cases"].as_array().ok_or("missing cases in m2 labels")?;
    let mut lbl_map: BTreeMap<String, String> = BTreeMap::new();
    for l in labels {
        let id = l["id"].as_str().unwrap_or("").to_owned();
        let acc = l["answers"]["accepted"]
            .as_array()
            .and_then(|a| a.first())
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_owned();
        lbl_map.insert(id, acc);
    }

    let mut e3_rows = 0usize;
    let mut first_exact_hits = 0usize;
    let mut first_coarse_hits = 0usize;
    let mut first_fine_given_coarse = 0usize;
    let mut first_coarse_rank_sum = 0u64;
    let mut first_fine_rank_sum = 0u64;
    let mut first_nonspace_coarse_hits = 0usize;
    let mut first_nonspace_fine_given_coarse = 0usize;
    let mut first_nonspace_exact_hits = 0usize;
    let mut pred_open_hist: BTreeMap<u16, usize> = BTreeMap::new();
    let mut e3_samples = Vec::new();
    let mut gold_in_reply_contains = 0usize;

    let space_id: u16 = tok.encode(" ").first().copied().unwrap_or(223) as u16;

    for (ci, case) in cases.iter().enumerate() {
        let id = case["id"].as_str().unwrap_or("");
        let Some(gold_str) = lbl_map.get(id) else {
            continue;
        };
        let mut context_texts: Vec<String> = Vec::new();
        if let Some(segs) = case["segments"].as_array() {
            for seg in segs {
                if seg["kind"].as_str() == Some("Context") {
                    if let Some(tids) = seg["token_ids"].as_array() {
                        let ids: Vec<u32> = tids
                            .iter()
                            .filter_map(|v| v.as_u64().map(|u| u as u32))
                            .collect();
                        context_texts.push(tok.decode(&ids));
                    }
                }
            }
        }
        let q_ids: Vec<u32> = case["query_ids"]
            .as_array()
            .map(|a| a.iter().filter_map(|v| v.as_u64().map(|u| u as u32)).collect())
            .unwrap_or_default();
        let query_text = tok.decode(&q_ids);
        let mut msgs: Vec<Message<'_>> = Vec::with_capacity(context_texts.len() + 1);
        for t in &context_texts {
            msgs.push(Message {
                role: "user",
                content: t.as_str(),
            });
        }
        msgs.push(Message {
            role: "user",
            content: query_text.as_str(),
        });
        let prompt_ids: Vec<u16> = enc
            .encode_assistant_prefix(&msgs)
            .tokens
            .into_iter()
            .map(|x| x as u16)
            .collect();

        // Gold answer under Protocol-2 typically starts with `" "` + gold_str or gold_str directly.
        let gold_with_space: Vec<u16> = tok
            .encode(&format!(" {gold_str}"))
            .into_iter()
            .map(|x| x as u16)
            .collect();
        let gold_raw: Vec<u16> = tok.encode(gold_str).into_iter().map(|x| x as u16).collect();
        if gold_with_space.is_empty() || gold_raw.is_empty() {
            continue;
        }
        let g0 = gold_with_space[0];
        let g_nonspace = gold_with_space
            .iter()
            .copied()
            .find(|&t| t != space_id)
            .unwrap_or(gold_raw[0]);

        let mut sess = prep.new_session();
        let mut pred0 = 0u16;
        for &t in &prompt_ids {
            pred0 = prep.step_greedy(t, &mut sess).map_err(|e| e.to_string())?;
        }
        *pred_open_hist.entry(pred0).or_insert(0) += 1;

        let hc0 = sess.last_hidden_coarse_q15().to_vec();
        let hf0 = sess.last_hidden_fine_q15().to_vec();
        let g0_slot = usize::from(m.vocab_perm[usize::from(g0)]);
        let g0_c = g0_slot / HIER_FINE;
        let g0_f = g0_slot % HIER_FINE;
        let mut cs = [0i32; HIER_COARSE];
        for (c, out) in cs.iter_mut().enumerate() {
            *out = head_dot_q15_local(&hc0, &m.coarse_centroids[c * d..(c + 1) * d], head_shift);
        }
        let mut fs = [0i32; HIER_FINE];
        for (f, out) in fs.iter_mut().enumerate() {
            let sl = g0_c * HIER_FINE + f;
            *out = head_dot_q15_local(&hf0, &m.readout_emb[sl * d..(sl + 1) * d], head_shift);
        }
        let rc0 = rank_of_target_in_64(&cs, g0_c);
        let rf0 = rank_of_target_in_64(&fs, g0_f);
        first_coarse_rank_sum += rc0 as u64;
        first_fine_rank_sum += rf0 as u64;
        if rc0 == 0 {
            first_coarse_hits += 1;
        }
        if rf0 == 0 {
            first_fine_given_coarse += 1;
        }
        if pred0 == g0 {
            first_exact_hits += 1;
        }

        // Teacher-force single leading space (`g0 == space_id`) to score first content token `g_nonspace`!
        let mut sess_ns = sess.clone();
        let pred_ns = prep.step_greedy(space_id, &mut sess_ns).map_err(|e| e.to_string())?;
        let hc_ns = sess_ns.last_hidden_coarse_q15();
        let hf_ns = sess_ns.last_hidden_fine_q15();
        let gns_slot = usize::from(m.vocab_perm[usize::from(g_nonspace)]);
        let gns_c = gns_slot / HIER_FINE;
        let gns_f = gns_slot % HIER_FINE;
        let mut cs_ns = [0i32; HIER_COARSE];
        for (c, out) in cs_ns.iter_mut().enumerate() {
            *out = head_dot_q15_local(hc_ns, &m.coarse_centroids[c * d..(c + 1) * d], head_shift);
        }
        let mut fs_ns = [0i32; HIER_FINE];
        for (f, out) in fs_ns.iter_mut().enumerate() {
            let sl = gns_c * HIER_FINE + f;
            *out = head_dot_q15_local(hf_ns, &m.readout_emb[sl * d..(sl + 1) * d], head_shift);
        }
        if rank_of_target_in_64(&cs_ns, gns_c) == 0 {
            first_nonspace_coarse_hits += 1;
        }
        if rank_of_target_in_64(&fs_ns, gns_f) == 0 {
            first_nonspace_fine_given_coarse += 1;
        }
        if pred_ns == g_nonspace {
            first_nonspace_exact_hits += 1;
        }

        // Free-run 32 tokens to inspect actual E3 reply & substring containment
        let mut gen = Vec::with_capacity(32);
        let mut cur = pred0;
        let mut hit_eos = false;
        for _ in 0..32 {
            if cur == EOS_ID {
                hit_eos = true;
                break;
            }
            gen.push(cur);
            cur = prep.step_greedy(cur, &mut sess).map_err(|e| e.to_string())?;
        }
        let reply = decode_u16(&tok, &gen);
        if reply.to_lowercase().contains(&gold_str.trim_end_matches('.').to_lowercase()) {
            gold_in_reply_contains += 1;
        }
        if ci < 6 {
            e3_samples.push(json!({
                "id": id,
                "gold": gold_str,
                "gold_nonspace_surface": decode_u16(&tok, &[g_nonspace]),
                "pred_after_space_surface": decode_u16(&tok, &[pred_ns]),
                "hit_eos": hit_eos,
                "reply_32": reply,
            }));
        }
        e3_rows += 1;
    }

    let mut top_open: Vec<(usize, u16, String)> = pred_open_hist
        .into_iter()
        .map(|(tid, cnt)| (cnt, tid, decode_u16(&tok, &[tid])))
        .collect();
    top_open.sort_by_key(|b| std::cmp::Reverse(b.0));
    let top8_open: Vec<Value> = top_open
        .into_iter()
        .take(8)
        .map(|(cnt, tid, surf)| json!({"id": tid, "count": cnt, "surface": surf}))
        .collect();

    Ok(json!({
        "e2_64_prompts": {
            "prompts": 64,
            "natural_eos": eos_hits,
            "fourgram_loops": loop_hits,
            "median_loop_onset_step": median_onset,
            "loop_period_hist_capped16": period_hist,
            "gold_eos_positions_scored": eos_gold_count,
            "mean_eos_combined_rank_at_gold": eos_rank_at_gold_sum / eos_gold_count.max(1),
            "mean_eos_q48_mass_pm_at_gold": (eos_mass_at_gold_pm_sum / u128::from(eos_gold_count.max(1))) as u64,
            "samples": e2_samples,
        },
        "e3_m2_fresh256_active": {
            "rows": e3_rows,
            "first_tok_coarse_hits": first_coarse_hits,
            "first_tok_fine_given_coarse_hits": first_fine_given_coarse,
            "first_tok_exact_hits": first_exact_hits,
            "first_tok_mean_coarse_rank": first_coarse_rank_sum / (e3_rows.max(1) as u64),
            "first_tok_mean_fine_rank": first_fine_rank_sum / (e3_rows.max(1) as u64),
            "after_space_content_coarse_hits": first_nonspace_coarse_hits,
            "after_space_content_fine_given_coarse_hits": first_nonspace_fine_given_coarse,
            "after_space_content_exact_hits": first_nonspace_exact_hits,
            "reply32_contains_gold_substr": gold_in_reply_contains,
            "top8_opening_tokens": top8_open,
            "samples": e3_samples,
        }
    }))
}

fn opt_flag<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    args.windows(2)
        .find(|w| w[0] == name)
        .map(|w| w[1].as_str())
}

/// What the report's fields measure, written into the report so the evidence file explains itself.
fn field_definitions() -> Value {
    json!({
        "micro_bpb": "bits per byte times 1e6 over DEV-tune first-answer-span targets, capped at 256 tokens per record",
        "e1_nov": "targets with novel == 1 and absent == 1, the same subset the antigravity-7 trainer reports",
        "shuf_delta_micro_bpb": "answer score after another record's prompt (index + n/2) minus the score after the true prompt; near 0 means the answer prediction barely uses the prompt",
        "gold_eos": "records whose gold end-of-answer token falls inside the scored span, and how many the model ranks first there",
        "ablation.no_cross_token_path": "true when the edit leaves no path from earlier tokens; the tool refuses to write a report unless shuf_delta is exactly 0 on such a row",
        "ablation.zero_s3_block_output": "value_out diag zeroed: the whole S3 block output is 0, which removes every path from earlier tokens and the current token's own S3 write; not a carry-only ablation",
        "ablation.zero_carry_each_token": "weights untouched, carry zeroed before each token: the only memory left is the shift-mix taps, the last 7 inputs each layer keeps; taps stack across layers, so earlier tokens still reach up to 7 tokens per layer back (7 x layers in total)",
        "ablation.zero_carry_and_shift_hist_each_token": "weights untouched, carry and shift-mix history zeroed before each token: current token only",
        "activation_census.population": "the first records_sampled DEV-tune records, at most 256 tokens each; every traced token's final hidden vectors are compared with ButterflyV4Model::step and a mismatch aborts the run, so instrument_parity_diffs is 0 by construction",
        "activation_census.rms_fields": "s3_out_rms, ffn_out_rms, pkm_out_rms, resid_x_rms, final_h_norm_rms and the head_proj deltas are means over traced tokens of each token's floored RMS, not pooled RMS; all but resid_x_rms are taken before the residual add",
        "activation_census.live_gate_keep_pm": "1000 minus the mean S3 write gate over all quaternions and traced tokens; a mean, so it does not give any one quaternion's retention horizon",
        "activation_census.live_gate_write_ppm_by_class": "mean S3 write gate per class q mod 8, in parts per million of a full write, over traced tokens; the gate is the one the model applies, after the band shift; class c of a banded model can write at most 1e6 >> c",
        "weight_census.gate_bias_baseline_write_ppm_by_class": "the same class table read from the gate biases alone (rotor input 0), so it is the write rate a token with no rotor signal gets",
        "weight_census.carry_band_code": "0: no bands, the gate is used as computed; 1: octave bands, the gate of quaternion q is shifted right by q mod 8",
        "activation_census.pkm_slot_coverage_pm": "distinct product-key slots touched, bounded by traced tokens times top-k, so it depends on total_tokens_traced",
        "activation_census.q24_prob_sum": "taken on the fast serving path over at most 8 records",
        "weight_census.emb_vs_readout_cosine": "mean_cos_pm averages all 4096 hierarchy slots; slots_0_63_mean_cos_pm averages the 64 slots of coarse cell 0",
    })
}

fn run_xray(args: &[String]) -> Res<()> {
    let ckpt_path = PathBuf::from(opt_flag(args, "--ckpt").ok_or("missing --ckpt")?);
    let eval_dir = PathBuf::from(opt_flag(args, "--eval-dir").ok_or("missing --eval-dir")?);
    let m2_dir = PathBuf::from(opt_flag(args, "--m2-dir").ok_or("missing --m2-dir")?);
    let tok_path = PathBuf::from(opt_flag(args, "--tokenizer").ok_or("missing --tokenizer")?);
    let out_path = PathBuf::from(opt_flag(args, "--out").ok_or("missing --out")?);
    let split = opt_flag(args, "--split").unwrap_or("dev-tune");
    let threads: usize = opt_flag(args, "--threads")
        .and_then(|s| s.parse().ok())
        .unwrap_or(8);

    verify_split_allowed(split)?;
    let raw = fs::read(&ckpt_path).map_err(|e| format!("read ckpt: {e}"))?;
    let sha = sha256_hex(&raw);
    let model = ButterflyV4Model::from_bytes(&raw).map_err(|e| e.to_string())?;
    let (recs, id_bytes) = load_devtune_records(&eval_dir, split, 256)?;
    if recs.len() != 256 {
        return Err(format!("expected 256 dev-tune records, got {}", recs.len()));
    }

    eprintln!("[v4-xray] {} ({} B, sha256={}): weight census...", ckpt_path.display(), raw.len(), &sha[..12]);
    let wc = weight_census(&model)?;
    eprintln!("[v4-xray] activation & calibration census (16 recs, every traced token checked against step)...");
    let ac = activation_census(&model, &recs, 16)?;
    eprintln!("[v4-xray] exact 256-record mechanism ablations ({threads} threads)...");
    let abl = mechanism_ablations(&model, &recs, &id_bytes, threads)?;
    eprintln!("[v4-xray] E2 loop & E3 m2-fresh256 opening autopsy...");
    let aut = e2_e3_autopsy(&model, &recs, &m2_dir, &tok_path)?;

    let report = json!({
        "schema": "uor-r4.gate1-v4-xray/3",
        "definitions": field_definitions(),
        "artifact_bytes": raw.len(),
        "artifact_sha256": sha,
        "split": split,
        "weight_census": wc,
        "activation_census": ac,
        "mechanism_ablations": abl,
        "e2_e3_autopsy": aut,
    });
    if let Some(parent) = out_path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    fs::write(&out_path, serde_json::to_string_pretty(&report).unwrap()).map_err(|e| e.to_string())?;
    let mut keys: BTreeSet<&str> = BTreeSet::new();
    if let Some(obj) = report.as_object() {
        for k in obj.keys() {
            keys.insert(k.as_str());
        }
    }
    println!(
        "v4-xray DONE: {} ({} keys) -> {}",
        &sha[..12],
        keys.len(),
        out_path.display()
    );
    Ok(())
}

/// Per-layer squared distance between two carry states, in per-mille of the sum of their squared
/// norms: `0` = identical, `1000` = uncorrelated, `2000` = opposite.
fn carry_divergence_pm(a: &[Vec<i32>], b: &[Vec<i32>]) -> Vec<u64> {
    a.iter()
        .zip(b)
        .map(|(la, lb)| {
            let mut num = 0u128;
            let mut den = 0u128;
            for (&x, &y) in la.iter().zip(lb) {
                let (x, y) = (i128::from(x), i128::from(y));
                num += ((x - y) * (x - y)) as u128;
                den += (x * x + y * y) as u128;
            }
            (num * 1000).checked_div(den).map_or(0, |v| v as u64)
        })
        .collect()
}

/// Answer-token counts at which the memory-horizon rows are reported.
const HORIZON_STEPS: [usize; 13] = [0, 1, 2, 3, 4, 6, 8, 12, 16, 24, 32, 48, 64];

fn target_bits_q12(
    prep: &ButterflyV4Prepared,
    s: &ButterflyV4FastSession,
    tgt: u16,
) -> Res<u128> {
    let mass = prep
        .target_q48_mass(s.last_hidden_coarse_q15(), s.last_hidden_fine_q15(), tgt)
        .map_err(|e| e.to_string())?;
    Ok(u128::from(bits_q12(mass).map_err(|e| format!("{e:?}"))?))
}

/// Memory horizon: how long does the carry remember which prompt it read?
///
/// Two sessions read two different DEV-tune prompts (the record's own, and the prompt of record
/// `index + n/2`), then both read the SAME gold answer tokens. After `k` shared tokens the report
/// gives the per-layer distance between the two carries and how far apart the two sessions score
/// the next gold token. A carry that keeps the prompt stays apart; one that forgets it converges.
fn run_horizon(args: &[String]) -> Res<()> {
    let ckpt_path = PathBuf::from(opt_flag(args, "--ckpt").ok_or("missing --ckpt")?);
    let eval_dir = PathBuf::from(opt_flag(args, "--eval-dir").ok_or("missing --eval-dir")?);
    let out_path = PathBuf::from(opt_flag(args, "--out").ok_or("missing --out")?);
    let split = opt_flag(args, "--split").unwrap_or("dev-tune");

    verify_split_allowed(split)?;
    let raw = fs::read(&ckpt_path).map_err(|e| format!("read ckpt: {e}"))?;
    let sha = sha256_hex(&raw);
    let model = ButterflyV4Model::from_bytes(&raw).map_err(|e| e.to_string())?;
    let (recs, _id_bytes) = load_devtune_records(&eval_dir, split, 256)?;
    if recs.len() != 256 {
        return Err(format!("expected 256 dev-tune records, got {}", recs.len()));
    }
    let prep = ButterflyV4Prepared::from_model(&model).map_err(|e| e.to_string())?;
    let n = recs.len();
    let n_layers = model.cfg.layers;
    let max_k = HORIZON_STEPS[HORIZON_STEPS.len() - 1];

    let mut div_sum = vec![vec![0u64; n_layers]; max_k + 1];
    let mut cnt = vec![0u64; max_k + 1];
    let mut bits_true = vec![0u128; max_k + 1];
    let mut bits_swap = vec![0u128; max_k + 1];
    let mut abs_dbits = vec![0u128; max_k + 1];
    let mut prompt_lens: Vec<usize> = Vec::new();

    for (idx, rec) in recs.iter().enumerate() {
        let Some((ans_s, raw_ans_e)) = first_ans_span(&rec.mask) else {
            continue;
        };
        let ans_e = raw_ans_e.min(ans_s + 256).min(rec.tokens.len());
        let donor = &recs[(idx + n / 2) % n];
        // One boundary rule for both prompts: the tokens before the first answer span.
        let Some((donor_first, _)) = first_ans_span(&donor.mask) else {
            continue;
        };
        if ans_e <= ans_s {
            continue;
        }
        let mut s_true = prep.new_session();
        let mut s_swap = prep.new_session();
        for &tok in &rec.tokens[..ans_s] {
            let _ = prep.step_greedy(tok, &mut s_true).map_err(|e| e.to_string())?;
        }
        for &tok in &donor.tokens[..donor_first] {
            let _ = prep.step_greedy(tok, &mut s_swap).map_err(|e| e.to_string())?;
        }
        prompt_lens.push(ans_s);
        for k in 0..=max_k {
            let pos = ans_s + k;
            if pos >= ans_e {
                break;
            }
            let tgt = rec.tokens[pos];
            for (acc, v) in div_sum[k].iter_mut().zip(carry_divergence_pm(&s_true.carry, &s_swap.carry)) {
                *acc += v;
            }
            let bt = target_bits_q12(&prep, &s_true, tgt)?;
            let bs = target_bits_q12(&prep, &s_swap, tgt)?;
            bits_true[k] += bt;
            bits_swap[k] += bs;
            abs_dbits[k] += bt.abs_diff(bs);
            cnt[k] += 1;
            if tgt == EOS_ID {
                break;
            }
            let _ = prep.step_greedy(tgt, &mut s_true).map_err(|e| e.to_string())?;
            let _ = prep.step_greedy(tgt, &mut s_swap).map_err(|e| e.to_string())?;
        }
    }

    prompt_lens.sort_unstable();
    let milli = |sum: u128, c: u64| -> u64 {
        ((sum * 1000) / (u128::from(c.max(1)) * u128::from(LOG2_SCALE))) as u64
    };
    let mut rows = Vec::new();
    for &k in &HORIZON_STEPS {
        if cnt[k] == 0 {
            continue;
        }
        let per_layer: Vec<u64> = div_sum[k].iter().map(|&v| v / cnt[k]).collect();
        eprintln!(
            "  [horizon k={k:>2}] records={} carry_divergence_pm={per_layer:?} |dbits|={}m",
            cnt[k],
            milli(abs_dbits[k], cnt[k]),
        );
        rows.push(json!({
            "shared_answer_tokens": k,
            "records": cnt[k],
            "carry_divergence_pm_per_layer": per_layer,
            "mean_next_token_millibits_true_prompt": milli(bits_true[k], cnt[k]),
            "mean_next_token_millibits_swapped_prompt": milli(bits_swap[k], cnt[k]),
            "mean_abs_delta_millibits": milli(abs_dbits[k], cnt[k]),
        }));
    }

    let report = json!({
        "schema": "uor-r4.gate1-v4-xray-horizon/1",
        "artifact_bytes": raw.len(),
        "artifact_sha256": sha,
        "split": split,
        "definitions": {
            "design": "two fast-path sessions read two different DEV-tune prompts (the record's own, and that of record index + n/2), then both read the same gold answer tokens of the record's first answer span",
            "shared_answer_tokens": "k gold answer tokens read by both sessions after their different prompts; the row describes the state that predicts answer token k",
            "carry_divergence_pm_per_layer": "mean over records of the squared distance between the two S3 carries divided by the sum of their squared norms, per mille: 0 identical, 1000 uncorrelated, 2000 opposite",
            "mean_abs_delta_millibits": "mean over records of the absolute difference, in thousandths of a bit, between the two sessions' cost of the same next gold token",
            "records": "records whose first answer span has more than k tokens before its end-of-answer token; it falls as k grows, so rows at large k describe longer answers only",
        },
        "records_used": prompt_lens.len(),
        "true_prompt_tokens_min": prompt_lens.first().copied().unwrap_or(0),
        "true_prompt_tokens_median": prompt_lens.get(prompt_lens.len() / 2).copied().unwrap_or(0),
        "true_prompt_tokens_max": prompt_lens.last().copied().unwrap_or(0),
        "rows": rows,
    });
    if let Some(parent) = out_path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    fs::write(&out_path, serde_json::to_string_pretty(&report).unwrap()).map_err(|e| e.to_string())?;
    println!("v4-xray horizon DONE: {} -> {}", &sha[..12], out_path.display());
    Ok(())
}

fn main() -> Res<()> {
    let args: Vec<String> = env::args().collect();
    if args.get(1).map(String::as_str) == Some("horizon") {
        return run_horizon(&args[2..]);
    }
    run_xray(&args[1..])
}

#[cfg(test)]
mod horizon_tests {
    use super::*;

    #[test]
    fn carry_divergence_is_zero_identical_1000_disjoint_2000_opposite() {
        let a = vec![vec![300, -400, 0, 0], vec![0, 0, 0, 0]];
        let same = a.clone();
        let disjoint = vec![vec![0, 0, 500, 0], vec![0, 0, 0, 0]];
        let opposite = vec![vec![-300, 400, 0, 0], vec![0, 0, 0, 0]];
        assert_eq!(carry_divergence_pm(&a, &same), vec![0, 0]);
        assert_eq!(carry_divergence_pm(&a, &disjoint), vec![1000, 0]);
        assert_eq!(carry_divergence_pm(&a, &opposite), vec![2000, 0]);
    }

    /// The row flagged `no_cross_token_path` rests on this: with the carry and the shift-mix
    /// history zeroed before every token, the state after a token does not depend on what came
    /// before it. Two controls show that each path alone still carries the history in this
    /// model, so the equality cannot pass because a path was dead to begin with.
    #[test]
    fn full_state_cut_leaves_no_path_from_earlier_tokens() {
        use uor_r4_native_vector::butterfly_rotor::LossKind;
        use uor_r4_native_vector::butterfly_rotor_v4::ButterflyV4Config;
        let cfg = ButterflyV4Config {
            vocab: 256,
            dim: 32,
            layers: 2,
            reglu_branches: 2,
            pkm_heads: 4,
            pkm_sub_keys: 4,
            loss_kind: LossKind::HuiBelkinRescaledSquare { pos_weight_k: 64 },
            seed: 99,
        };
        let mut m = ButterflyV4Model::new(cfg).unwrap();
        // A fresh model starts with shift-mix taps 1..7 at zero. Give them weight, so the
        // shift-mix history is a live path that the cut has to close.
        let d = m.cfg.dim;
        for l in &mut m.layers {
            l.shift_mix_q15[d..].fill(4096);
        }
        let prep = ButterflyV4Prepared::from_model(&m).unwrap();
        let state_after = |history: &[u16], cut: &dyn Fn(&mut ButterflyV4FastSession)| {
            let mut s = prep.new_session();
            for &tok in history.iter().chain(&[42u16]) {
                cut(&mut s);
                let _ = prep.step_greedy(tok, &mut s).unwrap();
            }
            (s.last_hidden_coarse_q15().to_vec(), s.last_hidden_fine_q15().to_vec())
        };
        let full = |s: &mut ButterflyV4FastSession| apply_state_cut(s, StateCut::CarryAndShiftHist);
        let carry_only = |s: &mut ButterflyV4FastSession| apply_state_cut(s, StateCut::Carry);
        let shift_hist_only = |s: &mut ButterflyV4FastSession| {
            for h in &mut s.shift_hist {
                h.fill(0);
            }
        };
        let a: [u16; 9] = [5, 12, 33, 7, 19, 3, 88, 140, 201];
        let b: [u16; 9] = [9, 250, 1, 64, 2, 77, 13, 21, 6];
        assert_eq!(state_after(&a, &full), state_after(&b, &full));
        // Control 1: with only the carry cut, the shift-mix history still carries the past.
        assert_ne!(state_after(&a, &carry_only), state_after(&b, &carry_only));
        // Control 2: with only the shift-mix history cut, the carry still carries the past.
        assert_ne!(state_after(&a, &shift_hist_only), state_after(&b, &shift_hist_only));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use uor_r4_native_vector::butterfly_rotor::LossKind;
    use uor_r4_native_vector::butterfly_rotor_v4::ButterflyV4Config;

    #[test]
    fn fail_closed_refuses_dev_test() {
        assert!(verify_split_allowed("dev-tune").is_ok());
        assert!(verify_split_allowed("dev-test").is_err());
        assert!(verify_split_allowed("test").is_err());
    }

    #[test]
    fn int_cosine_permille_is_exact() {
        assert_eq!(int_cos_pm_i16(&[1000, 0, -500, 250], &[1000, 0, -500, 250]), 1000);
        assert_eq!(int_cos_pm_i16(&[1000, 0, -500, 250], &[-1000, 0, 500, -250]), -1000);
        assert_eq!(int_cos_pm_i16(&[1000, 0, 0, 0], &[0, 1000, 0, 0]), 0);
    }

    #[test]
    fn activation_census_self_verifies_zero_diff_vs_step() {
        let cfg = ButterflyV4Config {
            vocab: 256,
            dim: 32,
            layers: 2,
            reglu_branches: 2,
            pkm_heads: 4,
            pkm_sub_keys: 4,
            loss_kind: LossKind::HuiBelkinRescaledSquare { pos_weight_k: 64 },
            seed: 99,
        };
        let rec = DevRecord {
            tokens: vec![0, 5, 12, 33, 7, 19, 1],
            mask: vec![0, 0, 0, 1, 1, 1, 1],
            novel: vec![0, 0, 0, 1, 0, 1, 0],
            absent: vec![0, 0, 0, 1, 0, 1, 0],
        };
        // Band code 0 (the saved control's layout) and band code 1 (octave bands).
        let mut baseline_tables = Vec::new();
        for band_code in [0u8, 1u8] {
            let mut m = ButterflyV4Model::new(cfg).unwrap();
            m.init_carry_bands(band_code).unwrap();
            let ac = activation_census(&m, std::slice::from_ref(&rec), 1).unwrap();
            assert_eq!(ac["instrument_parity_diffs"], 0, "band code {band_code}");
            assert_eq!(ac["instrument_parity_checked_tokens"], 7);
            let live = ac["per_layer"][0]["live_gate_write_ppm_by_class"].as_array().unwrap();
            assert_eq!(live.len(), GATE_CLASSES);
            let wc = weight_census(&m).unwrap();
            assert_eq!(wc["carry_band_code"], band_code);
            let table: Vec<u64> = wc["per_layer"][0]["gate_bias_baseline_write_ppm_by_class"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_u64().unwrap())
                .collect();
            baseline_tables.push(table);
        }
        // An untrained banded model writes g = 1/2 shifted by the class: 1/2, 1/4, ... 1/256.
        let banded = &baseline_tables[1];
        assert_eq!(banded.len(), GATE_CLASSES);
        for (c, &got) in banded.iter().enumerate() {
            let want = 500_000u64 >> c;
            assert!(got.abs_diff(want) <= 100, "class {c}: {got} vs {want}");
        }
        // The unbanded bias ladder starts from the same write rates, class for class.
        let ladder = &baseline_tables[0];
        for c in 0..GATE_CLASSES {
            assert!(ladder[c].abs_diff(banded[c]) <= 100, "class {c}: {} vs {}", ladder[c], banded[c]);
        }
    }
}
