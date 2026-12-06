//! claude509-census CLI. See `--help`.
#![forbid(unsafe_code)]
use claude509_census as c;
use std::process::ExitCode;

const HELP: &str = "claude509-census (claude-509 session-row census; integer only)

USAGE
  claude509-census unigram   <stream.u16> <out.u64>
  claude509-census fit-theta <a3-train-dir> <unigram.u64> <frozen.json>
  claude509-census fit-theta-q <a3-train-dir> <unigram.u64> <frozen.json>   (claude-510: anchors only from events inside the question)
  claude509-census diag      <a3-train-dir> <unigram.u64> <out.json>       (claude-510: why R1 misses at theta 0; fit set only)
  claude509-census rows      <extract-dir> <unigram.u64> <frozen.json> <out.json>
  claude509-census told      <conversations.jsonl> <unigram.u64> <frozen.json> <out.json>
  claude509-census base      <stream.u16> <out.json>
  claude509-census decide    <val-rows.json> <a3j-rows.json>

FORMATS
  stream.u16           token ids as little-endian u16, no header; id 0 is BOS (look-back resets on it).
  unigram.u64          exactly 4,096 little-endian u64 counts, entry i = count of token id i.
  extract-dir          a claude-501/extract2 output dir: rows.jsonl (fields id, kind real|nosrc, ids,
                       qm, facts[name_pos,name_len,value_step,value_tok], asked_fact) and manifest.json
                       (dot_id). frames.i32le is not read. T = last position of ids.
  conversations.jsonl  one conversation per line: {\"ids\":[u16,..], \"reply_spans\":[[s,e),..],
                       \"user_spans\":[[s,e),..]}; spans are half-open token ranges into ids.
  frozen.json          written once by fit-theta; never overwritten. No output file is overwritten.

CONSTANTS  K=4 anchors, W=8 candidates per anchor, runs 1..=8, surprisal 2^20-scaled -log2,
           θ grid 4,6,..,40 bits, θ rule recall >= 98% on A3 TRAIN real items.
decide prints CLEARS, FAILS or PARTIAL (ORDER decision rule) as its last line.
";

fn run(a: &[String]) -> Result<(), String> {
    let s: Vec<&str> = a.iter().map(String::as_str).collect();
    match s.as_slice() {
        ["unigram", stream, out] => {
            let b = c::read_file(stream)?;
            let counts = c::unigram_counts(&c::read_u16_stream(&b, stream)?)?;
            c::write_new(out, &c::unigram_bytes(&counts))?;
            println!("unigram: {} tokens, sha256 {}", b.len() / 2, c::sha256_hex(&c::unigram_bytes(&counts)));
            Ok(())
        }
        ["fit-theta", dir, uni, out] => {
            let (v, ok) = c::fit_theta(dir, uni, out)?;
            if !ok {
                return Err(format!("no θ on the grid reaches 98% anchor recall; {out} records the grid with theta null"));
            }
            println!("theta = {} ({} bits); written to {out}", v["theta"], v["constants"]["theta_bits"]);
            Ok(())
        }
        ["fit-theta-q", dir, uni, out] => {
            let (v, ok) = c::fit_theta_src(dir, uni, out, true)?;
            if !ok {
                return Err(format!("no θ on the grid reaches 98% anchor recall (question-only anchors); {out} records the grid with theta null"));
            }
            println!("theta = {} ({} bits), anchor_source question; written to {out}", v["theta"], v["constants"]["theta_bits"]);
            Ok(())
        }
        ["diag", dir, uni, out] => c::diag(dir, uni, out).map(|_| println!("written {out}")),
        ["rows", dir, uni, fz, out] => c::rows(dir, uni, fz, out).map(|_| println!("written {out}")),
        ["told", conv, uni, fz, out] => c::told(conv, uni, fz, out).map(|_| println!("written {out}")),
        ["base", stream, out] => c::base(stream, out).map(|_| println!("written {out}")),
        ["decide", val, a3j] => {
            let (verdict, lines) = c::decide(val, a3j)?;
            for l in lines {
                println!("{l}");
            }
            println!("{}", match verdict { c::Verdict::Clears => "CLEARS", c::Verdict::Fails => "FAILS", c::Verdict::Partial => "PARTIAL" });
            Ok(())
        }
        _ => Err(format!("unrecognised arguments\n\n{HELP}")),
    }
}

fn main() -> ExitCode {
    let a: Vec<String> = std::env::args().skip(1).collect();
    if a.is_empty() || a[0] == "--help" || a[0] == "-h" {
        print!("{HELP}");
        return if a.is_empty() { ExitCode::from(2) } else { ExitCode::SUCCESS };
    }
    match run(&a) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(2)
        }
    }
}
