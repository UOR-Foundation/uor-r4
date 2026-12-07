//! `ternary-serve`: run a `UORTRN01` integer model.
//!
//! `ternary-serve logits MODEL IDS.u32 OUT.i64` writes the Q16 scores after every token of a
//! little-endian u32 id file. `ternary-serve decode MODEL CAP greedy|norep3 ID ID ...` prints the new
//! ids after the given prefix ids.

use std::io::Write;
use uor_r4_ternary_serve::{decode, Model};

fn main() -> Result<(), String> {
    let a: Vec<String> = std::env::args().collect();
    let usage = "usage: ternary-serve logits MODEL IDS.u32 OUT.i64 | decode MODEL CAP greedy|norep3 ID...";
    let model = |p: &String| Model::from_bytes(&std::fs::read(p).map_err(|e| format!("{p}: {e}"))?);
    match a.get(1).map(String::as_str) {
        Some("logits") if a.len() == 5 => {
            let m = model(&a[2])?;
            let ids = std::fs::read(&a[3]).map_err(|e| format!("{}: {e}", a[3]))?;
            let mut out = std::io::BufWriter::new(std::fs::File::create(&a[4]).map_err(|e| format!("{}: {e}", a[4]))?);
            let (mut st, mut z) = (m.new_state(), vec![0i64; m.vocab]);
            for c in ids.chunks_exact(4) {
                m.step(u32::from_le_bytes([c[0], c[1], c[2], c[3]]), &mut st, &mut z)?;
                for v in &z {
                    out.write_all(&v.to_le_bytes()).map_err(|e| e.to_string())?;
                }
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
            let (ids, stop) = decode(&m, &prefix, cap, norep3)?;
            let ms = t0.elapsed().as_millis().max(1);
            println!("STOP: {stop}; NEW TOKENS: {}; MS: {ms}; TOKENS_PER_S: {}", ids.len(), (prefix.len() + ids.len()) as u128 * 1000 / ms);
            println!("NEW IDS: {ids:?}");
            Ok(())
        }
        _ => Err(usage.to_owned()),
    }
}
