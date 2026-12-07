//! `ternary-serve`: run a `UORTRN01` integer model.
//!
//! `ternary-serve logits MODEL IDS.u32 OUT.i64` writes the Q16 scores after every token of a
//! little-endian u32 id file. `ternary-serve decode MODEL CAP greedy|norep3 ID ID ...` prints the new
//! ids after the given prefix ids.

use std::io::Write;
use uor_r4_ternary_serve::{decode, decode_with, Model, THREADS};

fn main() -> Result<(), String> {
    let a: Vec<String> = std::env::args().collect();
    let usage = "usage: ternary-serve logits MODEL IDS.u32 OUT.i64 | decode MODEL CAP greedy|norep3 ID...";
    // TERNARY_SERVE_THREADS=N: split each ternary layer's rows over N threads (same integers).
    if let Some(n) = std::env::var("TERNARY_SERVE_THREADS").ok().and_then(|v| v.parse::<usize>().ok()) {
        THREADS.store(n, std::sync::atomic::Ordering::Relaxed);
    }
    let model = |p: &String| Model::from_bytes(&std::fs::read(p).map_err(|e| format!("{p}: {e}"))?);
    match a.get(1).map(String::as_str) {
        Some("logits") if a.len() == 5 => {
            let m = model(&a[2])?;
            let ids = std::fs::read(&a[3]).map_err(|e| format!("{}: {e}", a[3]))?;
            let mut out = std::io::BufWriter::new(std::fs::File::create(&a[4]).map_err(|e| format!("{}: {e}", a[4]))?);
            if ids.len() % 4 != 0 {
                return Err(format!("{}: length is not a multiple of 4", a[3]));
            }
            let (mut st, mut z) = (m.new_state(), vec![0i64; m.vocab]);
            for c in ids.chunks_exact(4) {
                m.step(u32::from_le_bytes([c[0], c[1], c[2], c[3]]), &mut st, &mut z)?;
                for v in &z {
                    out.write_all(&v.to_le_bytes()).map_err(|e| e.to_string())?;
                }
            }
            if let Ok(dp) = std::env::var("UOR_DUMP") {
                // Debug: residual stream after the mixer+read (tag layer*10+1) and after the block (layer*10+2), token-major:
                // u32 tag, then d i64 values (Q16), repeated.
                let mut f = std::io::BufWriter::new(std::fs::File::create(&dp).map_err(|e| format!("{dp}: {e}"))?);
                uor_r4_ternary_serve::DUMP.with(|dd| -> Result<(), String> {
                    for (tag, v) in dd.borrow().iter() {
                        f.write_all(&(*tag as u32).to_le_bytes()).map_err(|e| e.to_string())?;
                        for x in v {
                            f.write_all(&x.to_le_bytes()).map_err(|e| e.to_string())?;
                        }
                    }
                    Ok(())
                })?;
                f.flush().map_err(|e| e.to_string())?;
            }
            out.flush().map_err(|e| e.to_string())
        }
        Some("decode") if a.len() >= 6 => {
            let m = model(&a[2])?;
            let cap: usize = a[3].parse().map_err(|_| "CAP is not a number")?;
            let norep3 = match a[4].as_str() {
                "greedy" => false,
                "norep3" => true,
                _ => return Err(usage.to_owned()),
            };
            let prefix: Vec<u32> = a[5..].iter().map(|s| s.parse().map_err(|_| format!("{s} is not an id"))).collect::<Result<_, _>>()?;
            let t0 = std::time::Instant::now();
            // TERNARY_SERVE_EOS=N: a vocabulary whose end token is N and that has no BOS id to skip.
            let (ids, stop) = match std::env::var("TERNARY_SERVE_EOS").ok().map(|v| v.parse::<u32>()) {
                None => decode(&m, &prefix, cap, norep3)?,
                Some(Ok(eos)) => decode_with(&m, &prefix, cap, norep3, eos, None)?,
                Some(Err(_)) => return Err("TERNARY_SERVE_EOS is not an id".to_owned()),
            };
            let ms = t0.elapsed().as_millis().max(1);
            // The time covers the prefix as well as the new tokens, so the rate counts both.
            println!("STOP: {stop}; NEW TOKENS: {}; PREFIX TOKENS: {}; MS: {ms}; TOKENS_PER_S: {}", ids.len(), prefix.len(), (prefix.len() + ids.len()) as u128 * 1000 / ms);
            println!("NEW IDS: {ids:?}");
            Ok(())
        }
        _ => Err(usage.to_owned()),
    }
}
