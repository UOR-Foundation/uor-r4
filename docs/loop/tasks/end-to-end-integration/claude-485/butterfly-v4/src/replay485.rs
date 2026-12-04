//! claude-485 O4: cross-machine replay digest (Wick GPU, Wick CPU, M1 laptop).
//!
//! `replay-prompts` cuts 64 fixed prompts from the pinned `D87` `dev-tune` token stream
//! (48 of 384 tokens and 16 of 1,100, so the 512-entry attention window wraps). The prompts
//! file holds D87 token ids and is never committed.
//!
//! `replay-digest --engine gpu|cpu` teacher-forces every prompt and hashes, for each position
//! i ≥ 1, the greedy id predicted for position i from tokens 0..i−1 (u16 LE) and the mass
//! given to token i (u64 LE). GPU: the eval kernel with `reset_on_bos`. CPU: the prepared serving path
//! (`step_greedy`, `target_q48_mass`), with a session reset at every mid-prompt BOS (id 0).

use crate::{flag_val, opt_flag, sha256_hex, Res};
#[cfg(feature = "cuda")]
use crate::{parse_uort_u16, read_and_pin};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::PathBuf;
use uor_r4_native_vector::butterfly_rotor_v4::{ButterflyV4Model, ButterflyV4Prepared};

const SHORT_N: usize = 48;
const SHORT_LEN: usize = 384;
const LONG_N: usize = 16;
const LONG_LEN: usize = 1_100;

#[cfg(feature = "cuda")]
pub fn cmd_replay_prompts(args: &[String]) -> Res<()> {
    let corpus = PathBuf::from(flag_val(args, "--corpus-dir")?);
    let out = PathBuf::from(flag_val(args, "--out")?);
    let bytes = read_and_pin(
        &corpus.join("dev-tune.tokens.u16"),
        Some(crate::PIN_DEVTUNE_TOK_SHA256),
        "dev-tune.tokens.u16",
    )?;
    let toks = parse_uort_u16(&bytes)?;
    let n = SHORT_N + LONG_N;
    if toks.len() < LONG_LEN * n {
        return Err(format!("dev-tune stream too short: {}", toks.len()));
    }
    // Evenly spaced, non-overlapping starts; every fourth prompt is a long one.
    let span = toks.len() / n;
    let mut prompts = Vec::with_capacity(n);
    for i in 0..n {
        let len = if i % 4 == 3 { LONG_LEN } else { SHORT_LEN };
        let s = i * span;
        prompts.push(toks[s..s + len].to_vec());
    }
    let longs = prompts.iter().filter(|p| p.len() > 512).count();
    if longs != LONG_N {
        return Err(format!("expected {LONG_N} long prompts, got {longs}"));
    }
    let v = json!({
        "schema": "uor-r4.claude-485-replay-prompts/1",
        "source": "D87 dev-tune.tokens.u16 (pinned)",
        "source_sha256": crate::PIN_DEVTUNE_TOK_SHA256,
        "prompts": prompts,
    });
    let text = serde_json::to_string(&v).map_err(|e| e.to_string())?;
    fs::write(&out, &text).map_err(|e| e.to_string())?;
    println!(
        "[replay-prompts] {n} prompts ({longs} > 512 tokens), sha256={} -> {}",
        sha256_hex(text.as_bytes()),
        out.display()
    );
    Ok(())
}

fn load_prompts(path: &PathBuf) -> Res<(String, Vec<Vec<u16>>)> {
    let raw = fs::read(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    let v: Value = serde_json::from_slice(&raw).map_err(|e| e.to_string())?;
    let prompts = v["prompts"]
        .as_array()
        .ok_or("prompts file has no prompts")?
        .iter()
        .map(|p| {
            p.as_array()
                .ok_or("prompt is not an array")
                .and_then(|a| {
                    a.iter()
                        .map(|t| t.as_u64().map(|x| x as u16).ok_or("bad token"))
                        .collect::<Result<Vec<u16>, _>>()
                })
                .map_err(str::to_owned)
        })
        .collect::<Res<Vec<_>>>()?;
    Ok((sha256_hex(&raw), prompts))
}

/// Per prompt: the (greedy, mass) pairs for positions 1..len.
fn cpu_rows(model: &ButterflyV4Model, prompts: &[Vec<u16>]) -> Res<Vec<Vec<(u16, u64)>>> {
    let prepared = ButterflyV4Prepared::from_model(model).map_err(|e| e.to_string())?;
    let mut out = Vec::with_capacity(prompts.len());
    for p in prompts {
        let mut sess = prepared.new_session();
        let mut rows = Vec::with_capacity(p.len().saturating_sub(1));
        for i in 0..p.len() - 1 {
            if i > 0 && p[i] == 0 {
                sess.reset();
            }
            let g = prepared
                .step_greedy(p[i], &mut sess)
                .map_err(|e| e.to_string())?;
            // The exit copy head's votes mix into the scores, as in the eval kernel.
            let votes = prepared.last_copy_votes(&sess);
            let m = prepared
                .target_q48_mass_with_votes(
                    sess.last_hidden_coarse_q15(),
                    sess.last_hidden_fine_q15(),
                    p[i + 1],
                    votes.as_ref(),
                )
                .map_err(|e| e.to_string())?;
            rows.push((g, m));
        }
        out.push(rows);
    }
    Ok(out)
}

#[cfg(feature = "cuda")]
fn gpu_rows(model: &ButterflyV4Model, prompts: &[Vec<u16>]) -> Res<Vec<Vec<(u16, u64)>>> {
    let adam = uor_r4_native_vector::butterfly_rotor_v4::ButterflyV4AdamState::zeros_for(model);
    let gpu = crate::cuda_backend::gpu::CudaV4ButterflyEngine::new(model, &adam, 1, 1)?;
    let mut flat = Vec::new();
    let mut mask = Vec::new();
    let mut offs = Vec::new();
    let mut lens = Vec::new();
    for p in prompts {
        offs.push(flat.len() as u64);
        lens.push(p.len() as u32);
        flat.extend_from_slice(p);
        mask.push(0u8);
        mask.extend(std::iter::repeat(1u8).take(p.len() - 1));
    }
    let (masses, greedy) = gpu.eval_records(&flat, &mask, &offs, &lens, true)?;
    Ok(prompts
        .iter()
        .zip(&offs)
        .map(|(p, &o)| {
            (1..p.len())
                .map(|i| (greedy[o as usize + i], masses[o as usize + i]))
                .collect()
        })
        .collect())
}

#[cfg(not(feature = "cuda"))]
fn gpu_rows(_: &ButterflyV4Model, _: &[Vec<u16>]) -> Res<Vec<Vec<(u16, u64)>>> {
    Err("rebuild with --features cuda for --engine gpu".to_owned())
}

pub fn cmd_replay_digest(args: &[String]) -> Res<()> {
    let ckpt = PathBuf::from(flag_val(args, "--ckpt")?);
    let prompts_path = PathBuf::from(flag_val(args, "--prompts")?);
    let out = PathBuf::from(flag_val(args, "--out")?);
    let engine = flag_val(args, "--engine")?;
    let label = opt_flag(args, "--label").unwrap_or_else(|| engine.clone());
    let raw = fs::read(&ckpt).map_err(|e| e.to_string())?;
    let model = ButterflyV4Model::from_bytes(&raw).map_err(|e| e.to_string())?;
    let (prompts_sha, prompts) = load_prompts(&prompts_path)?;
    let rows = match engine.as_str() {
        "cpu" => cpu_rows(&model, &prompts)?,
        "gpu" => gpu_rows(&model, &prompts)?,
        e => return Err(format!("--engine: expected cpu or gpu, got {e}")),
    };
    let mut all = Sha256::new();
    let mut per = Vec::with_capacity(rows.len());
    let mut positions = 0usize;
    for r in &rows {
        let mut h = Sha256::new();
        for &(g, m) in r {
            h.update(g.to_le_bytes());
            h.update(m.to_le_bytes());
        }
        let d = h.finalize();
        all.update(d);
        per.push(hex::encode(d));
        positions += r.len();
    }
    let v = json!({
        "schema": "uor-r4.claude-485-replay-digest/1",
        "label": label,
        "engine": engine,
        "artifact_sha256": sha256_hex(&raw),
        "attn_layers": model.attn.as_ref().map(|a| a.layers.clone()),
        "prompts_sha256": prompts_sha,
        "prompts": prompts.len(),
        "prompts_over_512": prompts.iter().filter(|p| p.len() > 512).count(),
        "positions": positions,
        "digest": hex::encode(all.finalize()),
        "per_prompt": per,
    });
    let text = serde_json::to_string_pretty(&v).map_err(|e| e.to_string())? + "\n";
    fs::write(&out, &text).map_err(|e| e.to_string())?;
    println!(
        "[replay-digest {label}] {} positions digest={}",
        positions, v["digest"]
    );
    Ok(())
}

/// `attn-stats --ckpt C --prompts P --out O`: teacher-forces the O4 prompts on the CPU reference
/// path (session reset at every mid-prompt BOS) and reports, per attention layer, the mean
/// sparsemax support size per head-step and the share of picks at distance ≥ 8 from the current
/// attention step (outside the last 8 positions), over all top-8 picks and over the support only.
pub fn cmd_attn_stats(args: &[String]) -> Res<()> {
    let ckpt = PathBuf::from(flag_val(args, "--ckpt")?);
    let prompts_path = PathBuf::from(flag_val(args, "--prompts")?);
    let out = PathBuf::from(flag_val(args, "--out")?);
    let raw = fs::read(&ckpt).map_err(|e| e.to_string())?;
    let model = ButterflyV4Model::from_bytes(&raw).map_err(|e| e.to_string())?;
    let (prompts_sha, prompts) = load_prompts(&prompts_path)?;
    let layers = model
        .attn
        .as_ref()
        .map(|a| a.layers.clone())
        .unwrap_or_default();
    if layers.is_empty() {
        return Err("checkpoint has no trunk attention".to_owned());
    }
    // Per layer: head-steps, support sum, picks, far picks, supported picks, far supported picks.
    let mut acc = vec![[0u64; 6]; layers.len()];
    for p in &prompts {
        let mut sess = model.new_session();
        for (i, &tok) in p.iter().enumerate() {
            if i > 0 && tok == 0 {
                sess.reset();
            }
            let rows = model
                .step_attn_picks(tok, &mut sess)
                .map_err(|e| e.to_string())?;
            for (li, (_, step, heads)) in rows.iter().enumerate() {
                let a = &mut acc[li];
                for (support, picks) in heads {
                    a[0] += 1;
                    a[1] += *support as u64;
                    for &(s, w) in picks {
                        let far = step.saturating_sub(s) >= 8;
                        a[2] += 1;
                        a[3] += u64::from(far);
                        if w > 0 {
                            a[4] += 1;
                            a[5] += u64::from(far);
                        }
                    }
                }
            }
        }
    }
    // Integer per-mille shares and milli-units (no floating point in the report).
    let milli = |n: u64, d: u64| if d == 0 { 0 } else { n * 1000 / d };
    let per: Vec<Value> = layers
        .iter()
        .zip(&acc)
        .map(|(l, a)| {
            json!({
                "layer": l,
                "head_steps": a[0],
                "mean_support_milli": milli(a[1], a[0]),
                "picks": a[2],
                "far_permille_all_picks": milli(a[3], a[2]),
                "supported_picks": a[4],
                "far_permille_supported": milli(a[5], a[4]),
            })
        })
        .collect();
    let v = json!({
        "schema": "uor-r4.claude-485-attn-stats/1",
        "artifact_sha256": sha256_hex(&raw),
        "prompts_sha256": prompts_sha,
        "prompts": prompts.len(),
        "far_rule": "attention step minus picked step >= 8",
        "layers": per,
    });
    let text = serde_json::to_string_pretty(&v).map_err(|e| e.to_string())? + "\n";
    fs::write(&out, &text).map_err(|e| e.to_string())?;
    println!("{text}");
    Ok(())
}

/// `replay-live-ckpt --out C`: the Stage-1 shape (D = 512, 10 layers, ReGLU ×4, PKM 8 × 32,
/// kv-ptr-adv exit head with output gain 256, attention at 2/4/6/8) from seed 20261128, with
/// live attention gains drawn from the SHEET's oracle ranges: g from [−2048, −64] ∪ [64, 2048],
/// gq and gk from [2048, 3840] ∪ [4352, 6144] (Q12). Used for O4's pre-smoke run.
pub fn cmd_replay_live_ckpt(args: &[String]) -> Res<()> {
    use uor_r4_native_vector::butterfly_rotor_v4::ButterflyV4Config;
    let out = PathBuf::from(flag_val(args, "--out")?);
    let seed = 20_261_128u64;
    let cfg = ButterflyV4Config {
        vocab: crate::HIER_VOCAB,
        dim: 512,
        layers: 10,
        reglu_branches: 4,
        pkm_heads: 8,
        pkm_sub_keys: 32,
        loss_kind: crate::LossKind::HuiBelkinRescaledSquare { pos_weight_k: 64 },
        seed,
    };
    let mut m = ButterflyV4Model::new(cfg).map_err(|e| e.to_string())?;
    m.enable_kv_read(seed ^ 0x4B56).map_err(|e| e.to_string())?;
    if let Some(kv) = m.kv.as_mut() {
        kv.o_gain_q12.iter_mut().for_each(|g| *g = 256);
    }
    m.enable_copy_pointer().map_err(|e| e.to_string())?;
    m.enable_advancing_copy().map_err(|e| e.to_string())?;
    m.enable_trunk_attn(vec![2, 4, 6, 8])
        .map_err(|e| e.to_string())?;
    let mut state = seed ^ 0x0485_0004;
    let mut next = |n: u64| {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (state >> 33) % n
    };
    let a = m.attn.as_mut().ok_or("attention not enabled")?;
    for b in &mut a.blocks {
        for g in &mut b.g_q12 {
            let mag = 64 + next(1985) as i16;
            *g = if next(2) == 0 { -mag } else { mag };
        }
        for g in b.gq_q12.iter_mut().chain(b.gk_q12.iter_mut()) {
            let r = next(3584) as i16;
            *g = if r < 1792 {
                2048 + r
            } else {
                4352 + (r - 1792)
            };
        }
    }
    let bytes = m.to_bytes();
    if ButterflyV4Model::from_bytes(&bytes).map_err(|e| e.to_string())? != m {
        return Err("live checkpoint does not round-trip".to_owned());
    }
    fs::write(&out, &bytes).map_err(|e| e.to_string())?;
    println!(
        "[replay-live-ckpt] {} B sha256={} -> {}",
        bytes.len(),
        sha256_hex(&bytes),
        out.display()
    );
    Ok(())
}

/// O5: `o5-roundtrip --ckpt A [--ckpt B ...] --out J`. Each file must parse and re-serialize to
/// the same bytes; a byte flip at the start, the flag byte (38), the middle, the attention
/// section's first byte (when present) and the checksum, and a one-byte truncation, must each
/// be refused. Exits with an error if any check fails.
pub fn cmd_o5_roundtrip(args: &[String]) -> Res<()> {
    let out = PathBuf::from(flag_val(args, "--out")?);
    let paths: Vec<PathBuf> = args
        .windows(2)
        .filter(|w| w[0] == "--ckpt")
        .map(|w| PathBuf::from(&w[1]))
        .collect();
    if paths.is_empty() {
        return Err("give at least one --ckpt".to_owned());
    }
    let mut rows = Vec::new();
    let mut pass = true;
    for p in &paths {
        let raw = fs::read(p).map_err(|e| format!("read {}: {e}", p.display()))?;
        let m = ButterflyV4Model::from_bytes(&raw).map_err(|e| format!("{}: {e}", p.display()))?;
        let same = m.to_bytes() == raw;
        let mut flips = vec![0usize, 38, raw.len() / 2, raw.len() - 1];
        if let Some(a) = m.attn.as_ref() {
            // The section is the last 4 + 4·blocks + 2·params bytes before the 8-byte checksum.
            let sec = 4 + 4 * a.blocks.len() + 2 * a.param_count();
            flips.push(raw.len() - 8 - sec);
        }
        let mut refused = Vec::new();
        for &at in &flips {
            let mut bad = raw.clone();
            bad[at] ^= 0x5A;
            refused.push(
                json!({"flip_at": at, "refused": ButterflyV4Model::from_bytes(&bad).is_err()}),
            );
        }
        let trunc_refused = ButterflyV4Model::from_bytes(&raw[..raw.len() - 1]).is_err();
        let all_refused = trunc_refused && refused.iter().all(|r| r["refused"] == true);
        pass &= same && all_refused;
        rows.push(json!({
            "file": p.file_name().map(|f| f.to_string_lossy().into_owned()),
            "bytes": raw.len(),
            "sha256": sha256_hex(&raw),
            "attn_layers": m.attn.as_ref().map(|a| a.layers.clone()),
            "has_read": m.kv.is_some(),
            "roundtrip_byte_identical": same,
            "tamper": refused,
            "truncation_refused": trunc_refused,
        }));
    }
    let v = json!({"schema": "uor-r4.claude-485-o5/1", "files": rows, "pass": pass});
    let text = serde_json::to_string_pretty(&v).map_err(|e| e.to_string())? + "\n";
    fs::write(&out, &text).map_err(|e| e.to_string())?;
    print!("{text}");
    if pass {
        Ok(())
    } else {
        Err("O5 FAILED".to_owned())
    }
}
