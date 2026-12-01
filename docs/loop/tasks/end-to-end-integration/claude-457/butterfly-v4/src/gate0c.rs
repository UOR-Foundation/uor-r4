//! claude-459 Gate 0c (owner directive after Gate 0b): a direct integer pointer from the read's
//! picks into the output head (`KvCopyGate` in `butterfly_kvread.rs`), and a high-entropy
//! novel-fact test of it.
//!
//! - `gate0c-plant`: the mandatory pre-check. A read whose only visible entry holds a token the
//!   head does not emit there, with the gate at 32768, must emit exactly that token on the CPU
//!   reference, the prepared CPU path and the CUDA eval kernel, with 0 diffs.
//!
//! The whole module needs the CUDA build (`main.rs` gates it).

use crate::gate0::{BOS_ID, KV_SEED_SALT};
use crate::{flag_val, opt_flag, sha256_hex, Res};
use serde_json::json;
use std::fs;
use std::path::PathBuf;
use uor_r4_native_vector::butterfly_rotor_v4::{ButterflyV4Model, ButterflyV4Prepared};

/// The gate's bias that puts `g` at 32768 when `w = 0` (`2 * 16384`).
const PLANT_BIAS_Q14: i16 = 16_384;

/// Greedy choices of one sequence through the prepared CPU path, resetting at every BOS after the
/// first (as the eval kernel's `reset_on_bos` does), with the read's picks and gate per position.
fn cpu_trace(prepared: &ButterflyV4Prepared, seq: &[u16]) -> Res<Vec<(u16, Vec<(usize, i32)>, i32)>> {
    let mut s = prepared.new_session();
    let mut out = Vec::new();
    for (pos, &t) in seq.iter().enumerate() {
        if t == BOS_ID && pos > 0 {
            s.reset();
        }
        let g = prepared.step_greedy(t, &mut s).map_err(|e| e.to_string())?;
        let (picks, gate) = match s.kv_last.as_ref() {
            Some(k) => (k.picked.iter().copied().zip(k.p.iter().copied()).collect(), k.g),
            None => (Vec::new(), 0),
        };
        out.push((g, picks, gate));
    }
    Ok(out)
}

/// Greedy choices of the reference model (`ButterflyV4Model::step`), same resets.
fn reference_trace(model: &ButterflyV4Model, seq: &[u16]) -> Res<Vec<u16>> {
    let mut s = model.new_session();
    let mut out = Vec::new();
    for (pos, &t) in seq.iter().enumerate() {
        if t == BOS_ID && pos > 0 {
            s.reset();
        }
        out.push(model.step(t, &mut s).map_err(|e| e.to_string())?.greedy_token);
    }
    Ok(out)
}

/// `gate0c-plant`: the planted unseen-token pre-check on `--base` (pinned) with a fresh read and
/// pointer. Fails closed on any miss or diff.
pub fn cmd_gate0c_plant(args: &[String]) -> Res<()> {
    use crate::read_and_pin;
    let base = PathBuf::from(flag_val(args, "--base")?);
    let base_pin = flag_val(args, "--base-sha256")?;
    let out = PathBuf::from(flag_val(args, "--out")?);
    let seed: u64 = opt_flag(args, "--seed")
        .and_then(|s| s.parse().ok())
        .unwrap_or(20_261_130);
    let want: usize = opt_flag(args, "--tokens").and_then(|s| s.parse().ok()).unwrap_or(8);
    if out.exists() {
        return Err(format!("refusing to overwrite {}", out.display()));
    }
    let bytes = read_and_pin(&base, Some(base_pin.as_str()), "base checkpoint")?;
    let mut model = ButterflyV4Model::from_bytes(&bytes).map_err(|e| e.to_string())?;
    if model.kv.is_some() {
        return Err("the base already carries a read".to_owned());
    }
    model.enable_kv_read(seed ^ KV_SEED_SALT).map_err(|e| e.to_string())?;
    model.enable_copy_pointer().map_err(|e| e.to_string())?;
    {
        let gate = model.kv.as_mut().and_then(|k| k.copy.as_mut()).ok_or("no gate")?;
        gate.b_q14[0] = PLANT_BIAS_Q14;
    }
    // The same file with the pointer off (`w = 0`, `b = 0`, so `g = 0`).
    let mut ablated = model.clone();
    {
        let gate = ablated.kv.as_mut().and_then(|k| k.copy.as_mut()).ok_or("no gate")?;
        gate.w.iter_mut().for_each(|w| *w = 0);
        gate.b_q14[0] = 0;
    }
    let prepared = ButterflyV4Prepared::from_model(&model).map_err(|e| e.to_string())?;
    let prepared_ab = ButterflyV4Prepared::from_model(&ablated).map_err(|e| e.to_string())?;
    let vocab = model.cfg.vocab;

    // Two layouts per planted token `x`: right after BOS, and after a BOS that hides an earlier
    // context, so the only visible entry is `x`'s own (its weight is then 32768 by construction).
    let context: [u16; 4] = [300, 301, 302, 303];
    let filler: u16 = 2;
    let layouts = |x: u16| -> Vec<(Vec<u16>, usize)> {
        vec![
            (vec![BOS_ID, x, filler], 1),
            (
                vec![
                    BOS_ID, context[0], context[1], context[2], context[3], BOS_ID, x, filler,
                ],
                6,
            ),
        ]
    };

    // Tokens from the top of the vocabulary that the pointer-off model does not emit there.
    let mut planted: Vec<u16> = Vec::new();
    let mut skipped: Vec<u16> = Vec::new();
    let mut cand = vocab as u32 - 1;
    while planted.len() < want && cand > 2 {
        let x = cand as u16;
        cand -= 1;
        let mut emits = false;
        for (seq, at) in layouts(x) {
            if cpu_trace(&prepared_ab, &seq)?[at].0 == x {
                emits = true;
            }
        }
        if emits {
            skipped.push(x);
        } else {
            planted.push(x);
        }
    }
    if planted.len() < want {
        return Err(format!("only {} candidate tokens found", planted.len()));
    }

    // CPU: reference, prepared, and the pointer-off control.
    let mut records: Vec<Vec<u16>> = Vec::new();
    let mut cases = Vec::new();
    let (mut cpu_hits, mut ref_hits, mut ablated_hits, mut cpu_read_ok) = (0usize, 0usize, 0usize, 0usize);
    let mut cpu_traces = Vec::new();
    for &x in &planted {
        for (seq, at) in layouts(x) {
            let tr = cpu_trace(&prepared, &seq)?;
            let rf = reference_trace(&model, &seq)?;
            let ab = cpu_trace(&prepared_ab, &seq)?;
            let (g, picks, gate) = &tr[at];
            let read_ok = picks.len() == 1 && picks[0].1 == 32_768 && *gate == 32_768;
            cpu_hits += usize::from(*g == x);
            ref_hits += usize::from(rf[at] == x);
            ablated_hits += usize::from(ab[at].0 == x);
            cpu_read_ok += usize::from(read_ok);
            cases.push(json!({
                "planted": x, "sequence": seq, "at": at,
                "cpu_prepared": g, "cpu_reference": rf[at], "pointer_off": ab[at].0,
                "picks": picks, "g": gate,
            }));
            records.push(seq.clone());
            cpu_traces.push(tr);
        }
    }

    // GPU: the eval kernel over the same records, every position against the prepared path.
    let max_len = records.iter().map(Vec::len).max().unwrap_or(2);
    let adam = uor_r4_native_vector::butterfly_rotor_v4::ButterflyV4AdamState::zeros_for(&model);
    let gpu = crate::cuda_backend::gpu::CudaV4ButterflyEngine::new(&model, &adam, 1, max_len)?;
    let (mut ft, mut fm, mut offs, mut lens) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for s in &records {
        offs.push(ft.len() as u64);
        lens.push(s.len() as u32);
        ft.extend_from_slice(s);
        fm.extend(std::iter::repeat(1u8).take(s.len()));
    }
    let (_m, greedy, reads) = gpu.eval_records_with_reads(&ft, &fm, &offs, &lens, true)?;
    let (mut gpu_hits, mut tok_diffs, mut gate_diffs, mut gpu_read_ok, mut checked) =
        (0usize, 0usize, 0usize, 0usize, 0usize);
    let mut ci = 0usize;
    for &x in &planted {
        for (_, at) in layouts(x) {
            let (s, tr) = (&records[ci], &cpu_traces[ci]);
            let off = offs[ci] as usize;
            for pos in 0..s.len() - 1 {
                checked += 1;
                if greedy[off + pos + 1] != tr[pos].0 {
                    tok_diffs += 1;
                }
                if reads.g.is_empty() || reads.g[ci * reads.max_seq + pos] != tr[pos].2 {
                    gate_diffs += 1;
                }
            }
            gpu_hits += usize::from(greedy[off + at + 1] == x);
            let row = ci * reads.max_seq + at;
            let ok = reads.nsel[row] == 1 && reads.p[row * 8] == 32_768 && reads.g.get(row) == Some(&32_768);
            gpu_read_ok += usize::from(ok);
            cases[ci]["gpu"] = json!(greedy[off + at + 1]);
            ci += 1;
        }
    }
    let n = records.len();
    let pass = cpu_hits == n
        && ref_hits == n
        && gpu_hits == n
        && ablated_hits == 0
        && cpu_read_ok == n
        && gpu_read_ok == n
        && tok_diffs == 0
        && gate_diffs == 0;
    let report = json!({
        "unit": "claude-459", "what": "gate0c-plant", "base_sha256": base_pin,
        "pointer_file_sha256": sha256_hex(&model.to_bytes()), "seed": seed,
        "plant_bias_q14": PLANT_BIAS_Q14, "planted_tokens": planted, "skipped_emitted_without_pointer": skipped,
        "cases": n, "cpu_prepared_hits": cpu_hits, "cpu_reference_hits": ref_hits, "gpu_hits": gpu_hits,
        "pointer_off_hits": ablated_hits, "cpu_reads_single_full_weight": cpu_read_ok,
        "gpu_reads_single_full_weight": gpu_read_ok, "positions_checked": checked,
        "gpu_cpu_token_diffs": tok_diffs, "gpu_cpu_gate_diffs": gate_diffs, "pass": pass,
        "detail": cases,
    });
    fs::write(&out, serde_json::to_vec_pretty(&report).map_err(|e| e.to_string())?)
        .map_err(|e| format!("write {}: {e}", out.display()))?;
    println!(
        "[gate0c-plant] cases={n} cpu={cpu_hits} ref={ref_hits} gpu={gpu_hits} pointer_off={ablated_hits} reads cpu={cpu_read_ok} gpu={gpu_read_ok} diffs tok={tok_diffs} gate={gate_diffs} pass={pass}"
    );
    if !pass {
        return Err("gate0c-plant FAILED".to_owned());
    }
    Ok(())
}
