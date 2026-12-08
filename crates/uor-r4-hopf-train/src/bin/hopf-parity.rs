//! Parity gates against the Python reference dumps (docs/labs/hopf-moe-rust-trainer/parity_ref.py).
//! Exit status 0 = gate passed, 1 = gate failed, 2 = usage or input error.
//!
//!   hopf-parity g3 --dir DIR --preset NAME --vocab N --model-id ID --tokenizer tokenizer.json

use std::path::PathBuf;
use std::process::ExitCode;

use uor_r4_hopf_train::config::{read_npz, Cfg};
use uor_r4_hopf_train::export;

fn arg(args: &[String], name: &str) -> Option<String> {
    args.iter().position(|a| a == name).and_then(|i| args.get(i + 1).cloned())
}

fn need(args: &[String], name: &str) -> String {
    arg(args, name).unwrap_or_else(|| {
        eprintln!("missing {name}");
        std::process::exit(2)
    })
}

fn g3(args: &[String]) -> ExitCode {
    let dir = PathBuf::from(need(args, "--dir"));
    let vocab: usize = need(args, "--vocab").parse().expect("--vocab");
    let preset = need(args, "--preset");
    let cfg = Cfg::preset(&preset, vocab).unwrap_or_else(|| {
        eprintln!("unknown preset {preset}");
        std::process::exit(2)
    });
    let tok: serde_json::Value =
        serde_json::from_slice(&std::fs::read(need(args, "--tokenizer")).expect("read tokenizer")).expect("parse tokenizer");
    let weights = read_npz(&dir.join("init.npz")).expect("read init.npz");
    let want = std::fs::read(dir.join("g3.uor-r4.bin")).expect("read g3.uor-r4.bin");
    let got = export::export_bytes(&cfg, &weights, &tok, &need(args, "--model-id"));
    if let Some(out) = arg(args, "--write") {
        std::fs::write(out, &got).expect("write");
    }
    if got == want {
        println!("G3 PASS: {} bytes identical ({})", got.len(), dir.display());
        return ExitCode::SUCCESS;
    }
    let first = got.iter().zip(&want).position(|(a, b)| a != b).unwrap_or(got.len().min(want.len()));
    let lo = first.saturating_sub(60);
    let show = |v: &[u8]| String::from_utf8_lossy(&v[lo.min(v.len())..(first + 60).min(v.len())]).into_owned();
    println!("G3 FAIL: rust {} bytes, python {} bytes, first difference at byte {first}", got.len(), want.len());
    println!("  rust:   {}", show(&got));
    println!("  python: {}", show(&want));
    ExitCode::from(1)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("g3") => g3(&args),
        _ => {
            eprintln!("usage: hopf-parity g3 --dir DIR --preset NAME --vocab N --model-id ID --tokenizer PATH");
            ExitCode::from(2)
        }
    }
}
