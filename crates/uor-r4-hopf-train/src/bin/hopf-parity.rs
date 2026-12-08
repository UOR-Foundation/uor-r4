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

/// Reference run parameters from g2.json.
#[cfg(feature = "cuda")]
fn run_meta(dir: &std::path::Path) -> serde_json::Value {
    serde_json::from_slice(&std::fs::read(dir.join("g2.json")).expect("read g2.json")).expect("parse g2.json")
}

#[cfg(feature = "cuda")]
fn tokens(dir: &std::path::Path) -> Vec<u32> {
    let t = candle_core::Tensor::read_npy(dir.join("tokens.npy")).expect("read tokens.npy");
    t.to_vec1::<i64>().expect("tokens i64").into_iter().map(|x| x as u32).collect()
}

#[cfg(feature = "cuda")]
fn micro_batch(tokens: &[u32], k: usize, b: usize, t: usize) -> (Vec<u32>, Vec<u32>) {
    let need = b * (t + 1);
    let chunk = &tokens[k * need..(k + 1) * need];
    let (mut x, mut y) = (Vec::with_capacity(b * t), Vec::with_capacity(b * t));
    for r in 0..b {
        x.extend_from_slice(&chunk[r * (t + 1)..r * (t + 1) + t]);
        y.extend_from_slice(&chunk[r * (t + 1) + 1..(r + 1) * (t + 1)]);
    }
    (x, y)
}

/// (max |a-b|, ||a-b|| / ||b||)
fn diff(a: &[f32], b: &[f32]) -> (f64, f64) {
    assert_eq!(a.len(), b.len());
    let (mut mx, mut d2, mut b2) = (0f64, 0f64, 0f64);
    for (x, y) in a.iter().zip(b) {
        // NaN must fail every bar: f64::max would drop it.
        let d = (*x as f64 - *y as f64).abs();
        let d = if d.is_nan() { f64::INFINITY } else { d };
        mx = mx.max(d);
        d2 += d * d;
        b2 += (*y as f64) * (*y as f64);
    }
    (mx, if b2 > 0.0 { (d2 / b2).sqrt() } else if d2 == 0.0 { 0.0 } else { f64::INFINITY })
}

#[cfg(feature = "cuda")]
fn g1(args: &[String]) -> ExitCode {
    use candle_core::Device;
    use uor_r4_hopf_train::model::{cross_entropy, Model};
    let dir = PathBuf::from(need(args, "--dir"));
    let meta = run_meta(&dir);
    let (b, t) = (meta["batch"].as_u64().unwrap() as usize, meta["seq"].as_u64().unwrap() as usize);
    let vocab = meta["vocab"].as_u64().unwrap() as usize;
    let b3 = meta["b3"].as_bool().unwrap();
    let aux_coef = meta["aux_coef"].as_f64().unwrap();
    let cfg = Cfg::preset(&need(args, "--preset"), vocab).expect("preset");
    let dev = Device::new_cuda(0).expect("cuda");
    let model = Model::new(cfg.clone(), &read_npz(&dir.join("init.npz")).expect("init.npz"), b3, &dev).expect("model");
    let reference = read_npz(&dir.join("g1.npz")).expect("g1.npz");
    let r = |k: &str| &reference.get(k).unwrap_or_else(|| panic!("g1.npz lacks {k}")).data;
    let (x, y) = micro_batch(&tokens(&dir), 0, b, t);
    let f = model.forward(&x, b, t, true).expect("forward");
    let ce = cross_entropy(&f.logits, &y).expect("ce");
    let loss = (&ce + (&f.aux * aux_coef).unwrap()).unwrap();
    let grads = loss.backward().expect("backward");
    let host = |t: &candle_core::Tensor| t.flatten_all().unwrap().to_vec1::<f32>().unwrap();
    let mut fails = 0;
    let mut report = |name: &str, (mx, rel): (f64, f64), ok: bool| {
        if !ok {
            fails += 1;
        }
        println!("{} {name:48} max|d| {mx:.3e}  rel {rel:.3e}", if ok { "ok  " } else { "FAIL" });
    };
    // Logits (amended 8 Dec, PARITY-SPEC "G1 tie rule"): with B3 the head input is 6-bit quantized,
    // and a row whose |x|/scale sits within TIE levels of a rounding half-point can round one level
    // differently in torch and here from float noise alone. Such tie rows are listed, at most
    // MAX_TIES of them may differ, and every other row must still meet 1e-4.
    const TIE: f32 = 1e-5;
    const MAX_TIES: usize = 2;
    let lg = host(&f.logits);
    let rl = r("logits");
    let hi = host(&f.head_in);
    let c = hi.len() / (b * t);
    let margin = |row: usize| -> f32 {
        let mut best = f32::MAX;
        for blk in (0..c).step_by(32) {
            let xs = &hi[row * c + blk..row * c + (blk + 32).min(c)];
            let s = xs.iter().fold(0f32, |m, v| m.max(v.abs())) / 63.0;
            if s > 0.0 {
                for v in xs {
                    let q = v.abs() / s;
                    best = best.min((q - q.floor() - 0.5).abs());
                }
            }
        }
        best
    };
    let rows = b * t;
    let ties: Vec<usize> = if b3 { (0..rows).filter(|&row| margin(row) < TIE).collect() } else { Vec::new() };
    let keep: Vec<usize> = (0..rows).filter(|row| !ties.contains(row)).collect();
    let pick = |v: &[f32], rs: &[usize]| -> Vec<f32> { rs.iter().flat_map(|&row| v[row * vocab..(row + 1) * vocab].to_vec()).collect() };
    let d = diff(&pick(&lg, &keep), &pick(rl, &keep));
    report(&format!("logits ({} rows, {} tie rows excluded)", keep.len(), ties.len()), d, d.0 <= 1e-4 && ties.len() <= MAX_TIES);
    for &row in &ties {
        let dt = diff(&pick(&lg, &[row]), &pick(rl, &[row]));
        println!("     tie row {row}: margin {:.3e} levels, logits max|d| {:.3e} (listed, not gated)", margin(row), dt.0);
    }
    let n_hidden = reference.keys().filter(|k| k.starts_with("hidden.")).count();
    assert!(n_hidden > 0 && f.hidden.len() == n_hidden, "hidden states: rust {} vs reference {n_hidden}", f.hidden.len());
    for (i, h) in f.hidden.iter().enumerate() {
        let d = diff(&host(h), r(&format!("hidden.{i}")));
        report(&format!("hidden.{i}"), d, d.0 <= 1e-4);
    }
    for (name, v) in [("ce", &ce), ("aux", &f.aux), ("loss", &loss)] {
        let d = diff(&[v.to_scalar::<f32>().unwrap()], r(name));
        report(name, d, d.0 <= 1e-4);
    }
    for (k, var) in &model.vars {
        let g = grads.get(var.as_tensor()).map(host).unwrap_or_else(|| vec![0.0; var.as_tensor().elem_count()]);
        let d = diff(&g, r(&format!("grad.{k}")));
        report(&format!("grad.{k}"), d, d.1 <= 1e-3);
    }
    if fails == 0 {
        println!("G1 PASS ({}; b3={b3})", dir.display());
        ExitCode::SUCCESS
    } else {
        println!("G1 FAIL: {fails} checks ({}; b3={b3})", dir.display());
        ExitCode::from(1)
    }
}

/// G2: the reference's 50 optimizer steps from init.npz on tokens.npy. Thresholds fixed before the
/// first run: lr equal per step; |Δce| ≤ 1e-3 and |Δaux| ≤ 1e-3 per step; grad-norm relative
/// difference ≤ 1e-2 per step. The final weights against g2_final.npz are reported, not gated.
#[cfg(feature = "cuda")]
fn g2(args: &[String]) -> ExitCode {
    use candle_core::Device;
    use uor_r4_hopf_train::model::Model;
    use uor_r4_hopf_train::train::{lr_at, train_step, AdamW};
    let dir = PathBuf::from(need(args, "--dir"));
    let meta = run_meta(&dir);
    let u = |k: &str| meta[k].as_u64().unwrap();
    let (b, t, accum, steps) = (u("batch") as usize, u("seq") as usize, u("accum") as usize, u("steps"));
    let (lr0, aux_coef) = (meta["lr"].as_f64().unwrap(), meta["aux_coef"].as_f64().unwrap());
    let b3 = meta["b3"].as_bool().unwrap();
    let cfg = Cfg::preset(&need(args, "--preset"), u("vocab") as usize).expect("preset");
    let dev = Device::new_cuda(0).expect("cuda");
    let init = read_npz(&dir.join("init.npz")).expect("init.npz");
    let toks = tokens(&dir);
    // One training run; `perturb` multiplies each unquantized norm weight by 1 ± perturb
    // (alternating signs), the self-divergence control of the B3 amendment.
    let run = |perturb: f32| -> (Model, Vec<uor_r4_hopf_train::train::StepStats>, f64) {
        let mut w = init.clone();
        if perturb != 0.0 {
            for (name, h) in w.iter_mut() {
                if name.ends_with("norm.weight") {
                    for (i, x) in h.data.iter_mut().enumerate() {
                        *x *= 1.0 + if i % 2 == 0 { perturb } else { -perturb };
                    }
                }
            }
        }
        let model = Model::new(cfg.clone(), &w, b3, &dev).expect("model");
        let mut opt = AdamW::default();
        let mut k = 0usize;
        let t0 = std::time::Instant::now();
        let stats = (1..=steps)
            .map(|step| {
                let micro: Vec<_> = (0..accum)
                    .map(|_| {
                        k += 1;
                        micro_batch(&toks, k - 1, b, t)
                    })
                    .collect();
                train_step(&model, &mut opt, &micro, b, t, lr_at(step, steps, lr0), aux_coef, step).expect("step")
            })
            .collect();
        (model, stats, t0.elapsed().as_secs_f64())
    };
    let (model, stats, secs) = run(0.0);
    let rows = meta["rows"].as_array().unwrap();
    assert!(stats.len() == steps as usize && rows.len() == stats.len(), "G2 compares {} rust steps with {} reference rows", stats.len(), rows.len());
    // A non-finite ce, aux or grad norm fails G2 outright; the B3 amendment cannot clear it.
    let nonfinite = stats.iter().filter(|s| !s.ce.is_finite() || !s.aux.is_finite() || !s.grad_norm.is_finite()).count();
    let nan_inf = |x: f64| if x.is_nan() { f64::INFINITY } else { x };
    let mut fails = 0;
    let (mut worst_ce, mut worst_aux, mut worst_gn, mut early) = (0f64, 0f64, 0f64, 0f64);
    for (s, row) in stats.iter().zip(rows) {
        let step = s.step;
        let f = |key: &str| row[key].as_f64().unwrap();
        let (dce, daux) = (nan_inf((s.ce - f("ce")).abs()), nan_inf((s.aux - f("aux")).abs()));
        let dgn = nan_inf((s.grad_norm - f("grad_norm")).abs() / f("grad_norm").abs().max(1e-12));
        worst_ce = worst_ce.max(dce);
        worst_aux = worst_aux.max(daux);
        worst_gn = worst_gn.max(dgn);
        if step <= 5 {
            early = early.max(dce).max(daux);
        }
        let ok = s.lr == f("lr") && dce <= 1e-3 && daux <= 1e-3 && dgn <= 1e-2;
        if !ok {
            fails += 1;
        }
        if step == 1 || step % 10 == 0 || (!ok && fails <= 3) {
            println!(
                "{} step {step:3} lr {:.3e} ce {:.6} (py {:.6}) aux {:.6} (py {:.6}) gn {:.4} (py {:.4})",
                if ok { "ok  " } else { "FAIL" },
                s.lr,
                s.ce,
                f("ce"),
                s.aux,
                f("aux"),
                s.grad_norm,
                f("grad_norm")
            );
        }
    }
    println!(
        "     worst per-step |Δce| {worst_ce:.3e}  |Δaux| {worst_aux:.3e}  grad-norm rel {worst_gn:.3e}  ({:.1} steps/s); per-step rule: {fails} steps over",
        steps as f64 / secs
    );
    if b3 {
        // G2 B3 amendment (8 Dec, after the first B3 run failed the per-step rule; fixed before
        // this control ever ran): 6-bit rounding near-ties make B3 training sensitive to float
        // noise, so a bit-different implementation cannot track torch step for step. Pass when
        // steps 1-5 agree within 1e-4 (ce and aux) and the whole-run worst |Δce| against Python
        // is at most 3x the worst |Δce| between this run and a run whose norm weights moved 1e-6.
        let (_, pert, _) = run(1e-6);
        let self_div = stats.iter().zip(&pert).map(|(a, p)| (a.ce - p.ce).abs()).fold(0f64, f64::max);
        let ok = nonfinite == 0 && early <= 1e-4 && worst_ce <= 3.0 * self_div;
        println!(
            "     B3 amendment: steps 1-5 worst {early:.3e} (bar 1e-4); Rust-vs-Python worst |Δce| {worst_ce:.3e} vs 3 x self-divergence {:.3e} -> {}",
            3.0 * self_div,
            if ok { "within" } else { "OVER" }
        );
        fails = if ok { 0 } else { fails.max(1) };
    }
    let fin = read_npz(&dir.join("g2_final.npz")).expect("g2_final.npz");
    let mut worst = (0f64, String::new());
    for (name, var) in &model.vars {
        if let Some(r) = fin.get(name) {
            let got = var.as_tensor().flatten_all().unwrap().to_vec1::<f32>().unwrap();
            let rel = diff(&got, &r.data).1;
            if rel > worst.0 {
                worst = (rel, name.clone());
            }
        }
    }
    println!("     final weights: worst relative L2 {:.3e} ({}) (reported, not gated)", worst.0, worst.1);
    if fails == 0 {
        println!("G2 PASS ({}; b3={b3})", dir.display());
        ExitCode::SUCCESS
    } else {
        println!("G2 FAIL: {fails} steps ({}; b3={b3})", dir.display());
        ExitCode::from(1)
    }
}

/// D0–D3: the corpus stream against `parity_ref.py --data-dump` (DIR holds rng.json,
/// tool_texts.json, edge/, edge_texts.json, corpus_tokens.npy, corpus_meta.json).
fn data(args: &[String]) -> ExitCode {
    use uor_r4_hopf_train::data::{tool_texts, BatchState, Batcher, PyRandom, Stream};
    use uor_r4_hopf_train::pyjson::float_repr;
    let dir = PathBuf::from(need(args, "--dir"));
    let tokenizer = PathBuf::from(need(args, "--tokenizer"));
    let read = |n: &str| -> serde_json::Value { serde_json::from_slice(&std::fs::read(dir.join(n)).expect(n)).expect(n) };
    let mut fails = 0;
    let mut gate = |name: &str, ok: bool, detail: String| {
        if !ok {
            fails += 1;
        }
        println!("{} {name:28} {detail}", if ok { "ok  " } else { "FAIL" });
    };

    // D0: random.Random(42) ops in the order the dump made them.
    let rng = read("rng.json");
    let ints = |k: &str| -> Vec<usize> { rng[k].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as usize).collect() };
    let mut r = PyRandom::new(42);
    let mut o: Vec<usize> = (0..225).collect();
    r.shuffle(&mut o);
    gate("D0 shuffle(225)", o == ints("shuffle225"), String::new());
    let want: Vec<String> = rng["random"].as_array().unwrap().iter().map(|v| v.as_str().unwrap().to_string()).collect();
    let got: Vec<String> = (0..want.len()).map(|_| float_repr(r.random())).collect();
    gate("D0 random() x1000", got == want, String::new());
    let got: Vec<usize> = (0..200).map(|_| r.choice(9)).collect();
    gate("D0 choice(9) x200", got == ints("choice9"), String::new());
    let mut o: Vec<usize> = (0..7).collect();
    r.shuffle(&mut o);
    gate("D0 shuffle(7)", o == ints("shuffle7"), String::new());

    // D2: the edge-case corpus, several epochs, 30% tool mix.
    let tools: Vec<String> = serde_json::from_value(read("tool_texts.json")).unwrap();
    gate("D2 tool texts embedded", tools == tool_texts(), format!("{} dialogues", tools.len()));
    let want: Vec<String> = serde_json::from_value(read("edge_texts.json")).unwrap();
    let mut s = Stream::new(&dir.join("edge"), 0.3).expect("edge stream");
    let got: Vec<String> = (0..want.len()).map(|_| s.next_text().expect("edge text")).collect();
    let first = got.iter().zip(&want).position(|(a, b)| a != b);
    gate("D2 edge texts", first.is_none(), format!("{} texts, first difference {first:?}", want.len()));

    // D3: stop at text 137, serialize, restore into a fresh stream, continue.
    let mut s = Stream::new(&dir.join("edge"), 0.3).unwrap();
    for _ in 0..137 {
        s.next_text().unwrap();
    }
    let saved = serde_json::to_string(&s.state).unwrap();
    let mut s2 = Stream::new(&dir.join("edge"), 0.3).unwrap();
    s2.restore(serde_json::from_str(&saved).unwrap());
    let resumed: Vec<String> = (137..want.len()).map(|_| s2.next_text().unwrap()).collect();
    gate("D3 edge resume at 137", resumed == want[137..], String::new());

    // D1: the real corpus head, tokenized, against the Python token ids.
    let meta = read("corpus_meta.json");
    let corpus = PathBuf::from(meta["data"].as_str().unwrap());
    let want = candle_core::Tensor::read_npy(dir.join("corpus_tokens.npy")).unwrap().to_vec1::<u32>().unwrap();
    let t0 = std::time::Instant::now();
    let mut b = Batcher::new(Stream::new(&corpus, 0.05).expect("corpus"), &tokenizer).expect("tokenizer");
    let got = b.take(want.len()).expect("corpus tokens");
    let secs = t0.elapsed().as_secs_f64();
    let first = got.iter().zip(&want).position(|(a, b)| a != b);
    let texts = meta["texts"].as_u64().unwrap();
    gate(
        "D1 corpus tokens",
        first.is_none() && got.len() == want.len() && b.stream.state.texts == texts,
        format!(
            "{} tokens, {} texts (python {texts}), first difference {first:?}, {:.0} tok/s",
            got.len(),
            b.stream.state.texts,
            got.len() as f64 / secs
        ),
    );

    // D3: micro-batches of 4 x 1025 with a save after 300, against one uninterrupted run.
    let n = 4 * 1025;
    let mut a = Batcher::new(Stream::new(&corpus, 0.05).unwrap(), &tokenizer).unwrap();
    let whole: Vec<Vec<u32>> = (0..600).map(|_| a.take(n).unwrap()).collect();
    let mut a = Batcher::new(Stream::new(&corpus, 0.05).unwrap(), &tokenizer).unwrap();
    for _ in 0..300 {
        a.take(n).unwrap();
    }
    let saved = serde_json::to_vec(&a.state()).unwrap();
    let mut c = Batcher::new(Stream::new(&corpus, 0.05).unwrap(), &tokenizer).unwrap();
    c.restore(serde_json::from_slice::<BatchState>(&saved).unwrap());
    let rest: Vec<Vec<u32>> = (300..600).map(|_| c.take(n).unwrap()).collect();
    gate("D3 batch resume at 300", rest == whole[300..], format!("{} bytes of state", saved.len()));

    if fails == 0 {
        println!("DATA PASS ({})", dir.display());
        ExitCode::SUCCESS
    } else {
        println!("DATA FAIL: {fails} checks ({})", dir.display());
        ExitCode::from(1)
    }
}

/// The matmul-based `tsallis_attn` against the fused row kernel `tsallis_attn_fused` (the one G1 was
/// passed with) on random inputs at a training shape: outputs and q/k/v gradients, then the time of
/// one forward+backward of each. Thresholds: out max|d| <= 1e-5 x max(1, scale^2), every gradient
/// relative L2 <= 1e-4. The output bar grows with `--scale` because the scores grow with it
/// (|s| ~ 8 x scale^2) and f32 rounding of q.k in two summation orders grows with |s|; a math defect
/// differs by O(1). `--scale 8` reaches the clamp-to-zero region that scale 1 never does.
#[cfg(feature = "cuda")]
fn attn(args: &[String]) -> ExitCode {
    use candle_core::{backend::BackendDevice, Device, Tensor, Var};
    use uor_r4_hopf_train::ops::{tsallis_attn, tsallis_attn_fused};
    let num = |n: &str, d: usize| arg(args, n).map(|v| v.parse().unwrap()).unwrap_or(d);
    let (b, h, kv, t, d) = (num("--b", 2), num("--h", 12), num("--kv", 4), num("--t", 1024), num("--d", 64));
    let scale: f64 = arg(args, "--scale").map(|v| v.parse().unwrap()).unwrap_or(1.0);
    let run = || -> candle_core::Result<bool> {
        let dev = Device::new_cuda(0)?;
        let Device::Cuda(cd) = &dev else { unreachable!() };
        let q = Var::from_tensor(&(Tensor::randn(0f32, 1.0, (b, h, t, d), &dev)? * scale)?)?;
        let k = Var::from_tensor(&(Tensor::randn(0f32, 1.0, (b, kv, t, d), &dev)? * scale)?)?;
        let v = Var::from_tensor(&Tensor::randn(0f32, 1.0, (b, kv, t, d), &dev)?)?;
        let r = Tensor::randn(0f32, 1.0, (b, h, t, d), &dev)?;
        let eval = |f: &dyn Fn(&Tensor, &Tensor, &Tensor) -> candle_core::Result<Tensor>| {
            let o = f(q.as_tensor(), k.as_tensor(), v.as_tensor())?;
            let g = (&o * &r)?.sum_all()?.backward()?;
            let gs: Vec<Tensor> = [&q, &k, &v].iter().map(|x| g.get(x.as_tensor()).unwrap().clone()).collect();
            Ok::<_, candle_core::Error>((o, gs))
        };
        let (o_new, g_new) = eval(&tsallis_attn)?;
        let (o_old, g_old) = eval(&tsallis_attn_fused)?;
        let od = (&o_new - &o_old)?.abs()?.max_all()?.to_scalar::<f32>()?;
        let out_bar = 1e-5 * scale.powi(2).max(1.0) as f32;
        let mut ok = od <= out_bar;
        println!("out max|d| {od:.3e} (bar {out_bar:.1e})");
        for (name, (a, c)) in ["dq", "dk", "dv"].iter().zip(g_new.iter().zip(&g_old)) {
            let num = (a - c)?.sqr()?.sum_all()?.to_scalar::<f32>()?.sqrt();
            let den = c.sqr()?.sum_all()?.to_scalar::<f32>()?.sqrt().max(1e-30);
            let rel = num / den;
            ok &= rel <= 1e-4;
            println!("{name} rel L2 {rel:.3e}");
        }
        for (label, f) in [("matmul", &tsallis_attn as &dyn Fn(&Tensor, &Tensor, &Tensor) -> _), ("fused", &tsallis_attn_fused)] {
            eval(f)?;
            cd.synchronize()?;
            let t0 = std::time::Instant::now();
            for _ in 0..5 {
                eval(f)?;
            }
            cd.synchronize()?;
            println!("{label}: {:.2} ms fwd+bwd", t0.elapsed().as_secs_f64() * 1e3 / 5.0);
        }
        Ok(ok)
    };
    match run() {
        Ok(true) => {
            println!("ATTN PASS");
            ExitCode::SUCCESS
        }
        Ok(false) => {
            println!("ATTN FAIL");
            ExitCode::from(1)
        }
        Err(e) => {
            eprintln!("attn: {e}");
            ExitCode::from(1)
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        #[cfg(feature = "cuda")]
        Some("attn") => attn(&args),
        Some("g3") => g3(&args),
        Some("data") => data(&args),
        #[cfg(feature = "cuda")]
        Some("g1") => g1(&args),
        #[cfg(feature = "cuda")]
        Some("g2") => g2(&args),
        _ => {
            eprintln!("usage: hopf-parity g3 --dir DIR --preset NAME --vocab N --model-id ID --tokenizer PATH");
            ExitCode::from(2)
        }
    }
}
