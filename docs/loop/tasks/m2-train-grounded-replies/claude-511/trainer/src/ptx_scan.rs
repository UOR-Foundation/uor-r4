//! O6 (claude-485 SHEET): antigravity-7's Gate-1 PTX/SASS audit (`antigravity-7/dispatch.sh:78-136`)
//! ported to Rust, with the SHEET's widened move-alias exemption `\bHFMA2(\.MMA)?\s+R\d+,\s*-RZ,\s*RZ,`.
//!
//! Every pattern in the audit is an alternation of whole word runs, so each is matched here on the
//! line's maximal `[A-Za-z0-9_]` runs instead of a regex engine:
//! - PTX float `\.(f16|…|ftz)\b`: a run preceded by `.` that equals one of the names.
//! - PTX divide `\b(div|rem)\.(u|s|b)(16|32|64)\b`: a run `div`/`rem`, then `.`, then a run in that set.
//! - PTX MMA `\b(mma|wmma|wgmma|tcgen05\.mma)\b`: a run equal to `mma`, `wmma` or `wgmma`
//!   (`tcgen05.mma` contains the run `mma`).
//! - SASS float and MMA `\b(?:OPS)[A-Z0-9_]*\b`: a run that starts with one of the opcodes and
//!   continues only with `[A-Z0-9_]`.

use serde_json::{json, Value};
use std::fs;

const PTX_FLOAT: &[&str] = &[
    "f16", "f16x2", "bf16", "bf16x2", "f32", "f64", "tf32", "e4m3", "e5m2", "e4m3x2", "e5m2x2",
    "approx", "ftz",
];
const PTX_DIV_TYPES: &[&str] = &[
    "u16", "u32", "u64", "s16", "s32", "s64", "b16", "b32", "b64",
];
const PTX_MMA: &[&str] = &["mma", "wmma", "wgmma"];
const SASS_FLOAT: &[&str] = &[
    "FADD", "FMUL", "FFMA", "FMA", "FSET", "FSETP", "FSEL", "FCHK", "FMNMX", "FRND", "FCMP",
    "FSWZADD", "F2I", "I2F", "F2F", "F2FP", "UF2FP", "DADD", "DMUL", "DFMA", "DSET", "DSETP",
    "DMNMX", "DCHK", "DMOV", "HADD", "HMUL", "HFMA", "HSET", "HSETP", "HMNMX", "HADD2", "HMUL2",
    "HFMA2", "HSET2", "HSETP2", "HMNMX2", "MUFU", "RRO",
];
const SASS_MMA: &[&str] = &[
    "HMMA", "IMMA", "BMMA", "DMMA", "QMMA", "GMMA", "WMMA", "UTCMMA",
];
pub const REQUIRED_KERNELS: &[&str] = &[
    "bfy_v4_batch_fwd_bwd_kernel",
    "bfy_v4_adamw_update_kernel",
    "bfy_v4_eval_records_kernel",
];
const SMEM_CAP: u64 = 49_152;

fn is_word(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// Maximal word runs of a line: (start byte, run).
fn runs(line: &str) -> Vec<(usize, &str)> {
    let b = line.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        if is_word(b[i]) {
            let s = i;
            while i < b.len() && is_word(b[i]) {
                i += 1;
            }
            out.push((s, &line[s..i]));
        } else {
            i += 1;
        }
    }
    out
}

/// antigravity-7's `ptx_code_lines`: drop `//` comments, blank lines and file/debug directives.
pub fn ptx_code_lines(text: &str) -> Vec<&str> {
    const SKIP: &[&str] = &[
        ".file",
        ".loc",
        ".section",
        ".version",
        ".target",
        ".address_size",
    ];
    text.lines()
        .map(|raw| raw.split("//").next().unwrap_or("").trim())
        .filter(|l| !l.is_empty() && !SKIP.iter().any(|p| l.starts_with(p)))
        .collect()
}

pub fn ptx_float(line: &str) -> bool {
    let b = line.as_bytes();
    runs(line)
        .iter()
        .any(|&(s, r)| s > 0 && b[s - 1] == b'.' && PTX_FLOAT.contains(&r))
}

pub fn ptx_div(line: &str) -> bool {
    let b = line.as_bytes();
    let rs = runs(line);
    rs.windows(2).any(|w| {
        let (s0, r0) = w[0];
        let (s1, r1) = w[1];
        (r0 == "div" || r0 == "rem")
            && s0 + r0.len() < b.len()
            && b[s0 + r0.len()] == b'.'
            && s1 == s0 + r0.len() + 1
            && PTX_DIV_TYPES.contains(&r1)
    })
}

pub fn ptx_mma(line: &str) -> bool {
    runs(line).iter().any(|&(_, r)| PTX_MMA.contains(&r))
}

fn sass_op_run(line: &str, ops: &[&str]) -> bool {
    runs(line).iter().any(|&(_, r)| {
        ops.iter().any(|op| {
            r.starts_with(op)
                && r[op.len()..]
                    .bytes()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == b'_')
        })
    })
}

pub fn sass_float(line: &str) -> bool {
    sass_op_run(line, SASS_FLOAT)
}

pub fn sass_mma(line: &str) -> bool {
    sass_op_run(line, SASS_MMA)
}

/// `\bHFMA2(\.MMA)?\s+R\d+,\s*-RZ,\s*RZ,`: a register zeroing move printed as `HFMA2`.
pub fn sass_mov_alias(line: &str) -> bool {
    let b = line.as_bytes();
    let mut from = 0;
    while let Some(off) = line[from..].find("HFMA2") {
        let s = from + off;
        from = s + 1;
        if s > 0 && is_word(b[s - 1]) {
            continue;
        }
        let mut i = s + 5;
        if line[i..].starts_with(".MMA") {
            i += 4;
        }
        let ws = i;
        while i < b.len() && b[i].is_ascii_whitespace() {
            i += 1;
        }
        if i == ws || i >= b.len() || b[i] != b'R' {
            continue;
        }
        i += 1;
        let ds = i;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        if i == ds || i >= b.len() || b[i] != b',' {
            continue;
        }
        i += 1;
        while i < b.len() && b[i].is_ascii_whitespace() {
            i += 1;
        }
        if !line[i..].starts_with("-RZ,") {
            continue;
        }
        i += 4;
        while i < b.len() && b[i].is_ascii_whitespace() {
            i += 1;
        }
        if line[i..].starts_with("RZ,") {
            return true;
        }
    }
    false
}

fn has_entry(ptx: &str, k: &str) -> bool {
    ptx.lines().any(|l| {
        let t = l.trim_start();
        t.find(".entry").is_some_and(|p| {
            let rest = &t[p + 6..];
            let rest_t = rest.trim_start();
            rest.len() != rest_t.len()
                && rest_t.starts_with(k)
                && !rest_t.as_bytes().get(k.len()).copied().is_some_and(is_word)
        })
    })
}

fn has_function(sass: &str, k: &str) -> bool {
    sass.lines().any(|l| {
        l.find("Function").is_some_and(|p| {
            let rest = l[p + 8..].trim_start();
            rest.strip_prefix(':').is_some_and(|r| {
                let r = r.trim_start();
                r.starts_with(k) && !r.as_bytes().get(k.len()).copied().is_some_and(is_word)
            })
        })
    })
}

/// Per-kernel static shared memory from `cuobjdump --dump-resource-usage`.
fn smem_by_kernel(res: &str, required: &[&str]) -> Vec<(String, u64)> {
    let mut out: Vec<(String, u64)> = Vec::new();
    let mut cur: Option<String> = None;
    for line in res.lines() {
        if let Some(p) = line.find("Function ") {
            let rest = line[p + 9..].trim_start();
            if let Some(c) = rest.find(':') {
                let name = &rest[..c];
                if !name.is_empty() && !name.contains(char::is_whitespace) {
                    cur = Some(name.to_owned());
                }
            }
        }
        if let Some(p) = line.find("SHARED:") {
            let digits: String = line[p + 7..]
                .chars()
                .take_while(|c| c.is_ascii_digit())
                .collect();
            if let (Some(name), Ok(v)) = (&cur, digits.parse::<u64>()) {
                if required.contains(&name.as_str()) {
                    out.retain(|(n, _)| n != name);
                    out.push((name.clone(), v));
                }
            }
        }
    }
    out
}

pub struct Scan {
    pub report: Value,
    pub pass: bool,
}

pub fn scan(ptx: &str, sass: &str, res: &str, required: &[&str]) -> Scan {
    let code = ptx_code_lines(ptx);
    let pf: Vec<&str> = code.iter().copied().filter(|l| ptx_float(l)).collect();
    let pd: Vec<&str> = code.iter().copied().filter(|l| ptx_div(l)).collect();
    let pm: Vec<&str> = code.iter().copied().filter(|l| ptx_mma(l)).collect();
    let (mut aliases, mut sf, mut sm) = (0usize, Vec::new(), Vec::new());
    for l in sass.lines() {
        if sass_mma(l) {
            sm.push(l.trim());
        }
        if sass_float(l) {
            if sass_mov_alias(l) {
                aliases += 1;
            } else {
                sf.push(l.trim());
            }
        }
    }
    let miss_ptx: Vec<&str> = required
        .iter()
        .copied()
        .filter(|k| !has_entry(ptx, k))
        .collect();
    let miss_sass: Vec<&str> = required
        .iter()
        .copied()
        .filter(|k| !has_function(sass, k))
        .collect();
    let smem = smem_by_kernel(res, required);
    let smem_ok = smem.len() == required.len() && smem.iter().all(|(_, v)| *v <= SMEM_CAP);
    let pass = miss_ptx.is_empty()
        && miss_sass.is_empty()
        && pf.is_empty()
        && pd.is_empty()
        && pm.is_empty()
        && sf.is_empty()
        && sm.is_empty()
        && smem_ok;
    let sample = |v: &[&str]| v.iter().take(10).map(|s| s.to_string()).collect::<Vec<_>>();
    let report = json!({
        "required_kernels": required,
        "missing_ptx_kernels": miss_ptx,
        "missing_sass_kernels": miss_sass,
        "ptx_code_lines": code.len(),
        "sass_lines": sass.lines().count(),
        "ptx_float_hits": pf.len(),
        "ptx_div_hits": pd.len(),
        "ptx_mma_hits": pm.len(),
        "sass_float_hits": sf.len(),
        "sass_mma_hits": sm.len(),
        "sass_hfma2_mov_aliases_exempted": aliases,
        "static_smem_bytes": smem.iter().map(|(n, v)| (n.clone(), json!(v))).collect::<serde_json::Map<_, _>>(),
        "static_smem_le_48kb": smem_ok,
        "samples": {
            "ptx_float": sample(&pf), "ptx_div": sample(&pd), "ptx_mma": sample(&pm),
            "sass_float": sample(&sf), "sass_mma": sample(&sm),
        },
        "pass": pass,
    });
    Scan { report, pass }
}

fn flag(args: &[String], name: &str) -> Result<String, String> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1).cloned())
        .ok_or_else(|| format!("missing {name}"))
}

/// `ptx-scan --ptx P --sass S --res R --out J [--kernels a,b,c]`. Exits with an error when the scan fails.
pub fn cmd_ptx_scan(args: &[String]) -> Result<(), String> {
    let read = |n: &str| -> Result<String, String> {
        let p = flag(args, n)?;
        fs::read_to_string(&p).map_err(|e| format!("{p}: {e}"))
    };
    let (ptx, sass, res) = (read("--ptx")?, read("--sass")?, read("--res")?);
    let kernels_owned: Vec<String> = match flag(args, "--kernels") {
        Ok(k) => k.split(',').map(str::to_owned).collect(),
        Err(_) => REQUIRED_KERNELS.iter().map(|s| s.to_string()).collect(),
    };
    let kernels: Vec<&str> = kernels_owned.iter().map(String::as_str).collect();
    let s = scan(&ptx, &sass, &res, &kernels);
    let text = serde_json::to_string_pretty(&s.report).map_err(|e| e.to_string())? + "\n";
    fs::write(flag(args, "--out")?, &text).map_err(|e| e.to_string())?;
    print!("{text}");
    if s.pass {
        Ok(())
    } else {
        Err("O6 PTX/SASS scan FAILED".to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patterns_match_the_audit_regexes() {
        assert!(ptx_float("add.f32 %f1, %f2, %f3;"));
        assert!(ptx_float("cvt.rn.f16x2.f32 %r1, %f1, %f2;"));
        assert!(!ptx_float("add.s32 %r1, %r2, %r3;"));
        assert!(!ptx_float("ld.param.u64 %rd1, [f32_param];"));
        assert!(ptx_div("div.u64 %rd1, %rd2, %rd3;"));
        assert!(ptx_div("rem.s32 %r1, %r2, %r3;"));
        assert!(!ptx_div("div.rn.f32 %f1, %f2, %f3;"));
        assert!(!ptx_div("mul.lo.u64 %rd1, %rd2, %rd3;"));
        assert!(ptx_mma(
            "mma.sync.aligned.m16n8k16.row.col.f32.f16.f16.f32 {..};"
        ));
        assert!(ptx_mma("tcgen05.mma.cta_group::1 ..."));
        assert!(!ptx_mma("mad.lo.s32 %r1, %r2, %r3, %r4;"));
        assert!(sass_float(
            "        /*0100*/                   FFMA R2, R2, R3, RZ ;"
        ));
        assert!(sass_float(
            "        /*0100*/                   MUFU.RCP R2, R2 ;"
        ));
        assert!(!sass_float(
            "        /*0100*/                   IMAD.MOV.U32 R2, RZ, RZ, R3 ;"
        ));
        assert!(sass_mma(
            "        /*0100*/                   HMMA.16816.F32 R4, R8, R12, R4 ;"
        ));
        assert!(!sass_mma(
            "        /*0100*/                   IMAD.WIDE R2, R3, 0x4, R4 ;"
        ));
        assert!(sass_mov_alias(
            "        /*0080*/                   HFMA2.MMA R5, -RZ, RZ, 0, 0 ;"
        ));
        assert!(sass_mov_alias(
            "        /*0080*/                   HFMA2 R5, -RZ, RZ, 1.875, 0 ;"
        ));
        assert!(!sass_mov_alias(
            "        /*0080*/                   HFMA2 R5, R2, RZ, 0, 0 ;"
        ));
        assert_eq!(
            ptx_code_lines("// c\n.version 8.5\n  add.f32 %f1; // x\n\n.loc 1 2 3\n").len(),
            1
        );
    }

    #[test]
    fn a_float_kernel_fails_and_an_integer_kernel_passes() {
        let ptx = ".visible .entry k(\n.param .u64 k_param_0\n)\n{\nadd.s32 %r1, %r2, %r3;\n}\n";
        let sass = "\tFunction : k\n        /*0000*/                   IADD3 R1, R2, R3, RZ ;\n";
        let res = "Resource usage:\n Function k:\n  REG:8 STACK:0 SHARED:1024 LOCAL:0\n";
        assert!(scan(ptx, sass, res, &["k"]).pass);
        let fptx = ptx.replace("add.s32 %r1, %r2, %r3;", "fma.rn.f32 %f1, %f2, %f3, %f4;");
        let fsass = sass.replace("IADD3 R1, R2, R3, RZ", "FFMA R1, R2, R3, R4");
        let s = scan(&fptx, &fsass, res, &["k"]);
        assert!(!s.pass);
        assert_eq!(s.report["ptx_float_hits"], 1);
        assert_eq!(s.report["sass_float_hits"], 1);
        let big = res.replace("SHARED:1024", "SHARED:49153");
        assert!(!scan(ptx, sass, &big, &["k"]).pass);
    }
}
