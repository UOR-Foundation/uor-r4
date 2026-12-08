//! UOR4 `.uor-r4.bin` writer, byte-identical to `export_uor_r4_binary` in train_uor_r4_gpu.py with
//! the B4 fix (stored scale = max(mean|w|, 1e-6), q = rint(w / scale)), checked by gate G3.
//!
//! Layout: 16-byte header `<IIII` (magic 0x34524F55, version 1 dense / 2 MoE, manifest length,
//! manifest length padded to 4), the JSON manifest `{config, tokenizerJson, tensors}`, zero padding,
//! then each tensor's payload padded to 4 bytes; offsets are relative to the payload start.

use serde_json::{json, Map, Value};

use crate::config::{Cfg, Weights};
use crate::{numpy, pyjson, studio};

/// The exporter's per-tensor statistics, computed in numpy's order and precision.
struct Stats {
    snr_db: f64,
    zero_frac: f64,
}

fn ternary_stats(w: &[f32], rows: usize, cols: usize, p: &studio::W1) -> Stats {
    let bpr = p.blocks;
    let n = rows * bpr * 32;
    // w_blocks: the padded matrix, viewed flat.
    let wb = |i: usize| -> f32 {
        let (r, c) = (i / (bpr * 32), i % (bpr * 32));
        if c < cols {
            w[r * cols + c]
        } else {
            0.0
        }
    };
    let q = |i: usize| -> i32 {
        let blk = i / 32;
        let j = i % 32;
        let (sign, mag) = (p.bits[blk * 2], p.bits[blk * 2 + 1]);
        if mag >> j & 1 == 0 {
            0
        } else if sign >> j & 1 == 1 {
            -1
        } else {
            1
        }
    };
    // sig = float(np.sum(w_blocks * w_blocks))                     (float32 products, float32 sum)
    let sig = numpy::sum_f32(|i| wb(i) * wb(i), n) as f64;
    // recon = q * scales[:, None] (int32 × float32 → float64); err = np.sum((w_blocks - recon) ** 2)
    let err = numpy::sum_f64(
        |i| {
            let recon = q(i) as f64 * p.scales[i / 32] as f64;
            let d = wb(i) as f64 - recon;
            d * d
        },
        n,
    );
    let snr_db = if sig > 0.0 { 10.0 * (sig / err.max(1e-12)).log10() } else { 40.0 };
    let zeros = (0..n).filter(|&i| q(i) == 0).count();
    Stats { snr_db, zero_frac: zeros as f64 / n as f64 }
}

fn push(payload: &mut Vec<u8>, raw: &[u8]) -> usize {
    let start = payload.len();
    payload.extend_from_slice(raw);
    while payload.len() % 4 != 0 {
        payload.push(0);
    }
    start
}

fn u32_bytes(v: &[u32]) -> Vec<u8> {
    v.iter().flat_map(|x| x.to_le_bytes()).collect()
}

fn f32_bytes(v: &[f32]) -> Vec<u8> {
    v.iter().flat_map(|x| x.to_le_bytes()).collect()
}

/// Build the whole file in memory.
pub fn export_bytes(cfg: &Cfg, weights: &Weights, tokenizer_json: &Value, model_id: &str) -> Vec<u8> {
    assert_eq!(cfg.planes, 1, "the exporter implements 1-plane ternary");
    let mut payload = Vec::new();
    let mut tensors = Vec::new();
    let (mut snrs, mut zeros) = (Vec::new(), Vec::new());
    let mut orig_bytes = 0usize;
    for e in cfg.export_order() {
        let t = weights.get(&e.key).unwrap_or_else(|| panic!("missing weight {}", e.key));
        if e.ternary {
            let (rows, cols) = (t.shape[0], t.shape[1]);
            orig_bytes += rows * cols * 2;
            let (p, _) = studio::w1_pack(&t.data, rows, cols);
            let s = ternary_stats(&t.data, rows, cols, &p);
            snrs.push(s.snr_db);
            zeros.push(s.zero_frac);
            let bits = u32_bytes(&p.bits);
            let scales = f32_bytes(&p.scales);
            let mut m = Map::new();
            m.insert("name".into(), json!(e.name));
            m.insert("kind".into(), json!("ternary"));
            m.insert("rows".into(), json!(rows));
            m.insert("cols".into(), json!(cols));
            m.insert("blocksPerRow".into(), json!(p.blocks));
            m.insert("numPlanes".into(), json!(cfg.planes));
            m.insert("snrDb".into(), json!(s.snr_db));
            m.insert("zeroFraction".into(), json!(s.zero_frac));
            m.insert("bitsOffset".into(), json!(push(&mut payload, &bits)));
            m.insert("bitsBytes".into(), json!(bits.len()));
            m.insert("scalesOffset".into(), json!(push(&mut payload, &scales)));
            m.insert("scalesBytes".into(), json!(scales.len()));
            tensors.push(Value::Object(m));
        } else {
            let raw = f32_bytes(&t.data);
            let mut m = Map::new();
            m.insert("name".into(), json!(e.name));
            m.insert("kind".into(), json!("f32"));
            m.insert("f32Offset".into(), json!(push(&mut payload, &raw)));
            m.insert("f32Bytes".into(), json!(raw.len()));
            tensors.push(Value::Object(m));
        }
    }
    let arch = if cfg.is_moe() { "uor-hopf-moe" } else { "bitnet" };
    let mut c = Map::new();
    c.insert("modelId".into(), json!(model_id));
    c.insert("architecture".into(), json!(arch));
    c.insert("vocabSize".into(), json!(cfg.vocab));
    c.insert("hiddenSize".into(), json!(cfg.hidden));
    c.insert("intermediateSize".into(), json!(cfg.inter));
    c.insert("numLayers".into(), json!(cfg.layers));
    c.insert("numAttentionHeads".into(), json!(cfg.heads));
    c.insert("numKeyValueHeads".into(), json!(cfg.kv_heads));
    c.insert("headDim".into(), json!(cfg.head_dim()));
    c.insert("rmsNormEps".into(), json!(1e-5f64));
    c.insert("ropeTheta".into(), json!(10000.0f64));
    c.insert("maxSeqLen".into(), json!(cfg.max_seq));
    c.insert("tieWordEmbeddings".into(), json!(true));
    c.insert("numPlanes".into(), json!(cfg.planes));
    c.insert("originalBytes".into(), json!(orig_bytes));
    c.insert("convertedBytes".into(), json!(payload.len()));
    c.insert("avgSnrDb".into(), json!(numpy::mean_f64(&snrs)));
    c.insert("avgSparsity".into(), json!(numpy::mean_f64(&zeros)));
    if cfg.is_moe() {
        c.insert("numExperts".into(), json!(cfg.num_experts));
        c.insert("numExpertsPerToken".into(), json!(cfg.top_k));
        c.insert("expertIntermediateSize".into(), json!(cfg.expert_inter));
    }
    let mut manifest = Map::new();
    manifest.insert("config".into(), Value::Object(c));
    manifest.insert("tokenizerJson".into(), tokenizer_json.clone());
    manifest.insert("tensors".into(), Value::Array(tensors));
    let mb = pyjson::dumps(&Value::Object(manifest)).into_bytes();
    let padded = (mb.len() + 3) & !3;
    let version: u32 = if cfg.is_moe() { 2 } else { 1 };
    let mut out = Vec::with_capacity(16 + padded + payload.len());
    for x in [0x34524F55u32, version, mb.len() as u32, padded as u32] {
        out.extend_from_slice(&x.to_le_bytes());
    }
    out.extend_from_slice(&mb);
    out.resize(16 + padded, 0);
    out.extend_from_slice(&payload);
    out
}

/// Write atomically (`<path>.tmp` then rename), as the Python exporter does.
pub fn export(cfg: &Cfg, weights: &Weights, tokenizer_json: &Value, model_id: &str, path: &std::path::Path) -> std::io::Result<()> {
    let tmp = path.with_extension("bin.tmp");
    std::fs::write(&tmp, export_bytes(cfg, weights, tokenizer_json, model_id))?;
    std::fs::rename(tmp, path)
}
