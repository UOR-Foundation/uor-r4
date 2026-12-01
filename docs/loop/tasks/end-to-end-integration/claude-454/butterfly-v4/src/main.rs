#![cfg_attr(not(feature = "cuda"), forbid(unsafe_code))]
#![cfg_attr(feature = "cuda", deny(unsafe_code))]
#![cfg_attr(not(feature = "cuda"), allow(dead_code))]

//! Gate 1 `UORBFY04` `ReGLU` Bilinear FFN, `8`-Head PKM, Untied Dual-Head, Carry-Preserving
//! `seq_len=512` Streaming & `D=512 L=10` vs `D=1024 L=6` (`antigravity-7`):
//! 100% pure-integer AOT CUDA trainer, exact GPU-vs-CPU finite parity oracle (`0` diffs across
//! `D=32/256/512/1024`, carry carryover, `reset_on_bos`, `4x`-EOS SFT & `ButterflyV4Prepared`),
//! strict unwrapped E2/E3/E4 evaluator, and zero-alloc Apple M1 serving bench (`bench-cpu`).

mod cuda_backend;

#[allow(dead_code, clippy::identity_op, clippy::manual_is_multiple_of)]
#[path = "../../../../../../../crates/uor-r4-integer/src/lawful_likelihood.rs"]
mod lawful_likelihood;

#[allow(dead_code, unused_imports)]
use cuda_backend::FlatV4AdamWBuffers;
use lawful_likelihood::bits_q12;
use lawful_likelihood::LOG2_SCALE;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
#[cfg(feature = "cuda")]
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::env;
use std::fs::{self, File};
use std::io::{BufReader, Read};
use std::path::{Path, PathBuf};
use std::time::Instant;
#[cfg(feature = "cuda")]
use uor_r4_core::answer_oracle::FrozenAnswers;
#[cfg(any(feature = "cuda", test))]
use uor_r4_native_vector::butterfly_rotor::build_frequency_balanced_vocab_perm;
use uor_r4_native_vector::butterfly_lookback::{
    ConversationLookback, LOOKBACK_BUCKETS, LOOKBACK_MIN_ORDER,
};
#[cfg(any(feature = "cuda", test))]
use uor_r4_native_vector::butterfly_lookback::lookback_rows_for_stream;
#[cfg(feature = "cuda")]
use uor_r4_native_vector::butterfly_lookback::{lookback_row, LOOKBACK_NO_ROW};
use uor_r4_native_vector::butterfly_rotor::{isqrt_u128, splitmix64, LossKind, HIER_VOCAB};
#[cfg(any(feature = "cuda", test))]
use uor_r4_native_vector::butterfly_rotor_v3::build_frequency_sorted_vocab_perm;
use uor_r4_native_vector::butterfly_rotor_v4::{
    ButterflyV4Config, ButterflyV4Model, ButterflyV4Prepared, CARRY_BAND_NONE,
};
#[cfg(feature = "cuda")]
use uor_r4_native_vector::butterfly_rotor_v4::CARRY_BAND_OCTAVE;
#[cfg(feature = "cuda")]
use uor_r4_tokenizer::dialogue::{DialogueProtocol, Message};
#[cfg(feature = "cuda")]
use uor_r4_tokenizer::ByteBpeTokenizer;

const EOS_ID: u16 = 1;
const UORT_HEADER_BYTES: usize = 64;
#[cfg(feature = "cuda")]
const PIN_HELDOUT_SHA256: &str = "e5f400b0e676791fd0458ce810163c5d2542adda80dccc8282f37d9ca8904cef";
const PIN_HELDOUT_TOKENS: usize = 6_194_589;
const PIN_STREAM_BYTES: u128 = 17_576_697;
#[cfg(feature = "cuda")]
const BAR_A_CONTEXT: usize = 384;
#[cfg(feature = "cuda")]
const BAR_A_WINDOWS: usize = 512;
#[cfg(feature = "cuda")]
const BAR_A_STRIDE: usize = 12_098;
#[cfg(feature = "cuda")]
const PIN_TOKENIZER_SHA256: &str =
    "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
#[cfg(feature = "cuda")]
const PIN_M2_INPUTS_SHA256: &str =
    "1de2fc28607eff6bc412eee41a259d806ee1479b7c925059f00e9d3b54afa99a";
#[cfg(feature = "cuda")]
const PIN_M2_LABELS_SHA256: &str =
    "3b5c54771b8dc62e3c30aef2b30de28c09dfe79625f333854af046e6e354e2be";
#[cfg(feature = "cuda")]
const PIN_TRAIN_TOK_SHA256: &str =
    "ca3d57b6c5b8cc6292acef0fcc3348f28ebbd0b888229a6e7328926839aa9670";
#[cfg(feature = "cuda")]
const PIN_TRAIN_MASK_SHA256: &str =
    "c90aaea431910dd82ccb277678b99fad3ef7ae78e1c8d6826aeabbc4c0f88292";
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

type Res<T> = std::result::Result<T, String>;

fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    hex::encode(h.finalize())
}

#[cfg_attr(not(feature = "cuda"), allow(dead_code))]
fn read_and_pin(path: &Path, expected_sha: Option<&str>, label: &str) -> Res<Vec<u8>> {
    let bytes = fs::read(path).map_err(|e| format!("read {label} {}: {e}", path.display()))?;
    let got = sha256_hex(&bytes);
    if let Some(expected) = expected_sha {
        if got != expected {
            return Err(format!(
                "SHA-256 mismatch on {label}: got {got}, expected {expected}"
            ));
        }
    }
    Ok(bytes)
}

/// Streams a large `.tokens.u16` (`UORT`) file to verify its FULL SHA-256 while retaining
/// only the first `max_tokens` tokens in memory (cutting peak RAM by ~3x on 737.5M `TRAIN`).
fn read_and_pin_prefix_uort(
    path: &Path,
    expected_sha: Option<&str>,
    max_tokens: usize,
    label: &str,
) -> Res<Vec<u16>> {
    let f = File::open(path).map_err(|e| format!("open {label} {}: {e}", path.display()))?;
    let mut rdr = BufReader::with_capacity(4 * 1024 * 1024, f);
    let mut hasher = Sha256::new();
    let mut hdr = [0u8; UORT_HEADER_BYTES];
    rdr.read_exact(&mut hdr)
        .map_err(|e| format!("read UORT header {label}: {e}"))?;
    if &hdr[..4] != b"UORT" {
        return Err(format!("invalid UORT magic in {label}"));
    }
    hasher.update(hdr);

    let mut out = Vec::with_capacity(max_tokens.min(262_144_000));
    let mut buf = vec![0u8; 4 * 1024 * 1024];
    let mut carry_byte: Option<u8> = None;
    let mut total_payload_bytes = 0u64;
    loop {
        let n = rdr
            .read(&mut buf)
            .map_err(|e| format!("stream {label}: {e}"))?;
        if n == 0 {
            break;
        }
        let chunk = &buf[..n];
        hasher.update(chunk);
        total_payload_bytes += n as u64;
        if out.len() < max_tokens {
            let mut idx = 0usize;
            if let Some(prev) = carry_byte.take() {
                out.push(u16::from_le_bytes([prev, chunk[0]]));
                idx = 1;
            }
            while idx + 1 < n && out.len() < max_tokens {
                out.push(u16::from_le_bytes([chunk[idx], chunk[idx + 1]]));
                idx += 2;
            }
            if idx < n && out.len() < max_tokens {
                carry_byte = Some(chunk[idx]);
            }
        }
    }
    if !total_payload_bytes.is_multiple_of(2) {
        return Err(format!("odd UORT payload byte count in {label}"));
    }
    let got = hex::encode(hasher.finalize());
    if let Some(expected) = expected_sha {
        if got != expected {
            return Err(format!(
                "SHA-256 mismatch on {label}: got {got}, expected {expected}"
            ));
        }
    }
    Ok(out)
}

/// Streams a large `.mask.u8` file to verify its FULL SHA-256 while retaining up to `max_bytes`.
fn read_and_pin_prefix_u8(
    path: &Path,
    expected_sha: Option<&str>,
    max_bytes: usize,
    label: &str,
) -> Res<Vec<u8>> {
    let f = File::open(path).map_err(|e| format!("open {label} {}: {e}", path.display()))?;
    let mut rdr = BufReader::with_capacity(4 * 1024 * 1024, f);
    let mut hasher = Sha256::new();
    let mut out = Vec::with_capacity(max_bytes.min(262_144_000));
    let mut buf = vec![0u8; 4 * 1024 * 1024];
    loop {
        let n = rdr
            .read(&mut buf)
            .map_err(|e| format!("stream {label}: {e}"))?;
        if n == 0 {
            break;
        }
        let chunk = &buf[..n];
        hasher.update(chunk);
        if out.len() < max_bytes {
            let take = (max_bytes - out.len()).min(n);
            out.extend_from_slice(&chunk[..take]);
        }
    }
    let got = hex::encode(hasher.finalize());
    if let Some(expected) = expected_sha {
        if got != expected {
            return Err(format!(
                "SHA-256 mismatch on {label}: got {got}, expected {expected}"
            ));
        }
    }
    Ok(out)
}

fn parse_uort_u16(bytes: &[u8]) -> Res<Vec<u16>> {
    if bytes.len() < UORT_HEADER_BYTES || &bytes[..4] != b"UORT" {
        return Err("invalid UORT header".to_owned());
    }
    let body = &bytes[UORT_HEADER_BYTES..];
    if !body.len().is_multiple_of(2) {
        return Err("odd UORT payload byte count".to_owned());
    }
    Ok(body
        .chunks_exact(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect())
}

fn micro_bpb_from_q12(bits_sum: u128, byte_count: u64) -> u64 {
    if byte_count == 0 {
        return 0;
    }
    let den = u128::from(LOG2_SCALE) * u128::from(byte_count);
    (((bits_sum * 1_000_000u128) + (den / 2)) / den) as u64
}

fn bar_a_stream_micro_bpb(bits_sum: u128, n_targets: u64) -> u64 {
    if n_targets == 0 {
        return 0;
    }
    let num = bits_sum * (PIN_HELDOUT_TOKENS as u128);
    let den = u128::from(LOG2_SCALE) * u128::from(n_targets) * PIN_STREAM_BYTES;
    (((num * 1_000_000u128) + (den / 2)) / den) as u64
}

fn empirical_se_micro_bpb(window_mbpbs: &[u64]) -> u64 {
    let w = window_mbpbs.len() as u128;
    if w < 2 {
        return 0;
    }
    let sum: u128 = window_mbpbs.iter().map(|&x| u128::from(x)).sum();
    let mean = sum / w;
    let mut sq = 0u128;
    for &x in window_mbpbs {
        let d = u128::from(x).abs_diff(mean);
        sq += d * d;
    }
    isqrt_u128(sq / (w * (w - 1))) as u64
}

fn flag_val(args: &[String], key: &str) -> Res<String> {
    args.windows(2)
        .find(|w| w[0] == key)
        .map(|w| w[1].clone())
        .ok_or_else(|| format!("missing required flag {key}"))
}

fn opt_flag(args: &[String], key: &str) -> Option<String> {
    args.windows(2).find(|w| w[0] == key).map(|w| w[1].clone())
}

fn has_flag(args: &[String], key: &str) -> bool {
    args.iter().any(|a| a == key)
}

// ---------------------------------------------------------------------------
// Carry-Preserving Dialogue-Aligned Stream Scheduler (`batch` contiguous lanes)
// ---------------------------------------------------------------------------

struct CarryStreamPlan {
    lanes_tok: Vec<Vec<u16>>,
    lanes_mask: Vec<Vec<u8>>,
    /// One look-back table row per lane token; empty unless the model has the read.
    lanes_lb: Vec<Vec<u16>>,
    steps: usize,
    total_tokens: u64,
    total_dialogues: usize,
}

/// Packs complete BOS-delimited dialogues from `tokens[start..end]` (deterministically shuffled
/// by `seed`) into `batch_size` contiguous streams so long dialogues (`512..2048+` tokens) flow
/// across consecutive `seq_len` steps with live `S³` carry and `8`-tap shift history, while
/// `reset_on_bos = true` cleanly resets carry & shift history at every new `<BOS> = 0`.
#[allow(clippy::too_many_arguments)]
fn build_carry_streams(
    tokens: &[u16],
    mask: &[u8],
    start: usize,
    end: usize,
    batch_size: usize,
    seq_len: usize,
    all_non_bos: bool,
    seed: u64,
) -> Res<CarryStreamPlan> {
    if tokens.len() != mask.len() || start >= end || end > tokens.len() {
        return Err("invalid token/mask slice for carry stream plan".to_owned());
    }
    if batch_size == 0 || seq_len < 2 {
        return Err("batch_size must be >= 1 and seq_len >= 2".to_owned());
    }
    // Advance `start` to first BOS = 0 so every dialogue is complete.
    let mut cur = start;
    while cur < end && tokens[cur] != 0 {
        cur += 1;
    }
    let mut dialogues: Vec<(usize, usize)> = Vec::new();
    while cur < end {
        let mut next = cur + 1;
        while next < tokens.len() && tokens[next] != 0 {
            next += 1;
        }
        if next > end {
            break;
        }
        if next - cur >= 2 {
            dialogues.push((cur, next));
        }
        cur = next;
    }
    if dialogues.is_empty() {
        return Err("no complete BOS-delimited dialogues in requested slice".to_owned());
    }

    // Deterministically shuffle dialogue order.
    let mut rng = splitmix64(seed ^ 0x517C_C1B7_2722_0A95);
    for i in (1..dialogues.len()).rev() {
        rng = splitmix64(rng);
        let j = (rng as usize) % (i + 1);
        dialogues.swap(i, j);
    }

    // Greedily pack complete dialogues onto the shortest lane for balanced step counts.
    let mut lanes_tok: Vec<Vec<u16>> = (0..batch_size).map(|_| Vec::new()).collect();
    let mut lanes_mask: Vec<Vec<u8>> = (0..batch_size).map(|_| Vec::new()).collect();
    let mut lane_lens = vec![0usize; batch_size];
    for &(ds, de) in &dialogues {
        let mut min_lane = 0usize;
        let mut min_len = lane_lens[0];
        for (li, &ln) in lane_lens.iter().enumerate().skip(1) {
            if ln < min_len {
                min_len = ln;
                min_lane = li;
            }
        }
        lanes_tok[min_lane].extend_from_slice(&tokens[ds..de]);
        if all_non_bos {
            for &t in &tokens[ds..de] {
                lanes_mask[min_lane].push(u8::from(t != 0));
            }
        } else {
            lanes_mask[min_lane].extend_from_slice(&mask[ds..de]);
        }
        lane_lens[min_lane] += de - ds;
    }

    let min_lane_len = lane_lens.iter().copied().min().unwrap_or(0);
    if min_lane_len < seq_len + 1 {
        return Err(format!(
            "shortest lane has {min_lane_len} tokens < seq_len+1 ({})",
            seq_len + 1
        ));
    }
    let steps = (min_lane_len - 1) / seq_len;
    let total_tokens = (steps as u64) * (batch_size as u64) * (seq_len as u64);
    Ok(CarryStreamPlan {
        lanes_tok,
        lanes_mask,
        lanes_lb: Vec::new(),
        steps,
        total_tokens,
        total_dialogues: dialogues.len(),
    })
}

/// The SFT span with a recall slice mixed in. The first `sft_tokens - mix.len()` tokens of the
/// `TRAIN` SFT span are kept, cut back to their last start token so no conversation is cut
/// short, and the slice's complete conversations follow. The total stays at most `sft_tokens`,
/// and `build_carry_streams` shuffles the conversations of both together.
fn sft_span_with_mix(
    train_toks: &[u16],
    train_mask: &[u8],
    sft_start: usize,
    sft_tokens: usize,
    mix_toks: &[u16],
    mix_mask: &[u8],
) -> Res<(Vec<u16>, Vec<u8>)> {
    if mix_toks.len() != mix_mask.len() {
        return Err("SFT mix: token and mask lengths differ".to_owned());
    }
    if mix_toks.first() != Some(&0) {
        return Err("SFT mix: the slice must start with BOS = 0".to_owned());
    }
    if mix_mask.iter().any(|&m| m > 1) {
        return Err("SFT mix: the mask holds a value other than 0 or 1".to_owned());
    }
    if mix_toks.len() * 2 > sft_tokens {
        return Err(format!(
            "SFT mix: the slice ({} tokens) is more than half of the SFT span ({sft_tokens})",
            mix_toks.len()
        ));
    }
    let keep_end = sft_start + sft_tokens - mix_toks.len();
    if keep_end >= train_toks.len() || train_toks.len() != train_mask.len() {
        return Err("SFT mix: the TRAIN span is out of range".to_owned());
    }
    let mut cut = keep_end;
    while cut > sft_start && train_toks[cut] != 0 {
        cut -= 1;
    }
    // The TRAIN share must hold at least one whole conversation: a start token inside it. A
    // share that is empty, or only the tail of one conversation, is refused; the plan builder
    // would drop that tail without a word.
    if !train_toks[sft_start..cut].contains(&0) {
        return Err("SFT mix: no complete TRAIN conversation is left".to_owned());
    }
    let mut toks = Vec::with_capacity(cut - sft_start + mix_toks.len());
    toks.extend_from_slice(&train_toks[sft_start..cut]);
    toks.extend_from_slice(mix_toks);
    let mut mask = Vec::with_capacity(toks.len());
    mask.extend_from_slice(&train_mask[sft_start..cut]);
    mask.extend_from_slice(mix_mask);
    Ok((toks, mask))
}

/// Look-back table rows for every token of every lane. A lane is whole conversations end to end
/// and the read forgets at each start token, so a row depends only on its own conversation and
/// is the row the serving session computes for the same text.
#[cfg(any(feature = "cuda", test))]
fn lookback_rows_for_lanes(lanes_tok: &[Vec<u16>]) -> Vec<Vec<u16>> {
    let workers = std::thread::available_parallelism().map_or(1, |n| n.get()).min(lanes_tok.len().max(1));
    let mut out: Vec<Vec<u16>> = vec![Vec::new(); lanes_tok.len()];
    let per = lanes_tok.len().div_ceil(workers).max(1);
    std::thread::scope(|scope| {
        for (toks, rows) in lanes_tok.chunks(per).zip(out.chunks_mut(per)) {
            scope.spawn(move || {
                for (lane, slot) in toks.iter().zip(rows.iter_mut()) {
                    *slot = lookback_rows_for_stream(lane, HIER_VOCAB);
                }
            });
        }
    });
    out
}

#[derive(Clone)]
struct DevRec {
    tokens: Vec<u16>,
    #[allow(dead_code)]
    mask: Vec<u8>,
    novel: Vec<u8>,
    absent: Vec<u8>,
    first_ans_start: usize,
    first_ans_end: usize,
}

fn load_proto2_dev_records(proto2_dir: &Path, split: &str, max_recs: usize) -> Res<Vec<DevRec>> {
    if split != "dev-tune" {
        return Err(format!(
            "refusing non-dev-tune split `{split}` (DEV-test stays sealed)"
        ));
    }
    let toks = parse_uort_u16(&read_and_pin(
        &proto2_dir.join("dev-tune.tokens.u16"),
        Some(PIN_DEVTUNE_TOK_SHA256),
        "dev-tune.tokens.u16",
    )?)?;
    let mask = read_and_pin(
        &proto2_dir.join("dev-tune.mask.u8"),
        Some(PIN_DEVTUNE_MASK_SHA256),
        "dev-tune.mask.u8",
    )?;
    let novel = read_and_pin(
        &proto2_dir.join("dev-tune.novel.u8"),
        Some(PIN_DEVTUNE_NOVEL_SHA256),
        "dev-tune.novel.u8",
    )?;
    let absent = read_and_pin(
        &proto2_dir.join("dev-tune.absent.u8"),
        Some(PIN_DEVTUNE_ABSENT_SHA256),
        "dev-tune.absent.u8",
    )?;
    if toks.len() != mask.len() || toks.len() != novel.len() || toks.len() != absent.len() {
        return Err("proto2 sidecar length mismatch".to_owned());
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
        let r_toks = toks[i..end].to_vec();
        let r_mask = mask[i..end].to_vec();
        let r_novel = novel[i..end].to_vec();
        let r_absent = absent[i..end].to_vec();
        if let Some(ans_s) = r_mask.iter().position(|&m| m == 1) {
            let mut ans_e = ans_s;
            while ans_e < r_mask.len() && r_mask[ans_e] == 1 {
                ans_e += 1;
            }
            if ans_s >= 2 && ans_e > ans_s {
                recs.push(DevRec {
                    tokens: r_toks,
                    mask: r_mask,
                    novel: r_novel,
                    absent: r_absent,
                    first_ans_start: ans_s,
                    first_ans_end: ans_e,
                });
            }
        }
        i = end;
    }
    if max_recs == 0 || recs.len() <= max_recs {
        return Ok(recs);
    }
    let n = recs.len();
    let mut out = Vec::with_capacity(max_recs);
    for idx_i in 0..max_recs {
        let pick = (idx_i * n) / max_recs;
        out.push(recs[pick].clone());
    }
    Ok(out)
}

#[derive(Clone, Copy)]
struct ShufflePair {
    true_bits: u128,
    swap_bits: u128,
    bytes: u128,
}

fn signed_micro_bpb_diff(a_bits: u128, a_bytes: u128, b_bits: u128, b_bytes: u128) -> i64 {
    let ma = micro_bpb_from_q12(a_bits, a_bytes as u64) as i64;
    let mb = micro_bpb_from_q12(b_bits, b_bytes as u64) as i64;
    ma - mb
}

fn paired_bootstrap_ci95_weighted(pairs: &[ShufflePair], seed: u64) -> (i64, i64) {
    let m = pairs.len();
    if m == 0 {
        return (0, 0);
    }
    let mut draws = Vec::with_capacity(1000);
    let mut rng = seed;
    for _ in 0..1000 {
        let mut tb = 0u128;
        let mut sb = 0u128;
        let mut by = 0u128;
        for _ in 0..m {
            rng = splitmix64(rng);
            let idx = (rng as usize) % m;
            let p = pairs[idx];
            tb += p.true_bits;
            sb += p.swap_bits;
            by += p.bytes;
        }
        draws.push(signed_micro_bpb_diff(sb, by, tb, by));
    }
    draws.sort_unstable();
    (draws[25], draws[974])
}

// ---------------------------------------------------------------------------
// Strict Unwrapped E2 / E3 / E4 Evaluation (Gate 0 aligned)
// ---------------------------------------------------------------------------

fn generate_unwrapped_cpu(
    prepared: &ButterflyV4Prepared,
    prompt_tokens: &[u16],
    eos_id: u16,
    cap: usize,
) -> Res<(Vec<u16>, bool)> {
    let mut session = prepared.new_session();
    let mut last_tok = 0u16;
    for &t in prompt_tokens {
        last_tok = prepared
            .step_greedy(t, &mut session)
            .map_err(|e| e.to_string())?;
    }
    let mut gen = Vec::with_capacity(cap);
    for _ in 0..cap {
        if last_tok == eos_id {
            return Ok((gen, true));
        }
        gen.push(last_tok);
        if last_tok == 0 {
            return Ok((gen, false));
        }
        last_tok = prepared
            .step_greedy(last_tok, &mut session)
            .map_err(|e| e.to_string())?;
    }
    Ok((gen, false))
}

fn has_fourgram_loop(tokens: &[u16]) -> bool {
    if tokens.len() < 8 {
        return false;
    }
    let mut seen: BTreeSet<[u16; 4]> = BTreeSet::new();
    let mut repeats = 0usize;
    for w in tokens.windows(4) {
        let key = [w[0], w[1], w[2], w[3]];
        if !seen.insert(key) {
            repeats += 1;
            if repeats >= 3 {
                return true;
            }
        }
    }
    false
}

#[cfg(feature = "cuda")]
fn eval_e2_freerun_cpu(
    prepared: &ButterflyV4Prepared,
    tok: &ByteBpeTokenizer,
    recs: &[DevRec],
    n_prompts: usize,
    gen_cap: usize,
) -> Res<Value> {
    let eos_id = EOS_ID;
    let space_id = 223u16;
    let take = n_prompts.min(recs.len());
    let mut first_tok_counts: BTreeMap<u16, usize> = BTreeMap::new();
    let mut first_nonspace_counts: BTreeMap<u16, usize> = BTreeMap::new();
    let mut natural_eos = 0usize;
    let mut premature_eos = 0usize;
    let mut cap_trunc = 0usize;
    let mut loops = 0usize;
    let mut gens: Vec<Vec<u16>> = Vec::with_capacity(take);

    for rec in recs.iter().take(take) {
        let prompt = &rec.tokens[..rec.first_ans_start];
        let (gen, hit_eos) = generate_unwrapped_cpu(prepared, prompt, eos_id, gen_cap)?;
        if let Some(&t0) = gen.first() {
            *first_tok_counts.entry(t0).or_insert(0) += 1;
        } else {
            *first_tok_counts.entry(eos_id).or_insert(0) += 1;
        }
        if let Some(&t_ns) = gen.iter().find(|&&t| t != space_id) {
            *first_nonspace_counts.entry(t_ns).or_insert(0) += 1;
        } else {
            *first_nonspace_counts.entry(eos_id).or_insert(0) += 1;
        }
        if hit_eos {
            natural_eos += 1;
            if gen.is_empty() {
                premature_eos += 1;
            }
        } else {
            cap_trunc += 1;
        }
        if has_fourgram_loop(&gen) {
            loops += 1;
        }
        gens.push(gen);
    }

    let (&modal_id, &modal_cnt) = first_tok_counts
        .iter()
        .max_by(|(&ka, &va), (&kb, &vb)| va.cmp(&vb).then_with(|| kb.cmp(&ka)))
        .unwrap_or((&0, &0));
    let (&modal_ns_id, &modal_ns_cnt) = first_nonspace_counts
        .iter()
        .max_by(|(&ka, &va), (&kb, &vb)| va.cmp(&vb).then_with(|| kb.cmp(&ka)))
        .unwrap_or((&0, &0));

    let pairs = (take / 2).min(64);
    let mut div1 = 0usize;
    let mut div3 = 0usize;
    for i in 0..pairs {
        let a = &gens[i];
        let b = &gens[i + take / 2];
        if a.first() != b.first() {
            div1 += 1;
        }
        if a[..a.len().min(3)] != b[..b.len().min(3)] {
            div3 += 1;
        }
    }

    let modal_ns_permille = (modal_ns_cnt * 1000) / take.max(1);
    let eos_permille = (natural_eos * 1000) / take.max(1);
    let loop_permille = (loops * 1000) / take.max(1);
    let div3_permille = (div3 * 1000) / pairs.max(1);
    let gate_pass = modal_ns_permille < 250
        && first_nonspace_counts.len() >= 20
        && eos_permille > 500
        && loop_permille < 150
        && div3_permille > 750;

    Ok(json!({
        "prompts": take,
        "gen_cap": gen_cap,
        "distinct_first_tokens": first_tok_counts.len(),
        "modal_first_token_id": modal_id,
        "modal_first_token_surface": tok.decode(&[u32::from(modal_id)]),
        "modal_first_token_permille": (modal_cnt * 1000) / take.max(1),
        "distinct_first_nonspace_tokens": first_nonspace_counts.len(),
        "modal_first_nonspace_id": modal_ns_id,
        "modal_first_nonspace_surface": tok.decode(&[u32::from(modal_ns_id)]),
        "modal_first_nonspace_permille": modal_ns_permille,
        "natural_eos": natural_eos,
        "natural_eos_permille": eos_permille,
        "premature_eos": premature_eos,
        "cap_truncation": cap_trunc,
        "fourgram_loops": loops,
        "fourgram_loop_permille": loop_permille,
        "counterfactual_pairs": pairs,
        "diverge_by_step1": div1,
        "diverge_by_step3": div3,
        "diverge_by_step3_permille": div3_permille,
        "gate_e2_pass": gate_pass,
    }))
}

#[cfg(feature = "cuda")]
fn encode_proto2_prompt(
    tok: &ByteBpeTokenizer,
    context_turns: &[String],
    query: &str,
) -> Res<Vec<u16>> {
    let proto = DialogueProtocol::literal_roles_v2(tok).map_err(|e| format!("{e}"))?;
    let enc = proto.bind(tok).map_err(|e| format!("{e}"))?;
    let mut msgs: Vec<Message<'_>> = Vec::with_capacity(context_turns.len() + 1);
    for t in context_turns {
        msgs.push(Message {
            role: "user",
            content: t.as_str(),
        });
    }
    msgs.push(Message {
        role: "user",
        content: query,
    });
    Ok(enc
        .encode_assistant_prefix(&msgs)
        .tokens
        .into_iter()
        .map(|x| x as u16)
        .collect())
}

#[cfg(feature = "cuda")]
struct Fresh256Case {
    pair_id: String,
    context_texts: Vec<String>,
    query_text: String,
    answers: FrozenAnswers,
}

#[cfg(feature = "cuda")]
fn load_fresh256_cases(m2_dir: &Path, tok: &ByteBpeTokenizer) -> Res<Vec<Fresh256Case>> {
    let inputs_bytes = read_and_pin(
        &m2_dir.join("inputs.json"),
        Some(PIN_M2_INPUTS_SHA256),
        "m2 inputs.json",
    )?;
    let labels_bytes = read_and_pin(
        &m2_dir.join("labels.json"),
        Some(PIN_M2_LABELS_SHA256),
        "m2 labels.json",
    )?;
    let inputs: Value = serde_json::from_slice(&inputs_bytes).map_err(|e| e.to_string())?;
    let labels: Value = serde_json::from_slice(&labels_bytes).map_err(|e| e.to_string())?;
    let in_cases = inputs["cases"].as_array().ok_or("missing inputs.cases")?;
    let lb_cases = labels["cases"].as_array().ok_or("missing labels.cases")?;
    if in_cases.len() != 256 || lb_cases.len() != 256 {
        return Err("expected 256 cases in m2-fresh256".to_owned());
    }
    let mut cases = Vec::with_capacity(256);
    for (ci, li) in in_cases.iter().zip(lb_cases.iter()) {
        if ci["id"] != li["id"] {
            return Err("m2-fresh256 id alignment mismatch".to_owned());
        }
        let pair_id = li["pair_id"].as_str().ok_or("missing pair_id")?.to_owned();
        let answers: FrozenAnswers =
            serde_json::from_value(li["answers"].clone()).map_err(|e| e.to_string())?;
        let mut context_texts = Vec::new();
        for seg in ci["segments"].as_array().ok_or("missing segments")? {
            if seg["kind"].as_str() == Some("Context") {
                let ids: Vec<u32> = seg["token_ids"]
                    .as_array()
                    .ok_or("missing token_ids")?
                    .iter()
                    .map(|v| v.as_u64().unwrap_or(0) as u32)
                    .collect();
                context_texts.push(tok.decode(&ids));
            }
        }
        let q_ids: Vec<u32> = ci["query_ids"]
            .as_array()
            .ok_or("missing query_ids")?
            .iter()
            .map(|v| v.as_u64().unwrap_or(0) as u32)
            .collect();
        cases.push(Fresh256Case {
            pair_id,
            context_texts,
            query_text: tok.decode(&q_ids),
            answers,
        });
    }
    Ok(cases)
}

#[cfg(feature = "cuda")]
fn eval_e3_m2_unwrapped_cpu(
    prepared: &ButterflyV4Prepared,
    tok: &ByteBpeTokenizer,
    cases: &[Fresh256Case],
) -> Res<Value> {
    struct PairOutcome {
        ok: bool,
        tokens: Vec<u16>,
    }
    let proto = DialogueProtocol::literal_roles_v2(tok).map_err(|e| format!("{e}"))?;
    let run_arm = |arm: &str| -> Res<Value> {
        let mut complete = 0usize;
        let mut pair_hits: BTreeMap<String, Vec<PairOutcome>> = BTreeMap::new();
        for (idx, c) in cases.iter().enumerate() {
            let prompt = match arm {
                "active" => encode_proto2_prompt(tok, &c.context_texts, &c.query_text)?,
                "no_memory" => encode_proto2_prompt(tok, &[], &c.query_text)?,
                "role_swapped" => {
                    let mate = &cases[idx ^ 1];
                    encode_proto2_prompt(tok, &c.context_texts, &mate.query_text)?
                }
                _ => return Err(format!("unknown E3 arm {arm}")),
            };
            let (gen, hit_eos) = generate_unwrapped_cpu(prepared, &prompt, EOS_ID, 48)?;
            let gen_u32: Vec<u32> = gen.iter().map(|&x| u32::from(x)).collect();
            let decoded = tok.decode(&gen_u32);
            let reply = proto.reply_text(&decoded);
            let ok = hit_eos && c.answers.accepts(reply);
            if ok {
                complete += 1;
            }
            pair_hits
                .entry(c.pair_id.clone())
                .or_default()
                .push(PairOutcome { ok, tokens: gen });
        }
        let pairs_both_distinct = pair_hits
            .values()
            .filter(|v| v.len() == 2 && v[0].ok && v[1].ok && v[0].tokens != v[1].tokens)
            .count();
        Ok(json!({
            "arm": arm,
            "rows": cases.len(),
            "complete": complete,
            "pairs_both_complete_distinct": pairs_both_distinct,
            "bar_52_of_128_pass": pairs_both_distinct >= 52 && complete >= 104,
        }))
    };

    Ok(json!({
        "panel": "m2-fresh256-unwrapped-strict",
        "no_regex_span_stripping": true,
        "no_score_forcing": true,
        "requires_hit_eos": true,
        "active": run_arm("active")?,
        "no_memory": run_arm("no_memory")?,
        "role_swapped": run_arm("role_swapped")?,
    }))
}

fn strict_e4_terminal_match(reply: &str, expected: &str, hit_eos: bool) -> bool {
    if !hit_eos {
        return false;
    }
    let trimmed = reply.trim().trim_end_matches('.');
    if trimmed == expected {
        return true;
    }
    trimmed
        .split_whitespace()
        .last()
        .map(|tok| tok.trim_matches(|c: char| !c.is_alphanumeric() && c != '_' && c != '-'))
        == Some(expected)
}

#[cfg(feature = "cuda")]
fn eval_e4_checkable_cpu(prepared: &ButterflyV4Prepared, tok: &ByteBpeTokenizer) -> Res<Value> {
    let proto = DialogueProtocol::literal_roles_v2(tok).map_err(|e| format!("{e}"))?;
    let mut arith_strict = 0usize;
    let mut arith_compat = 0usize;
    let mut qa_strict = 0usize;
    let mut qa_compat = 0usize;
    let mut rust_strict = 0usize;
    let mut rust_compat = 0usize;

    for i in 0..40usize {
        let a = 11 + ((i * 7) % 37);
        let b = 5 + ((i * 13) % 29);
        let (prompt_text, expected) = if i % 2 == 0 {
            (
                format!("Compute {a} + {b}. Reply with only the integer."),
                format!("{}", a + b),
            )
        } else {
            let c = 3 + (i % 9);
            (
                format!("Start with {a}. Add {b}, then subtract {c}. Reply with only the integer."),
                format!("{}", a + b - c),
            )
        };
        let p = encode_proto2_prompt(tok, &[], &prompt_text)?;
        let (gen, hit_eos) = generate_unwrapped_cpu(prepared, &p, EOS_ID, 48)?;
        let dec = tok.decode(&gen.iter().map(|&x| u32::from(x)).collect::<Vec<_>>());
        let reply = proto.reply_text(&dec);
        if strict_e4_terminal_match(reply, &expected, hit_eos) {
            arith_strict += 1;
        }
        let tokens_ws: Vec<&str> = dec
            .split(|c: char| !c.is_ascii_digit())
            .filter(|s| !s.is_empty())
            .collect();
        if tokens_ws.first().copied() == Some(expected.as_str()) {
            arith_compat += 1;
        }
    }

    struct QaEntity {
        color: &'static str,
        place: &'static str,
        item: &'static str,
        tree: &'static str,
    }
    let entities = [
        QaEntity { color: "cobalt", place: "harbor", item: "lantern", tree: "cedar" },
        QaEntity { color: "amber", place: "valley", item: "compass", tree: "birch" },
        QaEntity { color: "quartz", place: "meadow", item: "whistle", tree: "maple" },
        QaEntity { color: "basalt", place: "canyon", item: "satchel", tree: "alder" },
        QaEntity { color: "ochre", place: "ridge", item: "kettle", tree: "rowan" },
        QaEntity { color: "silver", place: "orchard", item: "journal", tree: "linden" },
        QaEntity { color: "crimson", place: "estuary", item: "prism", tree: "willow" },
        QaEntity { color: "indigo", place: "plateau", item: "cipher", tree: "spruce" },
    ];
    let filler = "The morning weather report noted calm winds, moderate visibility along the coastal road, and routine ferry crossings every thirty minutes throughout the afternoon.";
    for i in 0..40usize {
        let ent = &entities[i % entities.len()];
        let (passage, q, expected) = match i % 4 {
            0 => (
                format!("The key token is {}. {filler}", ent.color),
                "What was the key token stated at the beginning?",
                ent.color,
            ),
            1 => (
                format!("The meeting place is {}. {filler}", ent.place),
                "Which meeting place was named at the beginning?",
                ent.place,
            ),
            2 => (
                format!("The packed item is {}. {filler}", ent.item),
                "What packed item was mentioned at the start?",
                ent.item,
            ),
            _ => (
                format!("The landmark tree is {}. {filler}", ent.tree),
                "Which landmark tree was named at the start?",
                ent.tree,
            ),
        };
        let p = encode_proto2_prompt(tok, &[passage], q)?;
        let (gen, hit_eos) = generate_unwrapped_cpu(prepared, &p, EOS_ID, 48)?;
        let dec = tok.decode(&gen.iter().map(|&x| u32::from(x)).collect::<Vec<_>>());
        let reply = proto.reply_text(&dec);
        if strict_e4_terminal_match(&reply.to_ascii_lowercase(), expected, hit_eos) {
            qa_strict += 1;
        }
        if dec.to_ascii_lowercase().contains(expected) {
            qa_compat += 1;
        }
    }

    let rust_items = [
        ("In Rust, what keyword declares an immutable variable binding?", "let"),
        ("In Rust, what keyword defines a function?", "fn"),
        ("In Rust, what keyword makes a binding mutable?", "mut"),
        ("In Rust, what keyword defines a structure type?", "struct"),
        ("In Rust, what keyword defines an enumeration type?", "enum"),
        ("In Rust, what keyword implements methods or traits?", "impl"),
        ("In Rust, what keyword defines a trait?", "trait"),
        ("In Rust, what keyword performs exhaustive pattern matching?", "match"),
        ("In Rust, what keyword returns early from a function?", "return"),
        ("In Rust, what type represents an optional value?", "Option"),
        ("In Rust, what type represents success or error?", "Result"),
        ("In Rust, what growable heap array type lives in std::vec?", "Vec"),
        ("In Rust, what owned UTF-8 text type lives in std::string?", "String"),
        ("In Rust, what keyword starts an infinite loop?", "loop"),
        ("In Rust, what keyword exits a loop?", "break"),
        ("In Rust, what keyword skips to the next loop iteration?", "continue"),
        ("In Rust, what keyword brings a path into scope?", "use"),
        ("In Rust, what keyword marks an item public?", "pub"),
        ("In Rust, what keyword declares a module?", "mod"),
        ("In Rust, what keyword declares a compile-time constant?", "const"),
    ];
    for &(q, expected) in &rust_items {
        let p = encode_proto2_prompt(tok, &[], q)?;
        let (gen, hit_eos) = generate_unwrapped_cpu(prepared, &p, EOS_ID, 48)?;
        let dec = tok.decode(&gen.iter().map(|&x| u32::from(x)).collect::<Vec<_>>());
        let reply = proto.reply_text(&dec);
        if strict_e4_terminal_match(reply, expected, hit_eos) {
            rust_strict += 1;
        }
        if dec.contains(expected) {
            rust_compat += 1;
        }
    }

    let total_strict = arith_strict + qa_strict + rust_strict;
    let total_compat = arith_compat + qa_compat + rust_compat;
    Ok(json!({
        "total_items": 100,
        "strict_hit_eos_terminal": {
            "arith_40": arith_strict,
            "qa_40": qa_strict,
            "rust_20": rust_strict,
            "total_100": total_strict,
        },
        "gate0_compat_contains": {
            "arith_40": arith_compat,
            "qa_40": qa_compat,
            "rust_20": rust_compat,
            "total_100": total_compat,
        },
    }))
}

// ---------------------------------------------------------------------------
// Gate 2: Exact Pure-Int GPU-vs-CPU Parity (`0` diffs across 5 V4 configs)
// Covers D=32/256/512/1024, H=4/8, sk=4/16/32, ReGLU 2/4, multi-chunk carry
// carryover + mid-stream & t==0 BOS resets, 4x-EOS SFT, and ButterflyV4Prepared!
// ---------------------------------------------------------------------------

#[cfg(feature = "cuda")]
fn cmd_finite(args: &[String]) -> Res<()> {
    let out_path = PathBuf::from(flag_val(args, "--out")?);

    struct ParityCase {
        name: &'static str,
        dim: usize,
        layers: usize,
        reglu_branches: usize,
        pkm_heads: usize,
        sub_keys: usize,
        loss_kind: LossKind,
        reset_on_bos: bool,
        sft_eos_shift: u32,
        carry_chunks: usize,
    }
    let cases = [
        ParityCase {
            name: "v4_d32_l2_reglu2_h4sk4_hb64_carry_bos_eos4x",
            dim: 32,
            layers: 2,
            reglu_branches: 2,
            pkm_heads: 4,
            sub_keys: 4,
            loss_kind: LossKind::HuiBelkinRescaledSquare { pos_weight_k: 64 },
            reset_on_bos: true,
            sft_eos_shift: 2,
            carry_chunks: 3,
        },
        ParityCase {
            name: "v4_d256_l2_reglu4_h8sk8_hb64_carry",
            dim: 256,
            layers: 2,
            reglu_branches: 4,
            pkm_heads: 8,
            sub_keys: 8,
            loss_kind: LossKind::HuiBelkinRescaledSquare { pos_weight_k: 64 },
            reset_on_bos: true,
            sft_eos_shift: 0,
            carry_chunks: 2,
        },
        ParityCase {
            name: "v4_d512_l2_reglu4_h8sk32_hb64_arm1_shape",
            dim: 512,
            layers: 2,
            reglu_branches: 4,
            pkm_heads: 8,
            sub_keys: 32,
            loss_kind: LossKind::HuiBelkinRescaledSquare { pos_weight_k: 64 },
            reset_on_bos: true,
            sft_eos_shift: 0,
            carry_chunks: 2,
        },
        ParityCase {
            name: "v4_d1024_l2_reglu4_h8sk16_hb64_arm2_shape",
            dim: 1024,
            layers: 2,
            reglu_branches: 4,
            pkm_heads: 8,
            sub_keys: 16,
            loss_kind: LossKind::HuiBelkinRescaledSquare { pos_weight_k: 64 },
            reset_on_bos: true,
            sft_eos_shift: 2,
            carry_chunks: 2,
        },
        ParityCase {
            name: "v4_d64_l2_reglu2_h4sk4_short_chunk_len4_carry",
            dim: 64,
            layers: 2,
            reglu_branches: 2,
            pkm_heads: 4,
            sub_keys: 4,
            loss_kind: LossKind::HuiBelkinRescaledSquare { pos_weight_k: 64 },
            reset_on_bos: true,
            sft_eos_shift: 0,
            carry_chunks: 3,
        },
    ];

    let mut counts = [0u64; HIER_VOCAB];
    for (id, c) in counts.iter_mut().enumerate().skip(1) {
        *c = 1 + (splitmix64(0xF00D_2026 ^ (id as u64)) % 10_000);
    }

    let mut results = Vec::new();
    let mut total_diffs = 0usize;

    // Every case runs eight times: without carry retention bands (code 0) and with them (code 1),
    // each under both vocabulary tables, each without and with the conversation look-back.
    for (ci, tc, band_code, table, lookback) in cases.iter().enumerate().flat_map(|(ci, tc)| {
        [CARRY_BAND_NONE, CARRY_BAND_OCTAVE].into_iter().flat_map(move |b| {
            [VOCAB_TABLE_SORTED, VOCAB_TABLE_BALANCED].into_iter().flat_map(move |t| {
                [false, true].into_iter().map(move |lb| (ci, tc, b, t, lb))
            })
        })
    }) {
        let cfg = ButterflyV4Config {
            vocab: HIER_VOCAB,
            dim: tc.dim,
            layers: tc.layers,
            reglu_branches: tc.reglu_branches,
            pkm_heads: tc.pkm_heads,
            pkm_sub_keys: tc.sub_keys,
            loss_kind: tc.loss_kind,
            seed: 0x2026_1128_4000 + ci as u64,
        };
        let mut cpu_model = ButterflyV4Model::new(cfg).map_err(|e| e.to_string())?;
        cpu_model.init_carry_bands(band_code).map_err(|e| e.to_string())?;
        let perm = vocab_table_perm(table, &counts)?;
        cpu_model.set_vocab_perm(perm).map_err(|e| e.to_string())?;
        if lookback {
            // A table of non-zero values, so the forward add is exercised from the first chunk
            // and not only after an optimizer step has moved a row.
            cpu_model.enable_lookback().map_err(|e| e.to_string())?;
            for (i, v) in cpu_model.lookback_emb.iter_mut().enumerate() {
                *v = (splitmix64(0x10B0_2026 ^ (i as u64)) % 2001) as i16 - 1000;
            }
        }
        // Activate all 8 shift_mix taps so every tap 0..7 + chunk-boundary carryover is tested!
        for l in &mut cpu_model.layers {
            for tap in 1..8usize {
                for d in 0..tc.dim {
                    l.shift_mix_q15[tap * tc.dim + d] =
                        (2400 / (tap as i16)) * if d % 2 == 0 { 1 } else { -1 };
                }
            }
        }
        let mut cpu_adam =
            uor_r4_native_vector::butterfly_rotor_v4::ButterflyV4AdamState::zeros_for(&cpu_model);
        let batch_n = 4usize;
        let max_seq = 16usize;
        let mut gpu =
            cuda_backend::gpu::CudaV4ButterflyEngine::new(&cpu_model, &cpu_adam, batch_n, max_seq)?;

        // Persistent CPU lane states matching GPU `carry_state` and `shift_state`.
        let mut cpu_sessions: Vec<_> = (0..batch_n).map(|_| cpu_model.new_session()).collect();
        // One conversation history per lane, carried across chunks like the carry state.
        let mut lane_looks: Vec<ConversationLookback> =
            (0..batch_n).map(|_| ConversationLookback::new()).collect();
        let mut lookback_rows_train = 0usize;

        let mut loss_diffs = 0usize;
        let mut grad_diffs = 0usize;
        let mut state_diffs = 0usize;
        let mut weight_diffs = 0usize;
        let mut adam_m_diffs = 0usize;
        let mut adam_v_diffs = 0usize;

        let chunk_seq = if tc.name.contains("len4") { 4usize } else { 10usize };
        let stride = chunk_seq + 1;
        let mut last_seqs: Vec<(Vec<u16>, Vec<u8>)> = Vec::new();

        for ch in 0..tc.carry_chunks {
            let mut flat_toks = vec![0u16; batch_n * stride];
            let mut flat_mask = vec![0u8; batch_n * stride];
            let mut flat_lb = vec![LOOKBACK_NO_ROW; if lookback { batch_n * stride } else { 0 }];
            let mut lens = vec![stride as u32; batch_n];
            last_seqs.clear();

            for s in 0..batch_n {
                let mut toks = Vec::with_capacity(stride);
                let mut msk = Vec::with_capacity(stride);
                for t in 0..stride {
                    let tok = if ch == 0 && t == 0 {
                        0
                    } else if ch == 1 && s == 1 && t == 0 {
                        // Exercise exact `t == 0` BOS reset after live carry!
                        0
                    } else if ch == 1 && s == 2 && t == (chunk_seq / 2) {
                        // Exercise mid-chunk BOS reset!
                        0
                    } else if t == stride - 1 && s == 0 {
                        // Exercise `tgt == 1` (EOS) boost when `sft_eos_shift > 0`!
                        1
                    } else {
                        let r = splitmix64(
                            0xBB00
                                + (ci as u64) * 131
                                + (ch as u64) * 53
                                + (s as u64) * 19
                                + t as u64,
                        );
                        // With the look-back on, a few token kinds per lane, so that endings
                        // repeat and rows of every matched length are read. The last lane
                        // repeats one token, so even a four-token chunk reads a row.
                        let kinds = match (lookback, s) {
                            (false, _) => HIER_VOCAB as u64 - 2,
                            (true, 0 | 1) => 3,
                            (true, 2) => 9,
                            (true, _) => 1,
                        };
                        (2 + (r % kinds)) as u16
                    };
                    toks.push(tok);
                    msk.push(u8::from(t >= 1 && tok != 0));
                }
                flat_toks[s * stride..(s + 1) * stride].copy_from_slice(&toks);
                flat_mask[s * stride..(s + 1) * stride].copy_from_slice(&msk);
                lens[s] = stride as u32;
                if lookback {
                    // Rows for the input positions; the last token of a chunk is only a target.
                    for t in 0..stride - 1 {
                        let row = lookback_row(lane_looks[s].observe(toks[t]), HIER_VOCAB);
                        lookback_rows_train += usize::from(row != LOOKBACK_NO_ROW);
                        flat_lb[s * stride + t] = row;
                    }
                }
                last_seqs.push((toks, msk));
            }

            let mut cpu_grad =
                uor_r4_native_vector::butterfly_rotor_v4::ButterflyV4Grad::zeros_for(&cpu_model);
            let mut cpu_loss = 0u128;
            let mut cpu_sup = 0u64;
            for (s, (t, m)) in last_seqs.iter().enumerate() {
                let sess = &mut cpu_sessions[s];
                let rows: &[u16] =
                    if lookback { &flat_lb[s * stride..(s + 1) * stride] } else { &[] };
                let (l, c) = cpu_model
                    .accumulate_sequence_grad_with_state_lookback(
                        t,
                        m,
                        rows,
                        &mut sess.carry,
                        &mut sess.shift_hist,
                        tc.reset_on_bos,
                        tc.sft_eos_shift,
                        &mut cpu_grad,
                    )
                    .map_err(|e| e.to_string())?;
                cpu_loss += u128::from(l);
                cpu_sup += c;
            }
            gpu.zero_grads()?;
            let (gpu_loss, gpu_sup) = gpu.accumulate_batch(
                &flat_toks,
                &flat_mask,
                lookback.then_some(flat_lb.as_slice()),
                &lens,
                stride,
                tc.reset_on_bos,
                tc.sft_eos_shift,
            )?;
            if cpu_loss != gpu_loss || cpu_sup != gpu_sup {
                loss_diffs += 1;
            }
            let cpu_gflat = FlatV4AdamWBuffers::pack_grad(&cpu_model, &cpu_grad);
            let gpu_gflat = gpu.download_grads()?;
            for (a, b) in cpu_gflat.iter().zip(&gpu_gflat) {
                if a != b {
                    grad_diffs += 1;
                }
            }

            // Verify exiting persistent `carry_state` and `shift_state` match CPU bit-for-bit!
            let (gpu_carry, gpu_shift) = gpu.download_carry_and_shift()?;
            for s in 0..batch_n {
                for l in 0..tc.layers {
                    let c_off = (s * tc.layers + l) * tc.dim;
                    if cpu_sessions[s].carry[l].as_slice() != &gpu_carry[c_off..c_off + tc.dim] {
                        state_diffs += 1;
                    }
                    let sh_len = 7 * tc.dim;
                    let s_off = (s * tc.layers + l) * sh_len;
                    if cpu_sessions[s].shift_hist[l].as_slice() != &gpu_shift[s_off..s_off + sh_len] {
                        state_diffs += 1;
                    }
                }
            }

            let lr_now = 4_096 - (ch as i32) * 512;
            let step_seed = cfg.seed ^ ((cpu_model.step + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15));
            cpu_model.apply_adamw_step(&cpu_grad, &mut cpu_adam, lr_now, 20, 16, true, true, step_seed);
            gpu.apply_adamw_step(step_seed, lr_now, 20, 16, true, true)?;

            let mut gpu_model = cpu_model.clone();
            let mut gpu_adam = cpu_adam.clone();
            gpu.download_into(&mut gpu_model, &mut gpu_adam)?;
            let cpu_flat = FlatV4AdamWBuffers::pack(&cpu_model, &cpu_adam);
            let gpu_flat = FlatV4AdamWBuffers::pack(&gpu_model, &gpu_adam);
            for (a, b) in cpu_flat.weights.iter().zip(&gpu_flat.weights) {
                if a != b {
                    weight_diffs += 1;
                }
            }
            for (a, b) in cpu_flat.adam_m.iter().zip(&gpu_flat.adam_m) {
                if a != b {
                    adam_m_diffs += 1;
                }
            }
            for (a, b) in cpu_flat.adam_v.iter().zip(&gpu_flat.adam_v) {
                if a != b {
                    adam_v_diffs += 1;
                }
            }
        }

        // Lossless `UORBFY04` reload & `eval_records` Q48 mass + greedy token + `ButterflyV4Prepared` parity!
        let reloaded =
            ButterflyV4Model::from_bytes(&cpu_model.to_bytes()).map_err(|e| e.to_string())?;
        let prepared = ButterflyV4Prepared::from_model(&reloaded).map_err(|e| e.to_string())?;
        let mut eval_ft = Vec::new();
        let mut eval_fm = Vec::new();
        let mut eval_offs = Vec::new();
        let mut eval_lens = Vec::new();
        for (t, m) in &last_seqs {
            eval_offs.push(eval_ft.len() as u64);
            eval_lens.push(t.len() as u32);
            eval_ft.extend_from_slice(t);
            eval_fm.extend_from_slice(m);
        }
        let (gpu_masses, gpu_greedy) =
            gpu.eval_records(&eval_ft, &eval_fm, &eval_offs, &eval_lens, tc.reset_on_bos)?;
        let mut eval_diffs = 0usize;
        let lookback_rows_eval: usize = if lookback {
            last_seqs
                .iter()
                .map(|(t, _)| {
                    lookback_rows_for_stream(&t[..t.len() - 1], HIER_VOCAB)
                        .iter()
                        .filter(|&&r| r != LOOKBACK_NO_ROW)
                        .count()
                })
                .sum()
        } else {
            0
        };
        if lookback && (lookback_rows_train == 0 || lookback_rows_eval == 0) {
            return Err(format!(
                "finite case {} read no look-back row (train {lookback_rows_train}, eval {lookback_rows_eval}): the case proves nothing",
                tc.name
            ));
        }
        for (s_idx, (t, m)) in last_seqs.iter().enumerate() {
            let off = eval_offs[s_idx] as usize;
            let mut sess = reloaded.new_session();
            let mut fast_sess = prepared.new_session();
            for pos in 0..t.len() - 1 {
                if tc.reset_on_bos && t[pos] == 0 && pos > 0 {
                    sess.reset();
                    fast_sess.reset();
                }
                let out = reloaded.step(t[pos], &mut sess).map_err(|e| e.to_string())?;
                let fast_tok = prepared
                    .step_greedy(t[pos], &mut fast_sess)
                    .map_err(|e| e.to_string())?;
                if fast_tok != out.greedy_token
                    || fast_sess.last_hidden_coarse_q15() != out.hidden_coarse_q15.as_slice()
                    || fast_sess.last_hidden_fine_q15() != out.hidden_fine_q15.as_slice()
                {
                    eval_diffs += 1;
                }
                if m[pos + 1] == 1 {
                    let cpu_mass = reloaded
                        .target_q48_mass(&out.hidden_coarse_q15, &out.hidden_fine_q15, t[pos + 1])
                        .map_err(|e| e.to_string())?;
                    let fast_mass = prepared
                        .target_q48_mass(
                            fast_sess.last_hidden_coarse_q15(),
                            fast_sess.last_hidden_fine_q15(),
                            t[pos + 1],
                        )
                        .map_err(|e| e.to_string())?;
                    if cpu_mass != gpu_masses[off + pos + 1]
                        || fast_mass != gpu_masses[off + pos + 1]
                        || out.greedy_token != gpu_greedy[off + pos + 1]
                    {
                        eval_diffs += 1;
                    }
                }
            }
        }

        let case_diffs =
            loss_diffs + grad_diffs + state_diffs + weight_diffs + adam_m_diffs + adam_v_diffs + eval_diffs;
        total_diffs += case_diffs;
        results.push(json!({
            "name": tc.name,
            "carry_band_code": band_code,
            "vocab_table": table,
            "lookback": lookback,
            "lookback_rows_read_train": lookback_rows_train,
            "lookback_rows_read_eval": lookback_rows_eval,
            "dim": tc.dim,
            "layers": tc.layers,
            "reglu_branches": tc.reglu_branches,
            "pkm_heads": tc.pkm_heads,
            "pkm_sub_keys": tc.sub_keys,
            "carry_chunks": tc.carry_chunks,
            "sft_eos_shift": tc.sft_eos_shift,
            "loss_diffs": loss_diffs,
            "grad_diffs": grad_diffs,
            "state_diffs": state_diffs,
            "weight_diffs": weight_diffs,
            "adam_m_diffs": adam_m_diffs,
            "adam_v_diffs": adam_v_diffs,
            "eval_diffs": eval_diffs,
            "pass": case_diffs == 0,
        }));
        println!(
            "  [finite {} band={} table={} lookback={} rows={}+{}] diffs={} (loss={} grad={} state={} w={} m={} v={} eval={})",
            tc.name, band_code, table, u8::from(lookback), lookback_rows_train, lookback_rows_eval, case_diffs, loss_diffs, grad_diffs, state_diffs, weight_diffs, adam_m_diffs, adam_v_diffs, eval_diffs
        );
    }

    let report = json!({
        "schema": "uor-r4.gate1-v4-finite/1",
        "cases": results,
        "total_diffs": total_diffs,
        "pass": total_diffs == 0,
    });
    fs::write(&out_path, serde_json::to_string_pretty(&report).unwrap())
        .map_err(|e| e.to_string())?;
    if total_diffs != 0 {
        return Err(format!("Gate 2 V4 finite parity FAILED with {total_diffs} diffs"));
    }
    println!("Gate 2 V4 finite parity PASSED (0 diffs across all 5 configs, with and without the conversation look-back, including D=1024 & carry streaming)");
    Ok(())
}

// ---------------------------------------------------------------------------
// Bar A (`chat-v0-p2`) & E1 (`dev-tune`) GPU Evaluators + CPU Spot-Check
// ---------------------------------------------------------------------------

#[cfg(feature = "cuda")]
fn eval_bar_a_with<F>(
    eval_fn: F,
    cpu_spot_model: Option<&ButterflyV4Model>,
    heldout_tokens: &[u16],
    tok_byte_lens: &[u64],
) -> Res<Value>
where
    F: Fn(&[u16], &[u8], &[u64], &[u32], bool) -> Res<(Vec<u64>, Vec<u16>)>,
{
    let mut flat_t = Vec::with_capacity(BAR_A_WINDOWS * (BAR_A_CONTEXT + 1));
    let mut flat_m = Vec::with_capacity(BAR_A_WINDOWS * (BAR_A_CONTEXT + 1));
    let mut offs = Vec::with_capacity(BAR_A_WINDOWS);
    let mut lens = Vec::with_capacity(BAR_A_WINDOWS);

    for w in 0..BAR_A_WINDOWS {
        let start = w * BAR_A_STRIDE;
        let end = (start + BAR_A_CONTEXT + 1).min(heldout_tokens.len());
        offs.push(flat_t.len() as u64);
        lens.push((end - start) as u32);
        flat_t.extend_from_slice(&heldout_tokens[start..end]);
        flat_m.push(0);
        for _ in (start + 1)..end {
            flat_m.push(1);
        }
    }

    let (masses, greedy) = eval_fn(&flat_t, &flat_m, &offs, &lens, true)?;

    let mut cpu_spot_diffs = 0usize;
    if let Some(model) = cpu_spot_model {
        let off = offs[0] as usize;
        let len = (lens[0] as usize).min(65);
        let mut sess = model.new_session();
        for pos in 0..len - 1 {
            if flat_t[off + pos] == 0 && pos > 0 {
                sess.reset();
            }
            let out = model.step(flat_t[off + pos], &mut sess).map_err(|e| e.to_string())?;
            let m_cpu = model
                .target_q48_mass(&out.hidden_coarse_q15, &out.hidden_fine_q15, flat_t[off + pos + 1])
                .map_err(|e| e.to_string())?;
            if m_cpu != masses[off + pos + 1] || out.greedy_token != greedy[off + pos + 1] {
                cpu_spot_diffs += 1;
            }
        }
        if cpu_spot_diffs != 0 {
            return Err(format!("Bar A CPU spot-check mismatch: {cpu_spot_diffs} diffs"));
        }
    }

    let mut total_bits = 0u128;
    let mut total_bytes = 0u64;
    let mut total_tgts = 0u64;
    let mut total_top1 = 0u64;
    let mut win_mbpbs = Vec::with_capacity(BAR_A_WINDOWS);

    for w in 0..BAR_A_WINDOWS {
        let off = offs[w] as usize;
        let len = lens[w] as usize;
        let mut w_bits = 0u128;
        let mut w_tgts = 0u64;
        for pos in 1..len {
            let tgt = flat_t[off + pos];
            let b_q12 = u128::from(bits_q12(masses[off + pos]).map_err(|e| e.to_string())?);
            w_bits += b_q12;
            w_tgts += 1;
            total_bits += b_q12;
            total_bytes += tok_byte_lens[usize::from(tgt)];
            total_tgts += 1;
            total_top1 += u64::from(greedy[off + pos] == tgt);
        }
        win_mbpbs.push(bar_a_stream_micro_bpb(w_bits, w_tgts));
    }

    let stream_mbpb = bar_a_stream_micro_bpb(total_bits, total_tgts);
    let se_mbpb = empirical_se_micro_bpb(&win_mbpbs);
    let ci_lo = stream_mbpb.saturating_sub((se_mbpb * 196) / 100);
    let ci_hi = stream_mbpb.saturating_add((se_mbpb * 196) / 100);
    Ok(json!({
        "windows": BAR_A_WINDOWS,
        "targets": total_tgts,
        "window_bytes": total_bytes,
        "bits_q12": total_bits.to_string(),
        "stream_basis_micro_bpb": stream_mbpb,
        "window_basis_micro_bpb": micro_bpb_from_q12(total_bits, total_bytes),
        "se_micro_bpb": se_mbpb,
        "ci95_lo_micro_bpb": ci_lo,
        "ci95_hi_micro_bpb": ci_hi,
        "top1_permille": (total_top1 * 1000) / total_tgts.max(1),
        "cpu_spot_diffs": cpu_spot_diffs,
    }))
}

#[cfg(feature = "cuda")]
fn eval_e1_devtune_with<F>(
    eval_fn: F,
    recs: &[DevRec],
    id_bytes: &[u8],
    eos_id: u16,
    max_ans_per_rec: usize,
) -> Res<Value>
where
    F: Fn(&[u16], &[u8], &[u64], &[u32], bool) -> Res<(Vec<u64>, Vec<u16>)>,
{
    struct AnsRange {
        ans_s: usize,
        ans_e: usize,
    }
    let n = recs.len();
    let mut flat_t = Vec::new();
    let mut flat_m = Vec::new();
    let mut offs = Vec::new();
    let mut lens = Vec::new();
    let mut ans_ranges = Vec::with_capacity(n);

    for r in recs {
        let ans_s = r.first_ans_start;
        let ans_e = r.first_ans_end.min(ans_s + max_ans_per_rec).min(r.tokens.len());
        offs.push(flat_t.len() as u64);
        lens.push(ans_e as u32);
        flat_t.extend_from_slice(&r.tokens[..ans_e]);
        for p in 0..ans_e {
            flat_m.push(u8::from(p >= ans_s));
        }
        ans_ranges.push(AnsRange { ans_s, ans_e });
    }
    let (true_masses, true_greedy) = eval_fn(&flat_t, &flat_m, &offs, &lens, false)?;

    let mut sw_t = Vec::new();
    let mut sw_m = Vec::new();
    let mut sw_offs = Vec::new();
    let mut sw_lens = Vec::new();
    let mut sw_ans_start = Vec::with_capacity(n);
    for i in 0..n {
        let donor = &recs[(i + n / 2) % n];
        let r = &recs[i];
        let ar = &ans_ranges[i];
        let p_end = donor.first_ans_start;
        let seq_len = p_end + (ar.ans_e - ar.ans_s);
        sw_offs.push(sw_t.len() as u64);
        sw_lens.push(seq_len as u32);
        sw_ans_start.push(p_end);
        sw_t.extend_from_slice(&donor.tokens[..p_end]);
        sw_t.extend_from_slice(&r.tokens[ar.ans_s..ar.ans_e]);
        for pos in 0..seq_len {
            sw_m.push(u8::from(pos >= p_end));
        }
    }
    let (sw_masses, _) = eval_fn(&sw_t, &sw_m, &sw_offs, &sw_lens, false)?;

    let mut all_bits = 0u128;
    let mut all_bytes = 0u64;
    let mut all_tgts = 0u64;
    let mut all_top1 = 0u64;
    let mut nov_bits = 0u128;
    let mut nov_bytes = 0u64;
    let mut nov_tgts = 0u64;
    let mut nov_top1 = 0u64;
    let mut inc_bits = 0u128;
    let mut inc_bytes = 0u64;
    let mut inc_tgts = 0u64;
    let mut eos_tgts = 0u64;
    let mut eos_top1 = 0u64;
    let mut sw_all_bits = 0u128;
    let mut shuffle_pairs = Vec::with_capacity(n);

    for i in 0..n {
        let r = &recs[i];
        let off = offs[i] as usize;
        let ar = &ans_ranges[i];
        let sw_off = sw_offs[i] as usize;
        let sw_s = sw_ans_start[i];
        let mut r_true_bits = 0u128;
        let mut r_sw_bits = 0u128;
        let mut r_bytes = 0u128;
        for pos in ar.ans_s..ar.ans_e {
            let tgt = r.tokens[pos];
            let b_len = u64::from(id_bytes[usize::from(tgt)]);
            let tb = u128::from(bits_q12(true_masses[off + pos]).map_err(|e| e.to_string())?);
            let sb = u128::from(
                bits_q12(sw_masses[sw_off + sw_s + (pos - ar.ans_s)]).map_err(|e| e.to_string())?,
            );
            r_true_bits += tb;
            r_sw_bits += sb;
            r_bytes += u128::from(b_len);
            all_bits += tb;
            sw_all_bits += sb;
            all_bytes += b_len;
            all_tgts += 1;
            let hit = u64::from(true_greedy[off + pos] == tgt);
            all_top1 += hit;
            if tgt == eos_id {
                eos_tgts += 1;
                eos_top1 += hit;
            }
            if r.novel[pos] == 1 && r.absent[pos] == 1 {
                nov_bits += tb;
                nov_bytes += b_len;
                nov_tgts += 1;
                nov_top1 += hit;
            } else if r.absent[pos] == 0 {
                inc_bits += tb;
                inc_bytes += b_len;
                inc_tgts += 1;
            }
            if tgt == eos_id {
                break;
            }
        }
        if r_bytes > 0 {
            shuffle_pairs.push(ShufflePair {
                true_bits: r_true_bits,
                swap_bits: r_sw_bits,
                bytes: r_bytes,
            });
        }
    }

    let true_mbpb = micro_bpb_from_q12(all_bits, all_bytes);
    let sw_mbpb = micro_bpb_from_q12(sw_all_bits, all_bytes);
    let delta_mbpb = signed_micro_bpb_diff(
        sw_all_bits,
        u128::from(all_bytes),
        all_bits,
        u128::from(all_bytes),
    );
    let (ci_lo, ci_hi) = paired_bootstrap_ci95_weighted(&shuffle_pairs, 0xD870_E101_2026_1127);

    Ok(json!({
        "records": n,
        "all_answer": {
            "targets": all_tgts,
            "bytes": all_bytes,
            "bits_q12": all_bits.to_string(),
            "micro_bpb": true_mbpb,
            "top1_permille": (all_top1 * 1000) / all_tgts.max(1),
        },
        "novel_absent_answer": {
            "targets": nov_tgts,
            "bytes": nov_bytes,
            "bits_q12": nov_bits.to_string(),
            "micro_bpb": micro_bpb_from_q12(nov_bits, nov_bytes),
            "top1_permille": (nov_top1 * 1000) / nov_tgts.max(1),
        },
        "in_context_answer": {
            "targets": inc_tgts,
            "bytes": inc_bytes,
            "micro_bpb": micro_bpb_from_q12(inc_bits, inc_bytes),
        },
        "gold_eos": {
            "targets": eos_tgts,
            "top1": eos_top1,
            "top1_permille": (eos_top1 * 1000) / eos_tgts.max(1),
        },
        "counterfactual_prompt_shuffle": {
            "true_prompt_micro_bpb": true_mbpb,
            "swapped_prompt_micro_bpb": sw_mbpb,
            "delta_micro_bpb": delta_mbpb,
            "ci95_lo_micro_bpb": ci_lo,
            "ci95_hi_micro_bpb": ci_hi,
            "prompt_conditioned_pass": ci_lo > 0,
        },
    }))
}

fn synthetic_bench_prompt(ctx_len: usize) -> Vec<u16> {
    (0..ctx_len)
        .map(|i| {
            if i == 0 {
                0
            } else {
                (1 + (splitmix64(i as u64 + 17) % 4095)) as u16
            }
        })
        .collect()
}

// ---------------------------------------------------------------------------
// Gate 3: Pure-Int Carry-Preserving `UORBFY04` Training Driver on `TRAIN`
// ---------------------------------------------------------------------------

/// Vocabulary table names for `--vocab-table`. `sorted` is the `antigravity-7` table: tokens in
/// descending `TRAIN` frequency, the start token last. `balanced` spreads the `TRAIN` token
/// mass evenly over the 64 coarse cells. Either one is a bijection; the kernels read slots only.
#[cfg(any(feature = "cuda", test))]
const VOCAB_TABLE_SORTED: &str = "sorted";
#[cfg(any(feature = "cuda", test))]
const VOCAB_TABLE_BALANCED: &str = "balanced";

#[cfg(any(feature = "cuda", test))]
fn vocab_table_perm(kind: &str, counts: &[u64; HIER_VOCAB]) -> Res<Vec<u16>> {
    match kind {
        VOCAB_TABLE_SORTED => Ok(build_frequency_sorted_vocab_perm(counts).0),
        VOCAB_TABLE_BALANCED => Ok(build_frequency_balanced_vocab_perm(counts).0),
        other => Err(format!("--vocab-table: expected sorted or balanced, got {other}")),
    }
}

#[cfg(feature = "cuda")]
fn compute_train_token_counts(toks: &[u16]) -> [u64; HIER_VOCAB] {
    let mut counts = [0u64; HIER_VOCAB];
    for &t in toks {
        let idx = usize::from(t);
        if idx > 0 && idx < HIER_VOCAB {
            counts[idx] += 1;
        }
    }
    counts
}

fn schedule_lr_q8_v4(
    is_sft: bool,
    phase_step: u64,
    phase_total_steps: u64,
    lr_q8_init: i32,
) -> i32 {
    let total = phase_total_steps.max(1) as i64;
    let step = phase_step.min(phase_total_steps) as i64;
    if !is_sft {
        let warmup = 200i64.min(total);
        if step <= warmup {
            let lo = 512i64.min(i64::from(lr_q8_init));
            let span = i64::from(lr_q8_init) - lo;
            return (lo + (span * step) / warmup.max(1)).max(32) as i32;
        }
        let decay_steps = (total - warmup).max(1);
        let decay_pos = step - warmup;
        let lo = 512i64.min(i64::from(lr_q8_init));
        let span = i64::from(lr_q8_init) - lo;
        (i64::from(lr_q8_init) - (span * decay_pos) / decay_steps).max(128) as i32
    } else {
        let sft_hi = (i64::from(lr_q8_init) >> 2).max(256);
        let sft_lo = 256i64.min(sft_hi);
        let span = sft_hi - sft_lo;
        (sft_hi - (span * step) / total).max(128) as i32
    }
}

#[cfg(feature = "cuda")]
fn cmd_train_int(args: &[String]) -> Res<()> {
    let corpus_dir = PathBuf::from(flag_val(args, "--corpus-dir")?);
    let heldout_path = PathBuf::from(flag_val(args, "--heldout")?);
    let tok_path = PathBuf::from(flag_val(args, "--tokenizer")?);
    let m2_dir = PathBuf::from(flag_val(args, "--m2-dir")?);
    let out_ckpt = PathBuf::from(flag_val(args, "--out-ckpt")?);
    let out_report = PathBuf::from(flag_val(args, "--out-report")?);
    let out_replay = opt_flag(args, "--out-replay").map(PathBuf::from);
    let dim: usize = opt_flag(args, "--dim").and_then(|s| s.parse().ok()).unwrap_or(512);
    let layers: usize = opt_flag(args, "--layers").and_then(|s| s.parse().ok()).unwrap_or(10);
    let reglu_branches: usize = opt_flag(args, "--reglu-branches")
        .and_then(|s| s.parse().ok())
        .unwrap_or(4);
    let pkm_heads: usize = opt_flag(args, "--pkm-heads")
        .and_then(|s| s.parse().ok())
        .unwrap_or(8);
    let sub_keys: usize = opt_flag(args, "--pkm-sub-keys")
        .and_then(|s| s.parse().ok())
        .unwrap_or(32);
    let loss_k: i32 = opt_flag(args, "--loss-k").and_then(|s| s.parse().ok()).unwrap_or(64);
    let pretrain_tokens: usize = opt_flag(args, "--pretrain-tokens")
        .and_then(|s| s.parse().ok())
        .unwrap_or(200_000_000);
    let pretrain_stages: usize = opt_flag(args, "--pretrain-stages")
        .and_then(|s| s.parse().ok())
        .unwrap_or(2);
    let sft_tokens: usize = opt_flag(args, "--sft-tokens")
        .and_then(|s| s.parse().ok())
        .unwrap_or(50_000_000);
    let sft_eos_shift: u32 = opt_flag(args, "--sft-eos-shift")
        .and_then(|s| s.parse().ok())
        .unwrap_or(2);
    let batch_size: usize = opt_flag(args, "--batch").and_then(|s| s.parse().ok()).unwrap_or(192);
    let seq_len: usize = opt_flag(args, "--seq-len").and_then(|s| s.parse().ok()).unwrap_or(512);
    let lr_q8_init: i32 = opt_flag(args, "--lr-q8").and_then(|s| s.parse().ok()).unwrap_or(8_192);
    let wd_shift: u32 = opt_flag(args, "--wd-shift").and_then(|s| s.parse().ok()).unwrap_or(20);
    let eps: u64 = opt_flag(args, "--eps").and_then(|s| s.parse().ok()).unwrap_or(16);
    let seed: u64 = opt_flag(args, "--seed").and_then(|s| s.parse().ok()).unwrap_or(20261128);
    let learn_pkm_keys = !has_flag(args, "--freeze-pkm-keys");
    // Carry retention band code: 0 = none (the `antigravity-7` behaviour), 1 = octave bands.
    let carry_band: u8 = match opt_flag(args, "--carry-band") {
        Some(s) => s.parse().map_err(|_| format!("--carry-band: not a band code: {s}"))?,
        None => CARRY_BAND_NONE,
    };
    // Vocabulary table: `sorted` (the `antigravity-7` behaviour) unless the flag says otherwise.
    let vocab_table =
        opt_flag(args, "--vocab-table").unwrap_or_else(|| VOCAB_TABLE_SORTED.to_owned());
    if vocab_table != VOCAB_TABLE_SORTED && vocab_table != VOCAB_TABLE_BALANCED {
        return Err(format!("--vocab-table: expected sorted or balanced, got {vocab_table}"));
    }
    // Conversation look-back: 0 = none (the saved `f0` recipe), 1 = the exact latest-match read.
    let lookback = match opt_flag(args, "--lookback").as_deref() {
        None | Some("0") => false,
        Some("1") => true,
        Some(other) => return Err(format!("--lookback: expected 0 or 1, got {other}")),
    };
    // Optional folder that receives one saved model per finished stage. Off unless given.
    let stage_ckpt_dir = opt_flag(args, "--stage-ckpt-dir").map(PathBuf::from);

    if pretrain_stages == 0 {
        return Err("pretrain_stages must be >= 1".to_owned());
    }
    let loss_kind = LossKind::HuiBelkinRescaledSquare {
        pos_weight_k: loss_k.max(1),
    };

    let tok_bytes = read_and_pin(&tok_path, Some(PIN_TOKENIZER_SHA256), "tokenizer.json")?;
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&tok_bytes)
        .ok_or_else(|| "failed to load tokenizer.json".to_owned())?;
    let m2_cases = load_fresh256_cases(&m2_dir, &tok)?;
    let mut tok_byte_lens = vec![0u64; HIER_VOCAB];
    for id in 0..HIER_VOCAB {
        tok_byte_lens[id] = tok.decode(&[id as u32]).len() as u64;
    }

    let heldout_bytes =
        read_and_pin(&heldout_path, Some(PIN_HELDOUT_SHA256), "chat-v0-p2 heldout.u16")?;
    let heldout_tokens = parse_uort_u16(&heldout_bytes)?;
    let id_bytes =
        read_and_pin(&corpus_dir.join("id-bytes.u8"), Some(PIN_ID_BYTES_SHA256), "id-bytes.u8")?;
    let dev_recs = load_proto2_dev_records(&corpus_dir, "dev-tune", 256)?;

    // Optional recall slice mixed into SFT. Off unless `--sft-mix-dir` is given; then both
    // files are pinned by the two SHA-256 flags, and a missing pin is an error.
    let sft_mix: Option<(Vec<u16>, Vec<u8>, String, String)> = match opt_flag(args, "--sft-mix-dir")
    {
        None => {
            if opt_flag(args, "--sft-mix-tokens-sha256").is_some()
                || opt_flag(args, "--sft-mix-mask-sha256").is_some()
            {
                return Err("--sft-mix-*-sha256 given without --sft-mix-dir".to_owned());
            }
            None
        }
        Some(dir) => {
            let dir = PathBuf::from(dir);
            let tok_sha = flag_val(args, "--sft-mix-tokens-sha256")?;
            let mask_sha = flag_val(args, "--sft-mix-mask-sha256")?;
            let tok_bytes = read_and_pin(&dir.join("tokens.u16"), Some(&tok_sha), "SFT mix tokens.u16")?;
            let mix_toks = parse_uort_u16(&tok_bytes)?;
            let mix_mask =
                read_and_pin(&dir.join("response_mask.u8"), Some(&mask_sha), "SFT mix response_mask.u8")?;
            if mix_toks.iter().any(|&t| usize::from(t) >= HIER_VOCAB) {
                return Err("SFT mix: a token id is outside the vocabulary".to_owned());
            }
            println!(
                "[v4 sft-mix] {} tokens, {} answer-mask tokens, from {}",
                mix_toks.len(),
                mix_mask.iter().filter(|&&m| m == 1).count(),
                dir.display()
            );
            Some((mix_toks, mix_mask, tok_sha, mask_sha))
        }
    };

    // Stream-verify FULL SHA-256 of `train.{tokens.u16,mask.u8}` while keeping only needed prefix.
    let need_tokens = pretrain_tokens + sft_tokens + 2_000_000;
    let train_toks = read_and_pin_prefix_uort(
        &corpus_dir.join("train.tokens.u16"),
        Some(PIN_TRAIN_TOK_SHA256),
        need_tokens,
        "train.tokens.u16",
    )?;
    let train_mask = read_and_pin_prefix_u8(
        &corpus_dir.join("train.mask.u8"),
        Some(PIN_TRAIN_MASK_SHA256),
        train_toks.len(),
        "train.mask.u8",
    )?;
    if train_toks.len() < pretrain_tokens + sft_tokens {
        return Err(format!(
            "train.tokens.u16 too short: {} < {}",
            train_toks.len(),
            pretrain_tokens + sft_tokens
        ));
    }
    let train_counts = compute_train_token_counts(&train_toks[..pretrain_tokens + sft_tokens]);

    // Build disjoint contiguous carry-preserving stage plans (`200M` unique Pretrain + `50M` SFT).
    let stage_span = pretrain_tokens / pretrain_stages;
    let mut stage_plans: Vec<(String, bool, u32, CarryStreamPlan)> = Vec::new();
    for st_i in 0..pretrain_stages {
        let s0 = st_i * stage_span;
        let s1 = if st_i + 1 == pretrain_stages {
            pretrain_tokens
        } else {
            (st_i + 1) * stage_span
        };
        let plan = build_carry_streams(
            &train_toks,
            &train_mask,
            s0,
            s1,
            batch_size,
            seq_len,
            true,
            seed ^ ((st_i as u64 + 1) * 0xA5A5_0001),
        )?;
        stage_plans.push((
            format!("pretrain_stage_{}_all_non_bos", st_i + 1),
            false,
            0,
            plan,
        ));
    }
    if sft_tokens > 0 {
        let plan = match &sft_mix {
            None => build_carry_streams(
                &train_toks,
                &train_mask,
                pretrain_tokens,
                pretrain_tokens + sft_tokens,
                batch_size,
                seq_len,
                false,
                seed ^ 0x5F70_0001,
            )?,
            Some((mix_toks, mix_mask, _, _)) => {
                let (span_toks, span_mask) = sft_span_with_mix(
                    &train_toks,
                    &train_mask,
                    pretrain_tokens,
                    sft_tokens,
                    mix_toks,
                    mix_mask,
                )?;
                println!(
                    "[v4 sft-mix] SFT span {} tokens: {} from TRAIN, {} from the slice",
                    span_toks.len(),
                    span_toks.len() - mix_toks.len(),
                    mix_toks.len()
                );
                build_carry_streams(
                    &span_toks,
                    &span_mask,
                    0,
                    span_toks.len(),
                    batch_size,
                    seq_len,
                    false,
                    seed ^ 0x5F70_0001,
                )?
            }
        };
        stage_plans.push((
            format!("sft_answer_only_eos{}x", 1u32 << sft_eos_shift.min(4)),
            true,
            sft_eos_shift,
            plan,
        ));
    }
    drop(train_toks);
    drop(train_mask);
    if lookback {
        let t_rows = Instant::now();
        for (_, _, _, plan) in &mut stage_plans {
            plan.lanes_lb = lookback_rows_for_lanes(&plan.lanes_tok);
        }
        println!("[v4 lookback] rows for every lane token computed in {}s", t_rows.elapsed().as_secs());
    }

    let pretrain_total_steps: u64 = stage_plans
        .iter()
        .filter(|(_, is_sft, _, _)| !*is_sft)
        .map(|(_, _, _, p)| p.steps as u64)
        .sum();
    let sft_total_steps: u64 = stage_plans
        .iter()
        .filter(|(_, is_sft, _, _)| *is_sft)
        .map(|(_, _, _, p)| p.steps as u64)
        .sum();

    let cfg = ButterflyV4Config {
        vocab: HIER_VOCAB,
        dim,
        layers,
        reglu_branches,
        pkm_heads,
        pkm_sub_keys: sub_keys,
        loss_kind,
        seed,
    };
    let mut model = ButterflyV4Model::new(cfg).map_err(|e| e.to_string())?;
    model.init_carry_bands(carry_band).map_err(|e| e.to_string())?;
    let perm = vocab_table_perm(&vocab_table, &train_counts)?;
    model.set_vocab_perm(perm).map_err(|e| e.to_string())?;
    if lookback {
        // The table starts at zero, so at step 0 this arm computes exactly what the other does.
        model.enable_lookback().map_err(|e| e.to_string())?;
    }
    let mut adam =
        uor_r4_native_vector::butterfly_rotor_v4::ButterflyV4AdamState::zeros_for(&model);
    let mut gpu = cuda_backend::gpu::CudaV4ButterflyEngine::new(&model, &adam, batch_size, seq_len)?;

    let eos_id = EOS_ID;
    let t_start = Instant::now();
    let mut stage_logs = Vec::new();
    let mut best_dev_mbpb = u64::MAX;
    let mut best_stage = 0usize;
    let mut best_model = model.clone();
    let mut sft_last_model: Option<ButterflyV4Model> = None;

    let e0_bar_a = eval_bar_a_with(
        |ft, fm, o, l, rb| gpu.eval_records(ft, fm, o, l, rb),
        Some(&model),
        &heldout_tokens,
        &tok_byte_lens,
    )?;
    let e0_e1 = eval_e1_devtune_with(
        |ft, fm, o, l, rb| gpu.eval_records(ft, fm, o, l, rb),
        &dev_recs,
        &id_bytes,
        eos_id,
        256,
    )?;
    println!(
        "[v4 stage 0] chat-v0-p2={} E1_all={} E1_nov={} params={} bytes={} D={} L={} ReGLU={} H={} sk={}",
        e0_bar_a["stream_basis_micro_bpb"],
        e0_e1["all_answer"]["micro_bpb"],
        e0_e1["novel_absent_answer"]["micro_bpb"],
        model.param_count(),
        model.to_bytes().len(),
        dim,
        layers,
        reglu_branches,
        pkm_heads,
        sub_keys,
    );
    stage_logs.push(json!({
        "stage": 0, "phase": "init", "steps_total": 0, "bar_a": e0_bar_a, "e1_devtune": e0_e1,
    }));

    let mut global_step = 0u64;
    let mut pretrain_step = 0u64;
    let mut sft_step = 0u64;
    let total_stages = stage_plans.len();
    let stride = seq_len + 1;
    let mut b_toks = vec![0u16; batch_size * stride];
    let mut b_mask = vec![0u8; batch_size * stride];
    let mut b_lb = vec![LOOKBACK_NO_ROW; if lookback { batch_size * stride } else { 0 }];
    let b_lens = vec![stride as u32; batch_size];

    for (st_idx, (phase, is_sft, eos_sh, plan)) in stage_plans.iter().enumerate() {
        let stage_num = st_idx + 1;
        let st_t0 = Instant::now();
        gpu.reset_stream_states()?;

        let mut st_loss_sum = 0u128;
        let mut st_sup_sum = 0u64;
        let mut st_tok_sum = 0u64;
        let mut win_loss_sum = 0u128;
        let mut win_sup_sum = 0u64;
        let mut win_loss_mid = 0u64;
        let mut win_loss_last = 0u64;
        let mut window_curve = Vec::new();
        let mid_step = plan.steps / 2;

        for k in 0..plan.steps {
            let off = k * seq_len;
            for bi in 0..batch_size {
                b_toks[bi * stride..(bi + 1) * stride]
                    .copy_from_slice(&plan.lanes_tok[bi][off..off + stride]);
                b_mask[bi * stride..(bi + 1) * stride]
                    .copy_from_slice(&plan.lanes_mask[bi][off..off + stride]);
                if lookback {
                    b_lb[bi * stride..(bi + 1) * stride]
                        .copy_from_slice(&plan.lanes_lb[bi][off..off + stride]);
                }
            }
            st_tok_sum += (batch_size * seq_len) as u64;

            gpu.zero_grads()?;
            let (bloss, bsup) = gpu.accumulate_batch(
                &b_toks,
                &b_mask,
                lookback.then_some(b_lb.as_slice()),
                &b_lens,
                stride,
                true,
                *eos_sh,
            )?;
            st_loss_sum += bloss;
            st_sup_sum += bsup;
            win_loss_sum += bloss;
            win_sup_sum += bsup;

            global_step += 1;
            let lr_now = if !*is_sft {
                pretrain_step += 1;
                schedule_lr_q8_v4(false, pretrain_step, pretrain_total_steps, lr_q8_init)
            } else {
                sft_step += 1;
                schedule_lr_q8_v4(true, sft_step, sft_total_steps, lr_q8_init)
            };
            let step_seed = seed ^ (global_step.wrapping_mul(0x9E37_79B9_7F4A_7C15));
            gpu.apply_adamw_step(step_seed, lr_now, wd_shift, eps, true, learn_pkm_keys)?;

            if (k + 1) % 100 == 0 || k + 1 == plan.steps {
                let elapsed_ms = st_t0.elapsed().as_millis().max(1);
                let tok_s = (u128::from(st_tok_sum) * 1000) / elapsed_ms;
                let mean_loss = (st_loss_sum / u128::from(st_sup_sum.max(1))) as u64;
                let win_loss = (win_loss_sum / u128::from(win_sup_sum.max(1))) as u64;
                if k + 1 >= mid_step && win_loss_mid == 0 {
                    win_loss_mid = win_loss;
                }
                win_loss_last = win_loss;
                window_curve.push(json!({"step_in_stage": k + 1, "win_loss_q15": win_loss, "lr_q8": lr_now}));
                println!(
                    "  [v4 stage {stage_num}/{total_stages} ({phase}) {}/{} gstep={global_step}] win_loss_q15={win_loss} st_loss_q15={mean_loss} tok/s={tok_s} lr_q8={lr_now}",
                    k + 1,
                    plan.steps
                );
                win_loss_sum = 0;
                win_sup_sum = 0;
            }
        }

        gpu.download_into(&mut model, &mut adam)?;
        model.step = global_step;
        if *is_sft {
            sft_last_model = Some(model.clone());
        }
        let st_secs = st_t0.elapsed().as_secs();
        let bar_a = eval_bar_a_with(
            |ft, fm, o, l, rb| gpu.eval_records(ft, fm, o, l, rb),
            Some(&model),
            &heldout_tokens,
            &tok_byte_lens,
        )?;
        let e1 = eval_e1_devtune_with(
            |ft, fm, o, l, rb| gpu.eval_records(ft, fm, o, l, rb),
            &dev_recs,
            &id_bytes,
            eos_id,
            256,
        )?;
        let bar_a_mbpb = bar_a["stream_basis_micro_bpb"].as_u64().unwrap_or(u64::MAX);
        let dev_mbpb = e1["all_answer"]["micro_bpb"].as_u64().unwrap_or(u64::MAX);
        if dev_mbpb < best_dev_mbpb {
            best_dev_mbpb = dev_mbpb;
            best_stage = stage_num;
            best_model = model.clone();
        }
        println!(
            "[v4 stage {stage_num} DONE in {st_secs}s] chat-v0-p2={} top1={}‰ E1_all={} E1_nov={} shuf_delta={} gold_eos={}/82 win_mid={} win_last={}",
            bar_a_mbpb,
            bar_a["top1_permille"],
            dev_mbpb,
            e1["novel_absent_answer"]["micro_bpb"],
            e1["counterfactual_prompt_shuffle"]["delta_micro_bpb"],
            e1["gold_eos"]["top1"],
            win_loss_mid,
            win_loss_last
        );
        if let Some(dir) = &stage_ckpt_dir {
            // A stage save is insurance, never a result: a failed write is reported and the
            // run goes on, so a long run is not lost to it.
            let path = dir.join(format!("stage{stage_num}.uorbfy04"));
            let bytes = model.to_bytes();
            match fs::create_dir_all(dir).and_then(|()| fs::write(&path, &bytes)) {
                Ok(()) => println!(
                    "[v4 save] stage {stage_num} {} sha256={}",
                    path.display(),
                    sha256_hex(&bytes)
                ),
                Err(e) => println!("[v4 save] WARNING stage {stage_num} not saved to {}: {e}", path.display()),
            }
        }
        stage_logs.push(json!({
            "stage": stage_num,
            "phase": phase,
            "steps_in_stage": plan.steps,
            "steps_total": global_step,
            "dialogues_in_stage": plan.total_dialogues,
            "tokens_seen": plan.total_tokens,
            "supervised_targets": st_sup_sum,
            "mean_loss_q15": (st_loss_sum / u128::from(st_sup_sum.max(1))) as u64,
            "win_loss_mid_q15": win_loss_mid,
            "win_loss_last_q15": win_loss_last,
            "window_curve": window_curve,
            "wall_secs": st_secs,
            "bar_a": bar_a,
            "e1_devtune": e1,
        }));
    }

    let ckpt_bytes = best_model.to_bytes();
    let ckpt_sha = sha256_hex(&ckpt_bytes);
    fs::write(&out_ckpt, &ckpt_bytes).map_err(|e| e.to_string())?;
    let cold_model =
        ButterflyV4Model::from_bytes(&fs::read(&out_ckpt).map_err(|e| e.to_string())?)
            .map_err(|e| e.to_string())?;
    if cold_model != best_model {
        return Err("cold UORBFY04 reload mismatch!".to_owned());
    }
    let cold_prepared = ButterflyV4Prepared::from_model(&cold_model).map_err(|e| e.to_string())?;

    if let Some(ref replay_path) = out_replay {
        let prompt = synthetic_bench_prompt(2048);
        let mut sess = cold_prepared.new_session();
        let mut last = 0u16;
        for &tok_v in &prompt {
            last = cold_prepared
                .step_greedy(tok_v, &mut sess)
                .map_err(|e| e.to_string())?;
        }
        let mut seq = prompt;
        for _ in 0..128 {
            seq.push(last);
            last = cold_prepared
                .step_greedy(last, &mut sess)
                .map_err(|e| e.to_string())?;
        }
        let mut eval_mask = vec![0u8; seq.len()];
        for m in eval_mask.iter_mut().skip(2048) {
            *m = 1;
        }
        let cold_adam =
            uor_r4_native_vector::butterfly_rotor_v4::ButterflyV4AdamState::zeros_for(&cold_model);
        let cold_gpu = cuda_backend::gpu::CudaV4ButterflyEngine::new(&cold_model, &cold_adam, 1, 1)?;
        let (gpu_masses, gpu_greedy) =
            cold_gpu.eval_records(&seq, &eval_mask, &[0u64], &[seq.len() as u32], false)?;
        let gpu_gen_tokens: Vec<u16> = gpu_greedy[2048..2048 + 128].to_vec();
        let gpu_gen_masses: Vec<u64> = gpu_masses[2048..2048 + 128].to_vec();
        if gpu_gen_tokens != seq[2048..2048 + 128] {
            return Err("CUDA=CPU replay fixture mismatch on cold UORBFY04!".to_owned());
        }
        let fixture = json!({
            "schema": "uor-r4.gate1-v4-replay-fixture/1",
            "artifact_sha256": ckpt_sha,
            "context_len": 2048,
            "gen_len": 128,
            "gpu_greedy_tokens": gpu_gen_tokens,
            "gpu_q48_masses": gpu_gen_masses,
        });
        fs::write(replay_path, serde_json::to_string_pretty(&fixture).unwrap())
            .map_err(|e| e.to_string())?;
    }

    let e2 = eval_e2_freerun_cpu(&cold_prepared, &tok, &dev_recs, 200, 128)?;
    let e3 = eval_e3_m2_unwrapped_cpu(&cold_prepared, &tok, &m2_cases)?;
    let e4 = eval_e4_checkable_cpu(&cold_prepared, &tok)?;
    let best_unwrapped = json!({
        "e2_freerun": e2,
        "e3_m2_unwrapped": e3,
        "e4_checkable": e4,
    });
    let sft_unwrapped = if let Some(ref sm) = sft_last_model {
        if best_stage != total_stages {
            let sp = ButterflyV4Prepared::from_model(sm).map_err(|e| e.to_string())?;
            json!({
                "e2_freerun": eval_e2_freerun_cpu(&sp, &tok, &dev_recs, 200, 128)?,
                "e3_m2_unwrapped": eval_e3_m2_unwrapped_cpu(&sp, &tok, &m2_cases)?,
                "e4_checkable": eval_e4_checkable_cpu(&sp, &tok)?,
            })
        } else {
            best_unwrapped.clone()
        }
    } else {
        best_unwrapped.clone()
    };

    let report = json!({
        "schema": "uor-r4.gate1-v4-int-report/1",
        "config": {
            "mode": "uorbfy04_pure_int_q15_adamw_carry512",
            "dim": dim,
            "layers": layers,
            "reglu_branches": reglu_branches,
            "pkm_heads": pkm_heads,
            "pkm_sub_keys": sub_keys,
            "pkm_head_dim": cfg.pkm_head_dim(),
            "pkm_key_dim": cfg.pkm_key_dim(),
            "loss_kind": format!("{loss_kind:?}"),
            "learn_pkm_keys": learn_pkm_keys,
            "pretrain_tokens": pretrain_tokens,
            "pretrain_stages": pretrain_stages,
            "sft_tokens": sft_tokens,
            "sft_eos_shift": sft_eos_shift,
            "sft_mix": sft_mix.as_ref().map(|(t, m, ts, ms)| json!({
                "tokens": t.len(),
                "answer_mask_tokens": m.iter().filter(|&&b| b == 1).count(),
                "tokens_sha256": ts,
                "mask_sha256": ms,
            })),
            "batch_size": batch_size,
            "seq_len": seq_len,
            "carry_preserving": true,
            "reset_on_bos": true,
            "lr_q8_init": lr_q8_init,
            "wd_shift": wd_shift,
            "eps": eps,
            "seed": seed,
            "carry_band_code": best_model.carry_band_code,
            "vocab_table": vocab_table,
            "lookback": best_model.has_lookback(),
            "lookback_table_values": best_model.lookback_emb.len(),
            "param_count": best_model.param_count(),
            "artifact_bytes": ckpt_bytes.len(),
            "artifact_sha256": ckpt_sha,
        },
        "total_wall_secs": t_start.elapsed().as_secs(),
        "best_stage": best_stage,
        "best_dev_e1_all_micro_bpb": best_dev_mbpb,
        "stages": stage_logs,
        "unwrapped_eval_best_cold": best_unwrapped,
        "unwrapped_eval_sft_cold": sft_unwrapped,
    });
    fs::write(&out_report, serde_json::to_string_pretty(&report).unwrap())
        .map_err(|e| e.to_string())?;
    println!(
        "Saved {} ({} B, sha256={}) & {}",
        out_ckpt.display(),
        ckpt_bytes.len(),
        &ckpt_sha[..12],
        out_report.display()
    );
    Ok(())
}

// ---------------------------------------------------------------------------
// Apple M1 / Host Native Serving Bench + Fail-Closed CUDA=M1 Replay
// ---------------------------------------------------------------------------

fn cmd_bench_cpu(args: &[String]) -> Res<()> {
    let init_bench = has_flag(args, "--init-bench");
    let out_path = opt_flag(args, "--out").map(PathBuf::from);
    let replay_fixture_path = opt_flag(args, "--replay-fixture").map(PathBuf::from);
    let ctx_len: usize = opt_flag(args, "--context")
        .and_then(|s| s.parse().ok())
        .unwrap_or(2048);
    let gen_len: usize = opt_flag(args, "--gen")
        .and_then(|s| s.parse().ok())
        .unwrap_or(128);
    let runs: usize = opt_flag(args, "--runs")
        .and_then(|s| s.parse().ok())
        .unwrap_or(7);

    let t_open = Instant::now();
    let (raw_len, sha, model) = if init_bench {
        let dim: usize = opt_flag(args, "--dim").and_then(|s| s.parse().ok()).unwrap_or(512);
        let layers: usize = opt_flag(args, "--layers").and_then(|s| s.parse().ok()).unwrap_or(10);
        let reglu_branches: usize = opt_flag(args, "--reglu-branches")
            .and_then(|s| s.parse().ok())
            .unwrap_or(4);
        let pkm_heads: usize = opt_flag(args, "--pkm-heads")
            .and_then(|s| s.parse().ok())
            .unwrap_or(8);
        let sub_keys: usize = opt_flag(args, "--pkm-sub-keys")
            .and_then(|s| s.parse().ok())
            .unwrap_or(32);
        let cfg = ButterflyV4Config {
            vocab: HIER_VOCAB,
            dim,
            layers,
            reglu_branches,
            pkm_heads,
            pkm_sub_keys: sub_keys,
            loss_kind: LossKind::HuiBelkinRescaledSquare { pos_weight_k: 64 },
            seed: 20261128,
        };
        let mut m = ButterflyV4Model::new(cfg).map_err(|e| e.to_string())?;
        let carry_band: u8 = match opt_flag(args, "--carry-band") {
            Some(s) => s.parse().map_err(|_| format!("--carry-band: not a band code: {s}"))?,
            None => CARRY_BAND_NONE,
        };
        m.init_carry_bands(carry_band).map_err(|e| e.to_string())?;
        let raw = m.to_bytes();
        let sha = sha256_hex(&raw);
        let m2 = ButterflyV4Model::from_bytes(&raw).map_err(|e| e.to_string())?;
        (raw.len(), sha, m2)
    } else {
        let ckpt_path = PathBuf::from(flag_val(args, "--ckpt")?);
        let raw = fs::read(&ckpt_path).map_err(|e| e.to_string())?;
        let sha = sha256_hex(&raw);
        let m = ButterflyV4Model::from_bytes(&raw).map_err(|e| e.to_string())?;
        (raw.len(), sha, m)
    };
    let t_prep = Instant::now();
    let prepared = ButterflyV4Prepared::from_model(&model).map_err(|e| e.to_string())?;
    let prep_ms = t_prep.elapsed().as_millis() as u64;
    let open_ms = t_open.elapsed().as_millis() as u64;

    let prompt = synthetic_bench_prompt(ctx_len);

    // Fail-closed 16-token parity check between ButterflyV4Prepared and ButterflyV4Model::step.
    {
        let mut s_ref = model.new_session();
        let mut s_fast = prepared.new_session();
        for &tok in prompt.iter().take(16) {
            let o_ref = model.step(tok, &mut s_ref).map_err(|e| e.to_string())?;
            let g_fast = prepared
                .step_greedy(tok, &mut s_fast)
                .map_err(|e| e.to_string())?;
            if g_fast != o_ref.greedy_token
                || s_fast.last_hidden_coarse_q15() != o_ref.hidden_coarse_q15.as_slice()
                || s_fast.last_hidden_fine_q15() != o_ref.hidden_fine_q15.as_slice()
            {
                return Err(
                    "FAIL-CLOSED ButterflyV4Prepared != ButterflyV4Model::step mismatch".to_owned(),
                );
            }
        }
    }

    let mut prefill_ms = Vec::with_capacity(runs);
    let mut decode_us = Vec::with_capacity(runs);
    let mut first_gen = Vec::new();
    let mut first_masses = Vec::new();
    let mut replay_diffs = 0usize;

    for r in 0..runs {
        let mut sess = prepared.new_session();
        let tp = Instant::now();
        let mut last = 0u16;
        for &tok in &prompt {
            last = prepared
                .step_greedy(tok, &mut sess)
                .map_err(|e| e.to_string())?;
        }
        prefill_ms.push(tp.elapsed().as_millis() as u64);

        let td = Instant::now();
        let mut gen = Vec::with_capacity(gen_len);
        let mut masses = if r == 0 {
            Vec::with_capacity(gen_len)
        } else {
            Vec::new()
        };
        for _ in 0..gen_len {
            if r == 0 {
                let m = prepared
                    .target_q48_mass(
                        sess.last_hidden_coarse_q15(),
                        sess.last_hidden_fine_q15(),
                        last,
                    )
                    .map_err(|e| e.to_string())?;
                masses.push(m);
            }
            gen.push(last);
            last = prepared
                .step_greedy(last, &mut sess)
                .map_err(|e| e.to_string())?;
        }
        decode_us.push(td.elapsed().as_micros().max(1) as u64);
        if r == 0 {
            first_gen = gen;
            first_masses = masses;
        } else if gen != first_gen {
            replay_diffs += 1;
        }
    }

    let mut cuda_replay_checked = false;
    let mut cuda_replay_diffs = 0usize;
    if let Some(ref fpath) = replay_fixture_path {
        let fraw = fs::read(fpath).map_err(|e| format!("read replay fixture: {e}"))?;
        let fval: Value = serde_json::from_slice(&fraw).map_err(|e| e.to_string())?;
        let fsha = fval["artifact_sha256"]
            .as_str()
            .ok_or("missing artifact_sha256")?;
        if fsha != sha {
            return Err(format!(
                "replay fixture artifact_sha256 mismatch: {fsha} != {sha}"
            ));
        }
        let fctx = fval["context_len"].as_u64().ok_or("missing context_len")? as usize;
        if fctx != ctx_len {
            return Err(format!(
                "replay fixture context_len mismatch: {fctx} != {ctx_len}"
            ));
        }
        let exp_toks: Vec<u16> = fval["gpu_greedy_tokens"]
            .as_array()
            .ok_or("missing gpu_greedy_tokens")?
            .iter()
            .map(|v| v.as_u64().unwrap_or(0) as u16)
            .collect();
        let exp_masses: Vec<u64> = fval["gpu_q48_masses"]
            .as_array()
            .ok_or("missing gpu_q48_masses")?
            .iter()
            .map(|v| v.as_u64().unwrap_or(0))
            .collect();
        if exp_toks.len() != first_gen.len() || exp_masses.len() != first_masses.len() {
            return Err("replay fixture length mismatch against bench-cpu gen_len".to_owned());
        }
        for (a, b) in first_gen.iter().zip(&exp_toks) {
            if a != b {
                cuda_replay_diffs += 1;
            }
        }
        for (a, b) in first_masses.iter().zip(&exp_masses) {
            if a != b {
                cuda_replay_diffs += 1;
            }
        }
        cuda_replay_checked = true;
        if cuda_replay_diffs != 0 {
            return Err(format!(
                "FAIL-CLOSED CUDA=CPU replay mismatch: {cuda_replay_diffs} diffs"
            ));
        }
    }

    prefill_ms.sort_unstable();
    decode_us.sort_unstable();
    let med_prefill_ms = prefill_ms[runs / 2];
    let med_decode_us = decode_us[runs / 2];
    let med_tok_per_sec = (u128::from(gen_len as u64) * 1_000_000u128) / u128::from(med_decode_us);

    let report = json!({
        "schema": "uor-r4.gate1-v4-cpu-bench/1",
        "serving_engine": "ButterflyV4Prepared_zero_alloc_precomputed_beta",
        "init_bench": init_bench,
        "artifact_bytes": raw_len,
        "artifact_sha256": sha,
        "param_count": model.param_count(),
        "dim": model.cfg.dim,
        "layers": model.cfg.layers,
        "reglu_branches": model.cfg.reglu_branches,
        "pkm_heads": model.cfg.pkm_heads,
        "pkm_sub_keys": model.cfg.pkm_sub_keys,
        "loss_kind": format!("{:?}", model.cfg.loss_kind),
        "cold_open_ms": open_ms,
        "prepare_beta_ms": prep_ms,
        "context_len": ctx_len,
        "gen_len": gen_len,
        "runs": runs,
        "median_prefill_ms": med_prefill_ms,
        "median_decode_us": med_decode_us,
        "median_decode_tok_per_sec": med_tok_per_sec as u64,
        "determinism_replay_diffs": replay_diffs,
        "cuda_vs_cpu_replay_checked": cuda_replay_checked,
        "cuda_vs_cpu_replay_diffs": cuda_replay_diffs,
    });
    if let Some(ref out_p) = out_path {
        fs::write(out_p, serde_json::to_string_pretty(&report).unwrap())
            .map_err(|e| e.to_string())?;
    }
    println!(
        "CPU bench V4 (Prepared D={} L={} ReGLU={} H={} sk={}, {} B): open={}ms (prep={}ms) prefill({})={}ms decode({})={} tok/s replay_diffs={} cuda_replay_diffs={}",
        model.cfg.dim,
        model.cfg.layers,
        model.cfg.reglu_branches,
        model.cfg.pkm_heads,
        model.cfg.pkm_sub_keys,
        raw_len,
        open_ms,
        prep_ms,
        ctx_len,
        med_prefill_ms,
        gen_len,
        med_tok_per_sec,
        replay_diffs,
        cuda_replay_diffs
    );
    Ok(())
}

// ---------------------------------------------------------------------------
// Free count: how often the conversation look-back alone names the next reply token
// ---------------------------------------------------------------------------

/// Bar fixed before the data was read. It is the share of reply tokens, in parts per thousand,
/// where the look-back read is right, its source is on the user's side of the conversation,
/// and the saved model's own pick is wrong. Below it the two-arm GPU run cannot decide
/// anything and is not run.
const LOOKBACK_COUNT_BAR_PER_MILLE: u64 = 20;

#[derive(Clone, Copy, Default)]
struct LookbackTally {
    records: u64,
    tokens: u64,
    reply_targets: u64,
    reply_bytes: u64,
    /// Reads present and reads right, one slot per matched length (two, three, four tokens).
    read: [u64; LOOKBACK_BUCKETS],
    read_right: [u64; LOOKBACK_BUCKETS],
    /// The same, counting only reads whose source token is not reply text.
    prompt_read: [u64; LOOKBACK_BUCKETS],
    prompt_right: [u64; LOOKBACK_BUCKETS],
    model_right: u64,
    prompt_right_model_wrong: u64,
    prompt_right_model_right: u64,
    prompt_wrong_model_right: u64,
    reply_right_model_wrong: u64,
    read_wrong_model_right: u64,
    model_bits_q12: u128,
    model_bits_q12_prompt_right: u128,
    model_bits_q12_read_right: u128,
    /// Reads whose source lies before the first reply, in the record's own prompt.
    first_prompt_read: u64,
    first_prompt_right: u64,
    /// The same with another record's prompt in place of the record's own.
    swapped_targets: u64,
    swapped_first_prompt_read: u64,
    swapped_first_prompt_right: u64,
}

impl LookbackTally {
    fn merge(&mut self, o: &Self) {
        self.records += o.records;
        self.tokens += o.tokens;
        self.reply_targets += o.reply_targets;
        self.reply_bytes += o.reply_bytes;
        for b in 0..LOOKBACK_BUCKETS {
            self.read[b] += o.read[b];
            self.read_right[b] += o.read_right[b];
            self.prompt_read[b] += o.prompt_read[b];
            self.prompt_right[b] += o.prompt_right[b];
        }
        self.model_right += o.model_right;
        self.prompt_right_model_wrong += o.prompt_right_model_wrong;
        self.prompt_right_model_right += o.prompt_right_model_right;
        self.prompt_wrong_model_right += o.prompt_wrong_model_right;
        self.reply_right_model_wrong += o.reply_right_model_wrong;
        self.read_wrong_model_right += o.read_wrong_model_right;
        self.model_bits_q12 += o.model_bits_q12;
        self.model_bits_q12_prompt_right += o.model_bits_q12_prompt_right;
        self.model_bits_q12_read_right += o.model_bits_q12_read_right;
        self.first_prompt_read += o.first_prompt_read;
        self.first_prompt_right += o.first_prompt_right;
        self.swapped_targets += o.swapped_targets;
        self.swapped_first_prompt_read += o.swapped_first_prompt_read;
        self.swapped_first_prompt_right += o.swapped_first_prompt_right;
    }
}

/// Parts per million, rounded to nearest.
fn ppm(n: u64, d: u64) -> u64 {
    if d == 0 {
        return 0;
    }
    ((u128::from(n) * 1_000_000 + u128::from(d) / 2) / u128::from(d)) as u64
}

/// Counts one record with its own prompt (look-back and saved model, teacher-forced) and once
/// more with `other`'s prompt in front of its replies (look-back only).
fn lookback_count_record(
    prepared: &ButterflyV4Prepared,
    rec: &DevRec,
    other: &DevRec,
    id_bytes: &[u8],
    tally: &mut LookbackTally,
) -> Res<()> {
    let n = rec.tokens.len();
    tally.records += 1;
    tally.tokens += n as u64;
    let mut look = ConversationLookback::new();
    let mut session = prepared.new_session();
    for t in 0..n.saturating_sub(1) {
        let read = look.observe(rec.tokens[t]);
        let pick = prepared
            .step_greedy(rec.tokens[t], &mut session)
            .map_err(|e| e.to_string())?;
        if rec.mask[t + 1] != 1 {
            continue;
        }
        let target = rec.tokens[t + 1];
        let mass = prepared
            .target_q48_mass(
                session.last_hidden_coarse_q15(),
                session.last_hidden_fine_q15(),
                target,
            )
            .map_err(|e| e.to_string())?;
        let bits = u128::from(bits_q12(mass).map_err(|e| e.to_string())?);
        let model_right = pick == target;
        tally.reply_targets += 1;
        tally.reply_bytes += u64::from(id_bytes[usize::from(target)]);
        tally.model_bits_q12 += bits;
        tally.model_right += u64::from(model_right);
        let Some(r) = read else {
            continue;
        };
        let bucket = usize::from(r.order) - LOOKBACK_MIN_ORDER;
        let source = r.source as usize;
        let from_prompt = rec.mask[source] != 1;
        let read_right = r.token == target;
        tally.read[bucket] += 1;
        tally.read_right[bucket] += u64::from(read_right);
        if read_right {
            tally.model_bits_q12_read_right += bits;
        } else if model_right {
            tally.read_wrong_model_right += 1;
        }
        if from_prompt {
            tally.prompt_read[bucket] += 1;
            tally.prompt_right[bucket] += u64::from(read_right);
            match (read_right, model_right) {
                (true, false) => tally.prompt_right_model_wrong += 1,
                (true, true) => tally.prompt_right_model_right += 1,
                (false, true) => tally.prompt_wrong_model_right += 1,
                (false, false) => {}
            }
            if read_right {
                tally.model_bits_q12_prompt_right += bits;
            }
        } else if read_right && !model_right {
            tally.reply_right_model_wrong += 1;
        }
        if source < rec.first_ans_start {
            tally.first_prompt_read += 1;
            tally.first_prompt_right += u64::from(read_right);
        }
    }

    let other_prompt = &other.tokens[..other.first_ans_start];
    let mut look = ConversationLookback::new();
    let mut last = None;
    for &tok in other_prompt {
        last = look.observe(tok);
    }
    for t in rec.first_ans_start..n {
        if rec.mask[t] == 1 {
            tally.swapped_targets += 1;
            if let Some(r) = last {
                if (r.source as usize) < other_prompt.len() {
                    tally.swapped_first_prompt_read += 1;
                    tally.swapped_first_prompt_right += u64::from(r.token == rec.tokens[t]);
                }
            }
        }
        last = look.observe(rec.tokens[t]);
    }
    Ok(())
}

fn cmd_lookback_count(args: &[String]) -> Res<()> {
    let corpus_dir = PathBuf::from(flag_val(args, "--corpus-dir")?);
    let model_path = PathBuf::from(flag_val(args, "--model")?);
    let model_sha = opt_flag(args, "--model-sha256");
    let out_path = opt_flag(args, "--out").map(PathBuf::from);
    let max_recs: usize = match opt_flag(args, "--max-recs") {
        Some(s) => s.parse().map_err(|_| format!("--max-recs: not a count: {s}"))?,
        None => 0,
    };
    let threads: usize = match opt_flag(args, "--threads") {
        Some(s) => s.parse().map_err(|_| format!("--threads: not a count: {s}"))?,
        None => std::thread::available_parallelism().map_or(1, |n| n.get()),
    }
    .max(1);

    println!(
        "lookback-count: bar fixed before reading any data: prompt-sourced read right and saved model wrong on >= {LOOKBACK_COUNT_BAR_PER_MILLE} per mille of reply tokens"
    );

    let id_bytes = read_and_pin(
        &corpus_dir.join("id-bytes.u8"),
        Some(PIN_ID_BYTES_SHA256),
        "id-bytes.u8",
    )?;
    if id_bytes.len() != HIER_VOCAB {
        return Err(format!("id-bytes.u8 has {} entries, expected {HIER_VOCAB}", id_bytes.len()));
    }
    let recs = load_proto2_dev_records(&corpus_dir, "dev-tune", max_recs)?;
    if recs.len() < 2 {
        return Err("need at least two dev-tune records".to_owned());
    }
    let raw = read_and_pin(&model_path, model_sha.as_deref(), "model")?;
    let model_sha_got = sha256_hex(&raw);
    let model = ButterflyV4Model::from_bytes(&raw).map_err(|e| e.to_string())?;
    if model.cfg.vocab != HIER_VOCAB {
        return Err(format!("model vocab {} is not {HIER_VOCAB}", model.cfg.vocab));
    }
    let prepared = ButterflyV4Prepared::from_model(&model).map_err(|e| e.to_string())?;

    let t0 = Instant::now();
    let n = recs.len();
    let threads = threads.min(n);
    let (prepared_ref, recs_ref, id_bytes_ref) = (&prepared, &recs, &id_bytes);
    let parts: Vec<Res<LookbackTally>> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..threads)
            .map(|w| {
                scope.spawn(move || {
                    let mut tally = LookbackTally::default();
                    let mut i = w;
                    while i < n {
                        lookback_count_record(
                            prepared_ref,
                            &recs_ref[i],
                            &recs_ref[(i + 1) % n],
                            id_bytes_ref,
                            &mut tally,
                        )?;
                        i += threads;
                    }
                    Ok(tally)
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().unwrap_or_else(|_| Err("count worker panicked".to_owned())))
            .collect()
    });
    let mut tally = LookbackTally::default();
    for part in parts {
        tally.merge(&part?);
    }
    let secs = t0.elapsed().as_secs();

    let targets = tally.reply_targets;
    let read_any: u64 = tally.read.iter().sum();
    let read_right: u64 = tally.read_right.iter().sum();
    let prompt_read: u64 = tally.prompt_read.iter().sum();
    let prompt_right: u64 = tally.prompt_right.iter().sum();
    let bar_met = u128::from(tally.prompt_right_model_wrong) * 1000
        >= u128::from(LOOKBACK_COUNT_BAR_PER_MILLE) * u128::from(targets)
        && targets > 0;
    let by_order = |v: &[u64; LOOKBACK_BUCKETS]| -> Value {
        json!({
            "two_tokens": v[0],
            "three_tokens": v[1],
            "four_tokens": v[LOOKBACK_BUCKETS - 1],
        })
    };
    let report = json!({
        "schema": "uor-r4.butterfly-v4.lookback-count/1",
        "split": "dev-tune",
        "model_sha256": model_sha_got,
        "dev_tune_tokens_sha256": PIN_DEVTUNE_TOK_SHA256,
        "dev_tune_mask_sha256": PIN_DEVTUNE_MASK_SHA256,
        "records": tally.records,
        "tokens": tally.tokens,
        "reply_targets": targets,
        "reply_bytes": tally.reply_bytes,
        "seconds": secs,
        "threads": threads,
        "lookback": {
            "read_present": read_any,
            "read_present_by_matched_length": by_order(&tally.read),
            "read_right": read_right,
            "read_right_by_matched_length": by_order(&tally.read_right),
            "read_right_ppm": ppm(read_right, targets),
            "prompt_sourced_present": prompt_read,
            "prompt_sourced_present_by_matched_length": by_order(&tally.prompt_read),
            "prompt_sourced_right": prompt_right,
            "prompt_sourced_right_by_matched_length": by_order(&tally.prompt_right),
            "prompt_sourced_right_ppm": ppm(prompt_right, targets),
        },
        "saved_model": {
            "pick_right": tally.model_right,
            "pick_right_ppm": ppm(tally.model_right, targets),
            "reply_micro_bpb": micro_bpb_from_q12(tally.model_bits_q12, tally.reply_bytes),
        },
        "together": {
            "prompt_right_model_wrong": tally.prompt_right_model_wrong,
            "prompt_right_model_wrong_ppm": ppm(tally.prompt_right_model_wrong, targets),
            "prompt_right_model_right": tally.prompt_right_model_right,
            "prompt_wrong_model_right": tally.prompt_wrong_model_right,
            "reply_sourced_right_model_wrong": tally.reply_right_model_wrong,
            "read_wrong_model_right": tally.read_wrong_model_right,
            "model_micro_bpb_spent_where_prompt_read_right":
                micro_bpb_from_q12(tally.model_bits_q12_prompt_right, tally.reply_bytes),
            "model_micro_bpb_spent_where_any_read_right":
                micro_bpb_from_q12(tally.model_bits_q12_read_right, tally.reply_bytes),
        },
        "swapped_prompt_control": {
            "own_first_prompt_present": tally.first_prompt_read,
            "own_first_prompt_right": tally.first_prompt_right,
            "own_first_prompt_right_ppm": ppm(tally.first_prompt_right, targets),
            "swapped_targets": tally.swapped_targets,
            "swapped_first_prompt_present": tally.swapped_first_prompt_read,
            "swapped_first_prompt_right": tally.swapped_first_prompt_right,
            "swapped_first_prompt_right_ppm":
                ppm(tally.swapped_first_prompt_right, tally.swapped_targets),
        },
        "bar": {
            "fixed_before_reading": true,
            "quantity": "prompt_right_model_wrong / reply_targets",
            "per_mille": LOOKBACK_COUNT_BAR_PER_MILLE,
            "measured_ppm": ppm(tally.prompt_right_model_wrong, targets),
            "verdict": if bar_met { "AT_OR_ABOVE_BAR" } else { "BELOW_BAR" },
        },
    });
    let text = serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?;
    println!("{text}");
    if let Some(p) = out_path {
        fs::write(&p, format!("{text}\n")).map_err(|e| format!("write {}: {e}", p.display()))?;
    }
    Ok(())
}

/// One arm of the first-answer comparison: the saved model's loss, and how much of it sits on
/// tokens the look-back names correctly.
#[derive(Clone, Copy, Default)]
struct LookbackE1Arm {
    bits_q12: u128,
    read_present: u64,
    read_right: u64,
    bits_q12_read_right: u128,
    prompt_read_present: u64,
    prompt_read_right: u64,
    bits_q12_prompt_read_right: u128,
}

impl LookbackE1Arm {
    fn merge(&mut self, o: &Self) {
        self.bits_q12 += o.bits_q12;
        self.read_present += o.read_present;
        self.read_right += o.read_right;
        self.bits_q12_read_right += o.bits_q12_read_right;
        self.prompt_read_present += o.prompt_read_present;
        self.prompt_read_right += o.prompt_read_right;
        self.bits_q12_prompt_read_right += o.bits_q12_prompt_read_right;
    }
}

#[derive(Clone, Copy, Default)]
struct LookbackE1Tally {
    targets: u64,
    bytes: u64,
    own: LookbackE1Arm,
    swapped: LookbackE1Arm,
}

/// Teacher-forces `prompt` then `answer` through the saved model and the look-back, scoring the
/// answer tokens up to and including the first end-of-reply token.
fn lookback_e1_arm(
    prepared: &ButterflyV4Prepared,
    prompt: &[u16],
    answer: &[u16],
    id_bytes: &[u8],
    eos_id: u16,
    arm: &mut LookbackE1Arm,
) -> Res<(u64, u64)> {
    let mut look = ConversationLookback::new();
    let mut session = prepared.new_session();
    let mut read = None;
    for &tok in prompt {
        read = look.observe(tok);
        prepared.step_greedy(tok, &mut session).map_err(|e| e.to_string())?;
    }
    let (mut targets, mut bytes) = (0u64, 0u64);
    for &target in answer {
        let mass = prepared
            .target_q48_mass(
                session.last_hidden_coarse_q15(),
                session.last_hidden_fine_q15(),
                target,
            )
            .map_err(|e| e.to_string())?;
        let bits = u128::from(bits_q12(mass).map_err(|e| e.to_string())?);
        targets += 1;
        bytes += u64::from(id_bytes[usize::from(target)]);
        arm.bits_q12 += bits;
        if let Some(r) = read {
            let right = r.token == target;
            arm.read_present += 1;
            arm.read_right += u64::from(right);
            if right {
                arm.bits_q12_read_right += bits;
            }
            if (r.source as usize) < prompt.len() {
                arm.prompt_read_present += 1;
                arm.prompt_read_right += u64::from(right);
                if right {
                    arm.bits_q12_prompt_read_right += bits;
                }
            }
        }
        if target == eos_id {
            break;
        }
        read = look.observe(target);
        prepared.step_greedy(target, &mut session).map_err(|e| e.to_string())?;
    }
    Ok((targets, bytes))
}

/// The look-back count on the exact tokens the trainer's true-over-shuffled score uses: the
/// first answer of `--recs` evenly picked dev-tune records, at most `--max-ans` tokens each,
/// once behind the record's own prompt and once behind the prompt of the record half the list
/// away. It reports what a copier that is never wrong where the read is right could gain.
fn cmd_lookback_e1(args: &[String]) -> Res<()> {
    let corpus_dir = PathBuf::from(flag_val(args, "--corpus-dir")?);
    let model_path = PathBuf::from(flag_val(args, "--model")?);
    let model_sha = opt_flag(args, "--model-sha256");
    let out_path = opt_flag(args, "--out").map(PathBuf::from);
    let count = |key: &str, default: usize| -> Res<usize> {
        match opt_flag(args, key) {
            Some(s) => s.parse().map_err(|_| format!("{key}: not a count: {s}")),
            None => Ok(default),
        }
    };
    let n_recs = count("--recs", 256)?;
    let max_ans = count("--max-ans", 256)?;
    let threads =
        count("--threads", std::thread::available_parallelism().map_or(1, |n| n.get()))?.max(1);

    let id_bytes = read_and_pin(
        &corpus_dir.join("id-bytes.u8"),
        Some(PIN_ID_BYTES_SHA256),
        "id-bytes.u8",
    )?;
    if id_bytes.len() != HIER_VOCAB {
        return Err(format!("id-bytes.u8 has {} entries, expected {HIER_VOCAB}", id_bytes.len()));
    }
    let recs = load_proto2_dev_records(&corpus_dir, "dev-tune", n_recs)?;
    if recs.len() < 2 {
        return Err("need at least two dev-tune records".to_owned());
    }
    let raw = read_and_pin(&model_path, model_sha.as_deref(), "model")?;
    let model_sha_got = sha256_hex(&raw);
    let model = ButterflyV4Model::from_bytes(&raw).map_err(|e| e.to_string())?;
    if model.cfg.vocab != HIER_VOCAB {
        return Err(format!("model vocab {} is not {HIER_VOCAB}", model.cfg.vocab));
    }
    let prepared = ButterflyV4Prepared::from_model(&model).map_err(|e| e.to_string())?;

    let t0 = Instant::now();
    let n = recs.len();
    let threads = threads.min(n);
    let (prepared_ref, recs_ref, id_bytes_ref) = (&prepared, &recs, &id_bytes);
    let parts: Vec<Res<LookbackE1Tally>> = std::thread::scope(|scope| {
        let handles: Vec<_> = (0..threads)
            .map(|w| {
                scope.spawn(move || {
                    let mut tally = LookbackE1Tally::default();
                    let mut i = w;
                    while i < n {
                        let r = &recs_ref[i];
                        let donor = &recs_ref[(i + n / 2) % n];
                        let ans_s = r.first_ans_start;
                        let ans_e = r.first_ans_end.min(ans_s + max_ans).min(r.tokens.len());
                        let answer = &r.tokens[ans_s..ans_e];
                        let (targets, bytes) = lookback_e1_arm(
                            prepared_ref,
                            &r.tokens[..ans_s],
                            answer,
                            id_bytes_ref,
                            EOS_ID,
                            &mut tally.own,
                        )?;
                        let swapped = lookback_e1_arm(
                            prepared_ref,
                            &donor.tokens[..donor.first_ans_start],
                            answer,
                            id_bytes_ref,
                            EOS_ID,
                            &mut tally.swapped,
                        )?;
                        if swapped != (targets, bytes) {
                            return Err("own and swapped arms scored different tokens".to_owned());
                        }
                        tally.targets += targets;
                        tally.bytes += bytes;
                        i += threads;
                    }
                    Ok(tally)
                })
            })
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().unwrap_or_else(|_| Err("count worker panicked".to_owned())))
            .collect()
    });
    let mut tally = LookbackE1Tally::default();
    for part in parts {
        let part = part?;
        tally.targets += part.targets;
        tally.bytes += part.bytes;
        tally.own.merge(&part.own);
        tally.swapped.merge(&part.swapped);
    }
    let secs = t0.elapsed().as_secs();

    let mbpb = |bits: u128| micro_bpb_from_q12(bits, tally.bytes) as i64;
    let arm_json = |a: &LookbackE1Arm| -> Value {
        json!({
            "micro_bpb": mbpb(a.bits_q12),
            "read_present": a.read_present,
            "read_right": a.read_right,
            "micro_bpb_spent_where_read_right": mbpb(a.bits_q12_read_right),
            "prompt_read_present": a.prompt_read_present,
            "prompt_read_right": a.prompt_read_right,
            "micro_bpb_spent_where_prompt_read_right": mbpb(a.bits_q12_prompt_read_right),
        })
    };
    let gap_now = mbpb(tally.swapped.bits_q12) - mbpb(tally.own.bits_q12);
    // A copier that pays nothing wherever the read is right, in both arms.
    let gap_copier_any = mbpb(tally.swapped.bits_q12 - tally.swapped.bits_q12_read_right)
        - mbpb(tally.own.bits_q12 - tally.own.bits_q12_read_right);
    // The same copier using only reads whose source is in the prompt.
    let gap_copier_prompt = mbpb(tally.swapped.bits_q12 - tally.swapped.bits_q12_prompt_read_right)
        - mbpb(tally.own.bits_q12 - tally.own.bits_q12_prompt_read_right);
    let report = json!({
        "schema": "uor-r4.butterfly-v4.lookback-e1/1",
        "split": "dev-tune",
        "model_sha256": model_sha_got,
        "records": n,
        "max_answer_tokens": max_ans,
        "targets": tally.targets,
        "bytes": tally.bytes,
        "seconds": secs,
        "own_prompt": arm_json(&tally.own),
        "swapped_prompt": arm_json(&tally.swapped),
        "true_over_shuffled_micro_bpb": {
            "saved_model_now": gap_now,
            "perfect_copier_any_read": gap_copier_any,
            "perfect_copier_prompt_reads_only": gap_copier_prompt,
        },
    });
    let text = serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?;
    println!("{text}");
    if let Some(p) = out_path {
        fs::write(&p, format!("{text}\n")).map_err(|e| format!("write {}: {e}", p.display()))?;
    }
    Ok(())
}

/// The reply to `prefix` through the trainer's own free-run function, written the way the chat
/// client writes `emitted` in its trace: the reply tokens, then the end token when the reply
/// ended by itself. A start token ends the reply and is its last entry in both.
fn reply_ids_emitted(
    prepared: &ButterflyV4Prepared,
    prefix: &[u16],
    cap: usize,
) -> Res<(Vec<u16>, bool)> {
    let (mut emitted, ended) = generate_unwrapped_cpu(prepared, prefix, EOS_ID, cap)?;
    if ended {
        emitted.push(EOS_ID);
    }
    Ok((emitted, ended))
}

/// One reply for the prefix a chat-client trace recorded, through `generate_unwrapped_cpu`
/// (the function the told-fact count is scored with), compared with the trace's `emitted`.
/// `--zero-lookback` sets the look-back table to zero in memory first; the comparison then
/// says whether the trained table reaches this reply.
fn cmd_reply_ids(args: &[String]) -> Res<()> {
    let model_path = PathBuf::from(flag_val(args, "--model")?);
    let model_sha = opt_flag(args, "--model-sha256");
    let trace_path = PathBuf::from(flag_val(args, "--trace")?);
    let out_path = opt_flag(args, "--out").map(PathBuf::from);
    let zero = has_flag(args, "--zero-lookback");

    let raw = read_and_pin(&model_path, model_sha.as_deref(), "model")?;
    let model_sha_got = sha256_hex(&raw);
    let mut model = ButterflyV4Model::from_bytes(&raw).map_err(|e| e.to_string())?;
    let has_table = model.has_lookback();
    if zero {
        if !has_table {
            return Err("--zero-lookback: this model has no look-back table".to_owned());
        }
        model.lookback_emb.fill(0);
    }
    let prepared = ButterflyV4Prepared::from_model(&model).map_err(|e| e.to_string())?;

    let trace_raw =
        fs::read(&trace_path).map_err(|e| format!("read {}: {e}", trace_path.display()))?;
    let trace: Value = serde_json::from_slice(&trace_raw).map_err(|e| format!("trace: {e}"))?;
    let ids = |key: &str| -> Res<Vec<u16>> {
        trace[key]
            .as_array()
            .ok_or_else(|| format!("trace has no `{key}` array"))?
            .iter()
            .map(|v| {
                v.as_u64()
                    .and_then(|n| u16::try_from(n).ok())
                    .ok_or_else(|| format!("trace `{key}` holds a value that is not a token id"))
            })
            .collect()
    };
    let prefix = ids("prefix")?;
    let trace_emitted = ids("emitted")?;
    if prefix.is_empty() {
        return Err("trace prefix is empty".to_owned());
    }
    let cap = trace["max_tokens"]
        .as_u64()
        .and_then(|n| usize::try_from(n).ok())
        .ok_or("trace has no `max_tokens`")?;
    if trace["checkpoint_sha256"].as_str() != Some(model_sha_got.as_str()) {
        return Err(format!(
            "the trace was made with another model file (trace {}, this file {model_sha_got})",
            trace["checkpoint_sha256"]
        ));
    }

    let (emitted, ended) = reply_ids_emitted(&prepared, &prefix, cap)?;
    let report = json!({
        "schema": "uor-r4.butterfly-v4.reply-ids/1",
        "model_sha256": model_sha_got,
        "lookback_table": has_table,
        "lookback_zeroed": zero,
        "cap": cap,
        "prefix_tokens": prefix.len(),
        "emitted": emitted,
        "ended_by_itself": ended,
        "trace_emitted": trace_emitted,
        "equal_to_trace": emitted == trace_emitted,
    });
    let text = serde_json::to_string(&report).map_err(|e| e.to_string())?;
    println!("{text}");
    if let Some(p) = out_path {
        fs::write(&p, format!("{text}\n")).map_err(|e| format!("write {}: {e}", p.display()))?;
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Host check for the look-back read (`claude-454` ORDER, plan step 4)
// ---------------------------------------------------------------------------

const TOY_KEY: [u16; 2] = [10, 11];
const TOY_VALUE_BASE: u16 = 100;
const TOY_FILLER_BASE: u16 = 300;
const TOY_FILLER_KINDS: u64 = 32;

/// A toy conversation: a start token, a two-token key, a value, `fillers` filler tokens, the
/// key again, then the value. Keys, values and fillers are disjoint token sets, so the only
/// earlier occurrence of the key is the one the value followed.
fn toy_conversation(counter: &mut u64, fillers: usize, values: u16) -> Vec<u16> {
    let mut draw = |n: u64| {
        *counter = counter.wrapping_add(1);
        splitmix64(*counter) % n
    };
    let value = TOY_VALUE_BASE + draw(u64::from(values)) as u16;
    let mut t = vec![0u16, TOY_KEY[0], TOY_KEY[1], value];
    for _ in 0..fillers {
        t.push(TOY_FILLER_BASE + draw(TOY_FILLER_KINDS) as u16);
    }
    t.extend([TOY_KEY[0], TOY_KEY[1], value]);
    t
}

/// Fresh toy conversations scored through the serving session: the prompt is every token but
/// the last, and the reply's first token is right when it is the value.
fn toy_score(
    model: &ButterflyV4Model,
    count: usize,
    fillers: usize,
    values: u16,
    seed: u64,
) -> Res<u64> {
    let prepared = ButterflyV4Prepared::from_model(model).map_err(|e| e.to_string())?;
    let mut counter = seed;
    let mut right = 0u64;
    for _ in 0..count {
        let toks = toy_conversation(&mut counter, fillers, values);
        let (value, prompt) = toks.split_last().ok_or("empty toy conversation")?;
        let mut session = prepared.new_session();
        let mut next = 0u16;
        for &t in prompt {
            next = prepared.step_greedy(t, &mut session).map_err(|e| e.to_string())?;
        }
        right += u64::from(next == *value);
    }
    Ok(right)
}

/// Train one tiny model on toy conversations on the CPU, supervising the value position only.
#[allow(clippy::too_many_arguments)]
fn toy_train(
    cfg: ButterflyV4Config,
    with_table: bool,
    steps: usize,
    batch: usize,
    lr_q8: i32,
    fillers: usize,
    values: u16,
    seed: u64,
) -> Res<(ButterflyV4Model, u64, u64)> {
    use uor_r4_native_vector::butterfly_rotor_v4::{ButterflyV4AdamState, ButterflyV4Grad};
    let mut model = ButterflyV4Model::new(cfg).map_err(|e| e.to_string())?;
    if with_table {
        model.enable_lookback().map_err(|e| e.to_string())?;
    }
    let mut adam = ButterflyV4AdamState::zeros_for(&model);
    let mut grad = ButterflyV4Grad::zeros_for(&model);
    let mut counter = seed;
    let (mut first_loss, mut last_loss) = (0u64, 0u64);
    for step in 0..steps {
        grad.zero_out();
        let (mut loss, mut supervised) = (0u64, 0u64);
        for _ in 0..batch {
            let toks = toy_conversation(&mut counter, fillers, values);
            let mut mask = vec![0u8; toks.len()];
            mask[toks.len() - 1] = 1;
            let (l, s) = model
                .accumulate_sequence_grad(&toks, &mask, &mut grad)
                .map_err(|e| e.to_string())?;
            loss += l;
            supervised += s;
        }
        if supervised != batch as u64 {
            return Err(format!(
                "the toy mask supervised {supervised} positions in a batch of {batch}, not one each"
            ));
        }
        model.apply_adamw_step(&grad, &mut adam, lr_q8, 20, 16, true, true, step as u64);
        if step == 0 {
            first_loss = loss;
        }
        last_loss = loss;
    }
    Ok((model, first_loss, last_loss))
}

/// Host check: two tiny models from one seed, one with the look-back table and one without,
/// trained on the same toy conversations and scored through the serving session. It tells a
/// wiring fault (the table arm cannot learn a task the read alone answers) from a model that
/// does not learn to use the read on real text. It claims nothing about real text.
fn cmd_host_check(args: &[String]) -> Res<()> {
    let count = |key: &str, default: usize| -> Res<usize> {
        match opt_flag(args, key) {
            Some(s) => s.parse().map_err(|_| format!("{key}: not a count: {s}")),
            None => Ok(default),
        }
    };
    let dim = count("--dim", 64)?;
    let layers = count("--layers", 2)?;
    let steps = count("--steps", 400)?;
    let batch = count("--batch", 16)?;
    let fillers = count("--fillers", 40)?;
    let values = u16::try_from(count("--values", 64)?).map_err(|_| "--values too large")?;
    let scored = count("--scored", 256)?;
    let lr_q8 = i32::try_from(count("--lr-q8", 8192)?).map_err(|_| "--lr-q8 too large")?;
    let seed = count("--seed", 20_261_130)? as u64;
    let out_path = opt_flag(args, "--out").map(PathBuf::from);
    if values == 0 || usize::from(values) > usize::from(TOY_FILLER_BASE - TOY_VALUE_BASE) {
        return Err("--values must be 1..=200".to_owned());
    }
    if scored == 0 || steps == 0 || batch == 0 {
        return Err("--scored, --steps and --batch must each be at least 1".to_owned());
    }
    let cfg = ButterflyV4Config {
        vocab: HIER_VOCAB,
        dim,
        layers,
        reglu_branches: 2,
        pkm_heads: 4,
        pkm_sub_keys: 4,
        loss_kind: LossKind::HuiBelkinRescaledSquare { pos_weight_k: 64 },
        seed,
    };
    let score_seed = seed ^ 0x5eed_5c0e;

    let t0 = Instant::now();
    let arm = |with_table: bool| -> Res<(ButterflyV4Model, Value)> {
        let (model, first, last) =
            toy_train(cfg, with_table, steps, batch, lr_q8, fillers, values, seed)?;
        let right = toy_score(&model, scored, fillers, values, score_seed)?;
        let row = json!({
            "lookback_table": with_table,
            "loss_first_step": first,
            "loss_last_step": last,
            "right": right,
            "scored": scored,
        });
        Ok((model, row))
    };
    let (_, without) = arm(false)?;
    let (mut with_model, with) = arm(true)?;
    let table_nonzero = with_model.lookback_emb.iter().filter(|&&v| v != 0).count();
    with_model.lookback_emb.fill(0);
    let zeroed_right = toy_score(&with_model, scored, fillers, values, score_seed)?;

    let with_right = with["right"].as_u64().unwrap_or(0);
    let without_right = without["right"].as_u64().unwrap_or(0);
    let n = scored as u64;
    // Fixed before reading: the table arm must get 9 in 10 right, and lose it with the table zeroed.
    let reading = if with_right * 10 < n * 9 {
        "TABLE_ARM_DID_NOT_LEARN"
    } else if zeroed_right * 2 >= n {
        "LEARNED_WITHOUT_THE_TABLE"
    } else {
        "READ_USED"
    };
    let report = json!({
        "schema": "uor-r4.butterfly-v4.lookback-host-check/1",
        "toy": {
            "key": TOY_KEY, "values": values, "fillers": fillers,
            "filler_kinds": TOY_FILLER_KINDS, "tokens": fillers + 7,
        },
        "config": {
            "dim": dim, "layers": layers, "reglu_branches": 2, "pkm_heads": 4, "pkm_sub_keys": 4,
            "steps": steps, "batch": batch, "lr_q8": lr_q8, "seed": seed,
        },
        "chance_right_of_scored": n / u64::from(values),
        "without_table": without,
        "with_table": with,
        "with_table_values_nonzero": table_nonzero,
        "with_table_then_zeroed_right": zeroed_right,
        "no_table_arm_right": without_right,
        "reading": reading,
        "seconds": t0.elapsed().as_secs(),
    });
    let text = serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?;
    println!("{text}");
    if let Some(p) = out_path {
        fs::write(&p, format!("{text}\n")).map_err(|e| format!("write {}: {e}", p.display()))?;
    }
    Ok(())
}

fn main() -> Res<()> {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        return Err("usage: butterfly-v4 <finite|train-int|bench-cpu|lookback-count|lookback-e1|reply-ids|host-check> ...".to_owned());
    }
    match args[1].as_str() {
        "bench-cpu" => cmd_bench_cpu(&args[2..]),
        "lookback-count" => cmd_lookback_count(&args[2..]),
        "lookback-e1" => cmd_lookback_e1(&args[2..]),
        "reply-ids" => cmd_reply_ids(&args[2..]),
        "host-check" => cmd_host_check(&args[2..]),
        #[cfg(feature = "cuda")]
        "finite" => cmd_finite(&args[2..]),
        #[cfg(feature = "cuda")]
        "train-int" => cmd_train_int(&args[2..]),
        #[cfg(not(feature = "cuda"))]
        "finite" | "train-int" => {
            Err("rebuild with --features cuda to run GPU commands".to_owned())
        }
        other => Err(format!("unknown subcommand `{other}`")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use uor_r4_native_vector::butterfly_rotor_v4::{ButterflyV4AdamState, ButterflyV4Grad};

    /// `TRAIN`: conversations of lengths 3, 4, 5, 4, ... from index 0; masks mark token `>= 100`.
    fn mix_fixture() -> (Vec<u16>, Vec<u8>) {
        let mut toks = Vec::new();
        let mut next = 100u16;
        for len in [3usize, 4, 5, 4, 6, 3, 5, 4, 4, 3] {
            toks.push(0);
            for _ in 1..len {
                toks.push(next);
                next += 1;
            }
        }
        let mask = toks.iter().map(|&t| u8::from(t >= 100)).collect();
        (toks, mask)
    }

    #[test]
    fn sft_mix_keeps_only_whole_train_conversations_then_the_slice() {
        let (train, train_mask) = mix_fixture();
        let mix: Vec<u16> = vec![0, 7, 8, 0, 9];
        let mix_mask: Vec<u8> = vec![0, 1, 1, 0, 1];
        // SFT span starts mid-conversation at 2 and is 20 tokens; 15 of them are TRAIN's share.
        let (toks, mask) = sft_span_with_mix(&train, &train_mask, 2, 20, &mix, &mix_mask).unwrap();
        let keep = toks.len() - mix.len();
        assert_eq!(&toks[keep..], mix.as_slice());
        assert_eq!(&mask[keep..], mix_mask.as_slice());
        assert_eq!(&toks[..keep], &train[2..2 + keep]);
        assert_eq!(&mask[..keep], &train_mask[2..2 + keep]);
        // The TRAIN share ends where a TRAIN conversation ends: the next TRAIN token is a start.
        assert_eq!(train[2 + keep], 0, "a TRAIN conversation was cut short");
        assert!(keep <= 15 && keep > 0);
        // Every complete conversation of the result is a whole one: build the plan and count.
        let plan = build_carry_streams(&toks, &mask, 0, toks.len(), 1, 2, false, 1).unwrap();
        let starts = plan.lanes_tok[0].iter().filter(|&&t| t == 0).count();
        let whole_train = train[2..2 + keep].iter().filter(|&&t| t == 0).count();
        assert_eq!(starts, whole_train + 2);
    }

    #[test]
    fn sft_mix_refuses_bad_slices() {
        let (train, train_mask) = mix_fixture();
        let ok_mix: Vec<u16> = vec![0, 7, 8];
        let ok_mask: Vec<u8> = vec![0, 1, 1];
        // Each refusal is matched on its own message, so a case cannot pass on another rule.
        let refused = |start: usize, sft: usize, mix: &[u16], mask: &[u8], why: &str| {
            let err = sft_span_with_mix(&train, &train_mask, start, sft, mix, mask).unwrap_err();
            assert!(err.contains(why), "expected `{why}`, got `{err}`");
        };
        // Does not start with BOS.
        refused(0, 20, &[7, 0, 8], &ok_mask, "must start with BOS");
        // Lengths differ.
        refused(0, 20, &ok_mix, &[0, 1], "lengths differ");
        // A mask value other than 0 or 1.
        refused(0, 20, &ok_mix, &[0, 2, 1], "other than 0 or 1");
        // More than half of the SFT span, and nothing else wrong: without the half rule this
        // span would be accepted (TRAIN share 0..7, two whole conversations).
        let big: Vec<u16> = vec![0, 7, 8, 0, 9, 7, 0, 8, 9, 0, 7];
        let big_mask: Vec<u8> = vec![0, 1, 1, 0, 1, 1, 0, 1, 1, 0, 1];
        refused(0, 20, &big, &big_mask, "more than half");
        // The TRAIN share runs past the end of TRAIN.
        refused(30, 20, &ok_mix, &ok_mask, "out of range");
        // The TRAIN share is empty: no start token between the span's start and the share's end.
        refused(4, 4, &[0, 7], &[0, 1], "no complete TRAIN conversation");
        // The TRAIN share is only the tail of one conversation: the span starts mid-conversation
        // at 1 and the one start token in range, at 3, is where the share ends.
        refused(1, 6, &ok_mix, &ok_mask, "no complete TRAIN conversation");
        // Accepted as given.
        assert!(sft_span_with_mix(&train, &train_mask, 0, 20, &ok_mix, &ok_mask).is_ok());
    }

    #[test]
    fn sft_mix_keeps_the_whole_share_when_it_ends_on_a_start_token() {
        let (train, train_mask) = mix_fixture();
        // TRAIN's share is 20 - 4 = 16 tokens and TRAIN holds a start token at 16: nothing is
        // cut back and the span is exactly the SFT budget.
        let mix: Vec<u16> = vec![0, 7, 0, 9];
        let mix_mask: Vec<u8> = vec![0, 1, 0, 1];
        assert_eq!(train[16], 0);
        let (toks, mask) = sft_span_with_mix(&train, &train_mask, 0, 20, &mix, &mix_mask).unwrap();
        assert_eq!(toks.len(), 20);
        assert_eq!(&toks[..16], &train[..16]);
        assert_eq!(&mask[..16], &train_mask[..16]);
        assert_eq!(&toks[16..], mix.as_slice());
    }

    #[test]
    fn vocab_table_perm_keeps_the_sorted_table_and_balances_the_other() {
        // A steep frequency curve: token `id` is seen about `1e9 / id` times; the start token never.
        let mut counts = [0u64; HIER_VOCAB];
        for (id, c) in counts.iter_mut().enumerate().skip(1) {
            *c = 1_000_000_000 / (id as u64) + (splitmix64(id as u64) % 7);
        }
        let total: u64 = counts.iter().sum();
        let cell_mass = |perm: &[u16]| {
            let mut seen = [false; HIER_VOCAB];
            let mut mass = [0u64; 64];
            for (tok, &slot) in perm.iter().enumerate() {
                assert!(!seen[usize::from(slot)], "slot {slot} used twice");
                seen[usize::from(slot)] = true;
                mass[usize::from(slot) / 64] += counts[tok];
            }
            mass
        };

        // `sorted` is the earlier table, unchanged: more than half of all mass sits in cell 0.
        let sorted = vocab_table_perm(VOCAB_TABLE_SORTED, &counts).unwrap();
        assert_eq!(sorted, build_frequency_sorted_vocab_perm(&counts).0);
        let sorted_mass = cell_mass(&sorted);
        assert!(sorted_mass[0] * 2 > total);

        // `balanced` is a different bijection: no cell holds more than the most frequent token
        // plus one even share, and no cell is left nearly empty.
        let balanced = vocab_table_perm(VOCAB_TABLE_BALANCED, &counts).unwrap();
        assert_ne!(balanced, sorted);
        let balanced_mass = cell_mass(&balanced);
        let heaviest = *balanced_mass.iter().max().unwrap();
        let lightest = *balanced_mass.iter().min().unwrap();
        assert!(heaviest <= counts[1] + total / 64);
        assert!(heaviest * 4 < sorted_mass[0]);
        assert!(lightest * 256 > total);

        // The model accepts both, and an unknown name is refused.
        let cfg = ButterflyV4Config {
            vocab: HIER_VOCAB,
            dim: 32,
            layers: 1,
            reglu_branches: 2,
            pkm_heads: 4,
            pkm_sub_keys: 4,
            loss_kind: LossKind::HuiBelkinRescaledSquare { pos_weight_k: 64 },
            seed: 7,
        };
        let mut model = ButterflyV4Model::new(cfg).unwrap();
        model.set_vocab_perm(sorted).unwrap();
        model.set_vocab_perm(balanced).unwrap();
        assert!(vocab_table_perm("other", &counts).is_err());
    }

    #[test]
    fn flat_v4_pack_unpack_and_slice_cursors_match_model_exactly() {
        let cfg = ButterflyV4Config {
            vocab: HIER_VOCAB,
            dim: 32,
            layers: 2,
            reglu_branches: 4,
            pkm_heads: 4,
            pkm_sub_keys: 4,
            loss_kind: LossKind::HuiBelkinRescaledSquare { pos_weight_k: 64 },
            seed: 42,
        };
        let model = ButterflyV4Model::new(cfg).unwrap();
        let adam = ButterflyV4AdamState::zeros(cfg);
        let flat = FlatV4AdamWBuffers::pack(&model, &adam);
        assert_eq!(flat.weights.len(), model.param_count());
        // Top: 4 + 3 + 3 = 10 slices; per layer: 4 + 8 + 2 + 6*reglu_branches + 3 = 17 + 6*reglu_branches
        assert_eq!(
            flat.slices.offsets.len(),
            10 + (17 + 6 * cfg.reglu_branches) * cfg.layers
        );
        // Verify no_wd flags: coarse_centroids (idx 2), shift_mix, gate_bias, pkm.key_a, pkm.key_b.
        assert!(flat.slices.no_wd[2]);
        assert!(!flat.slices.no_wd[0]);
        assert!(!flat.slices.no_wd[1]);

        let mut model2 = ButterflyV4Model::new(ButterflyV4Config { seed: 99, ..cfg }).unwrap();
        model2.cfg.seed = cfg.seed;
        let mut adam2 = ButterflyV4AdamState::zeros(cfg);
        flat.unpack_into(&mut model2, &mut adam2);
        assert_eq!(model2, model);

        let grad = ButterflyV4Grad::zeros(cfg);
        let gflat = FlatV4AdamWBuffers::pack_grad(&model, &grad);
        assert_eq!(gflat.len(), model.param_count());
    }

    #[test]
    fn flat_v4_lookback_table_is_the_last_slice_and_moves_nothing_before_it() {
        let cfg = ButterflyV4Config {
            vocab: HIER_VOCAB,
            dim: 32,
            layers: 2,
            reglu_branches: 2,
            pkm_heads: 4,
            pkm_sub_keys: 4,
            loss_kind: LossKind::HuiBelkinRescaledSquare { pos_weight_k: 64 },
            seed: 42,
        };
        let plain = ButterflyV4Model::new(cfg).unwrap();
        let plain_flat = FlatV4AdamWBuffers::pack(&plain, &ButterflyV4AdamState::zeros(cfg));

        let mut model = plain.clone();
        model.enable_lookback().unwrap();
        for (i, v) in model.lookback_emb.iter_mut().enumerate() {
            *v = (i % 251) as i16 - 125;
        }
        let table = model.lookback_emb.len();
        assert_eq!(table, 3 * HIER_VOCAB * cfg.dim);
        let adam = ButterflyV4AdamState::zeros_for(&model);
        let flat = FlatV4AdamWBuffers::pack(&model, &adam);
        assert_eq!(flat.weights.len(), model.param_count());
        assert_eq!(flat.weights.len(), plain_flat.weights.len() + table);
        // Every slice of the plain model keeps its offset, length, cursor and flags.
        let k = plain_flat.slices.offsets.len();
        assert_eq!(flat.slices.offsets.len(), k + 1);
        assert_eq!(&flat.slices.offsets[..k], &plain_flat.slices.offsets[..]);
        assert_eq!(&flat.slices.lens[..k], &plain_flat.slices.lens[..]);
        assert_eq!(&flat.slices.cursors[..k], &plain_flat.slices.cursors[..]);
        assert_eq!(&flat.weights[..plain_flat.weights.len()], &plain_flat.weights[..]);
        // The table is the one slice after them: sparse like the embeddings, decayed, not Q12.
        assert_eq!(flat.slices.offsets[k], plain_flat.weights.len() as u64);
        assert_eq!(flat.slices.lens[k], table as u64);
        assert_eq!(flat.slices.cursors[k], plain_flat.weights.len() as u64);
        assert!(flat.slices.is_sparse[k] && !flat.slices.is_q12[k] && !flat.slices.no_wd[k]);
        assert_eq!(&flat.weights[plain_flat.weights.len()..], &model.lookback_emb[..]);

        let mut model2 = plain.clone();
        model2.enable_lookback().unwrap();
        let mut adam2 = ButterflyV4AdamState::zeros_for(&model2);
        flat.unpack_into(&mut model2, &mut adam2);
        assert_eq!(model2, model);

        let mut grad = ButterflyV4Grad::zeros_for(&model);
        grad.g_lookback_emb[7] = -3;
        let gflat = FlatV4AdamWBuffers::pack_grad(&model, &grad);
        assert_eq!(gflat.len(), model.param_count());
        assert_eq!(gflat[plain_flat.weights.len() + 7], -3);
    }

    #[test]
    fn reply_ids_follow_the_chat_client_loop_and_the_toy_reads_its_value() {
        // The chat client's loop (`uor-chat-butterfly-v4.rs`, `reply` and `decode_greedy`),
        // written out again: `emitted` is the reply, then the token that ended it if one did.
        // This copy cannot see a later change in the client; check I8 compares against the
        // client's own traces on the saved files.
        let client = |prepared: &ButterflyV4Prepared, prefix: &[u16], cap: usize| -> Vec<u16> {
            let (&last, head) = prefix.split_last().unwrap();
            let mut s = prepared.new_session();
            for &id in head {
                prepared.step_greedy(id, &mut s).unwrap();
            }
            let mut next = prepared.step_greedy(last, &mut s).unwrap();
            let mut out = Vec::new();
            for _ in 0..cap {
                out.push(next);
                if next == EOS_ID || next == 0 {
                    return out;
                }
                next = prepared.step_greedy(next, &mut s).unwrap();
            }
            out
        };
        // Untrained models over a three-token vocabulary can only say 1 (end) or 2, so replies
        // that end by the end token after some content, and replies that reach the cap, turn up
        // within a few seeds with no training. The table is set non-zero so the reads are in
        // the loop.
        let (mut by_end, mut at_cap) = (0u32, 0u32);
        for seed in 0..64u64 {
            let cfg = ButterflyV4Config {
                vocab: 3,
                dim: 32,
                layers: 1,
                reglu_branches: 2,
                pkm_heads: 4,
                pkm_sub_keys: 4,
                loss_kind: LossKind::HuiBelkinRescaledSquare { pos_weight_k: 64 },
                seed,
            };
            let mut model = ButterflyV4Model::new(cfg).unwrap();
            model.enable_lookback().unwrap();
            for (i, v) in model.lookback_emb.iter_mut().enumerate() {
                *v = ((i * 37 + seed as usize * 101) % 2001) as i16 - 1000;
            }
            let prepared = ButterflyV4Prepared::from_model(&model).unwrap();
            for prefix in [&[0u16, 2][..], &[0, 2, 2], &[0, 2, 2, 2, 2]] {
                for cap in [1usize, 2, 5, 48] {
                    let (emitted, ended) = reply_ids_emitted(&prepared, prefix, cap).unwrap();
                    assert_eq!(emitted, client(&prepared, prefix, cap), "seed {seed} cap {cap}");
                    assert_eq!(ended, emitted.last() == Some(&EOS_ID));
                    assert!(emitted.len() <= cap + usize::from(ended));
                    match emitted.last() {
                        Some(&EOS_ID) if emitted.len() > 1 => by_end += 1,
                        Some(&2) if emitted.len() == cap => at_cap += 1,
                        _ => {}
                    }
                }
            }
        }
        assert!(
            by_end > 0 && at_cap > 0,
            "both ways of ending must be compared: end {by_end}, cap {at_cap}"
        );
        // The serving session never proposes the start token unless it is the only token
        // (`token_admissible` in `ButterflyV4Prepared::from_model`). So a start-token ending is
        // reachable only with a one-token vocabulary, where it is the whole reply.
        let one = ButterflyV4Model::new(ButterflyV4Config {
            vocab: 1,
            dim: 32,
            layers: 1,
            reglu_branches: 2,
            pkm_heads: 4,
            pkm_sub_keys: 4,
            loss_kind: LossKind::HuiBelkinRescaledSquare { pos_weight_k: 64 },
            seed: 3,
        })
        .unwrap();
        let one = ButterflyV4Prepared::from_model(&one).unwrap();
        for cap in [1usize, 2, 5] {
            assert_eq!(reply_ids_emitted(&one, &[0, 0], cap).unwrap(), (vec![0], false));
            assert_eq!(client(&one, &[0, 0], cap), vec![0]);
        }

        let mut counter = 5u64;
        // The toy's last read is the value, at matched length two, and nothing else reads it.
        let toks = toy_conversation(&mut counter, 40, 64);
        assert_eq!(toks.len(), 47);
        let value = toks[3];
        assert_eq!(toks[46], value);
        let mut look = ConversationLookback::new();
        let reads: Vec<_> = toks[..46].iter().map(|&t| look.observe(t)).collect();
        let last = reads[45].expect("the key occurred before");
        assert_eq!((last.token, last.order), (value, 2));
        assert!(reads[..45].iter().flatten().all(|r| r.token != value));
    }

    #[test]
    fn lane_rows_equal_the_rows_of_each_lane_alone() {
        let lanes: Vec<Vec<u16>> = (0..7u16)
            .map(|l| {
                let mut v = vec![0u16];
                v.extend((0..40u16).map(|i| 2 + (i * (l + 1)) % 4));
                v.push(0);
                v.extend((0..25u16).map(|i| 2 + (i + l) % 3));
                v
            })
            .collect();
        let rows = lookback_rows_for_lanes(&lanes);
        assert_eq!(rows.len(), lanes.len());
        for (lane, got) in lanes.iter().zip(&rows) {
            assert_eq!(got, &lookback_rows_for_stream(lane, HIER_VOCAB));
            assert_eq!(got.len(), lane.len());
        }
        assert!(rows.iter().flatten().any(|&r| r != u16::MAX));
    }

    #[test]
    fn carry_stream_scheduler_packs_dialogues_and_lr_schedule_exact() {
        // 12 complete dialogues of 10 tokens each = 120 tokens -> 4 lanes, seq_len=8.
        let mut toks = Vec::new();
        let mut mask = Vec::new();
        for d in 0..12u16 {
            toks.push(0);
            mask.push(0);
            for p in 1..10u16 {
                toks.push(10 + d * 10 + p);
                mask.push(u8::from(p >= 5));
            }
        }
        let plan = build_carry_streams(&toks, &mask, 0, toks.len(), 4, 8, false, 123).unwrap();
        assert_eq!(plan.total_dialogues, 12);
        assert_eq!(plan.lanes_tok.len(), 4);
        assert!(plan.steps >= 3);
        for lane in &plan.lanes_tok {
            assert_eq!(lane[0], 0);
        }

        assert_eq!(schedule_lr_q8_v4(false, 0, 2000, 8192), 512);
        assert_eq!(schedule_lr_q8_v4(false, 200, 2000, 8192), 8192);
        assert_eq!(schedule_lr_q8_v4(false, 2000, 2000, 8192), 512);
        assert_eq!(schedule_lr_q8_v4(true, 0, 500, 8192), 2048);
        assert_eq!(schedule_lr_q8_v4(true, 500, 500, 8192), 256);
    }

    #[test]
    fn strict_e4_and_bar_a_pin_exact() {
        assert!(!strict_e4_terminal_match("19", "19", false));
        assert!(strict_e4_terminal_match("The answer is 19.", "19", true));
        assert_eq!(
            bar_a_stream_micro_bpb(49_152u128 * 196_608u128, 196_608),
            4_229_183
        );
    }
}
