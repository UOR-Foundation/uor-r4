//! The training loop of train_uor_r4_gpu.py on the parity-tested Rust parts: the corpus stream
//! (data gate), the model and step (G1, G2) and the UOR4 v2 exporter (G3). B1, B2, B4 and B5 are
//! fixed; B3 (6-bit activation STE) is `--b3`.
//!
//!   hopf-train --data DIR --tokenizer tokenizer.json --init init.npz --out model.uor-r4.bin
//!              [--preset exp-hopf-moe-380m] [--seq-len 1024] [--batch-size 4] [--grad-accum 8]
//!              [--lr 5e-4] [--aux-loss-coef 0.01] [--mix-studio-tools 0.05] [--steps 30000]
//!              [--save-every 2000] [--log-every 50] [--b3] [--resume] [--stop-after N] [--no-tf32]
//!
//! cuBLAS matrix products run on TF32 tensor cores (10-bit mantissa) unless `--no-tf32`: the
//! reference run trains under bf16 autocast (8-bit mantissa), so TF32 is no coarser than it. The
//! parity gates (hopf-parity) keep full f32.
//!
//! The checkpoint lives in `<out>.ckpt/` (params.safetensors, opt.safetensors, state.json) and
//! carries the corpus position, so `--resume` continues the same token sequence.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use candle_core::{Device, Tensor};
use serde_json::json;
use uor_r4_hopf_train::config::{read_npz, Cfg, HostTensor, Weights};
use uor_r4_hopf_train::data::{BatchState, Batcher, Stream};
use uor_r4_hopf_train::export;
use uor_r4_hopf_train::model::Model;
use uor_r4_hopf_train::train::{lr_at, train_step, AdamW};

fn arg(args: &[String], name: &str) -> Option<String> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1))
        .cloned()
}

fn num<T: std::str::FromStr>(args: &[String], name: &str, default: T) -> T {
    arg(args, name)
        .map(|v| {
            v.parse()
                .unwrap_or_else(|_| panic!("{name}: cannot parse {v}"))
        })
        .unwrap_or(default)
}

fn host_weights(model: &Model) -> candle_core::Result<Weights> {
    let mut w = Weights::new();
    for (k, v) in &model.vars {
        let t = v.as_tensor();
        w.insert(
            k.clone(),
            HostTensor {
                data: t.flatten_all()?.to_vec1::<f32>()?,
                shape: t.dims().to_vec(),
            },
        );
    }
    Ok(w)
}

struct Ckpt {
    dir: PathBuf,
}

impl Ckpt {
    /// The checkpoint to resume from: the live directory, or, if a kill landed between the two
    /// renames of [`Ckpt::save`], the complete `.ckpt.tmp` (newer) or `.ckpt.old`. A directory
    /// counts only if it holds `state.json`, which `save` writes and flushes last.
    fn complete(&self) -> Option<PathBuf> {
        [
            self.dir.clone(),
            self.dir.with_extension("ckpt.tmp"),
            self.dir.with_extension("ckpt.old"),
        ]
        .into_iter()
        .find(|d| d.join("state.json").is_file())
    }

    /// Make a fallback checkpoint the live one before training resumes, so the next save (which
    /// first deletes `.ckpt.tmp`) cannot delete the state the run resumed from.
    fn promote(&self, from: &Path) -> std::io::Result<()> {
        if from == self.dir {
            return Ok(());
        }
        if self.dir.exists() {
            return Err(std::io::Error::other(format!(
                "{} exists without state.json; move it aside before --resume",
                self.dir.display()
            )));
        }
        std::fs::rename(from, &self.dir)?;
        sync_parent(&self.dir)
    }

    fn save(
        &self,
        model: &Model,
        opt: &AdamW,
        step: u64,
        data: &BatchState,
        run: &serde_json::Value,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let tmp = self.dir.with_extension("ckpt.tmp");
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp)?;
        let params: HashMap<String, Tensor> = model
            .vars
            .iter()
            .map(|(k, v)| (k.clone(), v.as_tensor().clone()))
            .collect();
        candle_core::safetensors::save(&params, tmp.join("params.safetensors"))?;
        let opt_steps = opt.save(&tmp.join("opt.safetensors"))?;
        let state = json!({ "step": step, "run": run, "opt_steps": opt_steps, "data": data });
        // Flush every file before the renames, so a host crash cannot leave a renamed checkpoint
        // with empty or partial files. state.json goes in last, by rename, so its presence means
        // the directory is complete (what `complete` relies on).
        for name in ["params.safetensors", "opt.safetensors"] {
            std::fs::File::open(tmp.join(name))?.sync_all()?;
        }
        let part = tmp.join("state.json.part");
        std::fs::write(&part, serde_json::to_vec(&state)?)?;
        std::fs::File::open(&part)?.sync_all()?;
        std::fs::rename(&part, tmp.join("state.json"))?;
        std::fs::File::open(&tmp)?.sync_all()?;
        let old = self.dir.with_extension("ckpt.old");
        let _ = std::fs::remove_dir_all(&old);
        if self.dir.exists() {
            std::fs::rename(&self.dir, &old)?;
        }
        std::fs::rename(&tmp, &self.dir)?;
        sync_parent(&self.dir)?;
        let _ = std::fs::remove_dir_all(&old);
        Ok(())
    }
}

fn sync_parent(path: &Path) -> std::io::Result<()> {
    match path.parent().filter(|p| !p.as_os_str().is_empty()) {
        Some(parent) => std::fs::File::open(parent)?.sync_all(),
        None => Ok(()),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let need = |n: &str| arg(&args, n).unwrap_or_else(|| panic!("missing {n}"));
    let data_dir = PathBuf::from(need("--data"));
    let tok_path = PathBuf::from(need("--tokenizer"));
    let out = PathBuf::from(need("--out"));
    let preset = arg(&args, "--preset").unwrap_or_else(|| "exp-hopf-moe-380m".into());
    let (seq, bsz, accum) = (
        num(&args, "--seq-len", 1024usize),
        num(&args, "--batch-size", 4usize),
        num(&args, "--grad-accum", 8usize),
    );
    let (lr0, aux_coef, mix) = (
        num(&args, "--lr", 5e-4f64),
        num(&args, "--aux-loss-coef", 0.01f64),
        num(&args, "--mix-studio-tools", 0.05f64),
    );
    let (steps, save_every, log_every) = (
        num(&args, "--steps", 30000u64),
        num(&args, "--save-every", 2000u64),
        num(&args, "--log-every", 50u64),
    );
    let stop_after = num(&args, "--stop-after", u64::MAX);
    let b3 = args.iter().any(|a| a == "--b3");
    let resume = args.iter().any(|a| a == "--resume");

    let tokenizer_json: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&tok_path).expect("read tokenizer"))
            .expect("tokenizer json");
    let mut batcher =
        Batcher::new(Stream::new(&data_dir, mix).expect("corpus"), &tok_path).expect("tokenizer");
    let vocab = tokenizers::Tokenizer::from_file(&tok_path)
        .expect("tokenizer")
        .get_vocab_size(true);
    let mut cfg = Cfg::preset(&preset, vocab).expect("unknown preset");
    cfg.max_seq = cfg.max_seq.max(seq);
    let dev = Device::new_cuda(0).expect("cuda");
    let tf32 = !args.iter().any(|a| a == "--no-tf32");
    candle_core::cuda::set_gemm_reduced_precision_f32(tf32);
    let ckpt = Ckpt {
        dir: out.with_extension("ckpt"),
    };
    let model_id = format!("uor-r4-exp/{preset}-deepseek");
    let run = json!({ "preset": preset, "seq": seq, "batch": bsz, "accum": accum, "lr": lr0, "aux_coef": aux_coef,
                      "mix": mix, "steps": steps, "b3": b3, "data": data_dir, "vocab": vocab });
    // The stream position indexes this file list, so a resume must see the same files. Checked
    // when the checkpoint records it (checkpoints written before 8 Dec do not).
    let files: Vec<String> = batcher
        .stream
        .files()
        .iter()
        .map(|p| p.display().to_string())
        .collect();
    let mut run = run;
    run["files"] = json!(files);

    let mut opt = AdamW::default();
    let (model, start) = if resume {
        let dir = ckpt.complete().unwrap_or_else(|| {
            panic!(
                "--resume: no complete checkpoint at {} (nor .tmp, .old)",
                ckpt.dir.display()
            )
        });
        if dir != ckpt.dir {
            println!(
                "[Resume] promoting {} to {}",
                dir.display(),
                ckpt.dir.display()
            );
            ckpt.promote(&dir).expect("promote checkpoint");
        }
        let dir = ckpt.dir.clone();
        let state: serde_json::Value = serde_json::from_slice(
            &std::fs::read(dir.join("state.json")).expect("checkpoint state"),
        )
        .expect("state json");
        for k in [
            "preset", "seq", "batch", "accum", "lr", "aux_coef", "mix", "steps", "b3", "vocab",
            "data",
        ] {
            assert_eq!(
                state["run"][k], run[k],
                "--resume with a different {k} than the checkpoint"
            );
        }
        if !state["run"]["files"].is_null() {
            assert_eq!(
                state["run"]["files"], run["files"],
                "--resume with a different corpus file list than the checkpoint"
            );
        }
        let params = candle_core::safetensors::load(dir.join("params.safetensors"), &Device::Cpu)
            .expect("params");
        let mut w = Weights::new();
        for (k, t) in params {
            w.insert(
                k,
                HostTensor {
                    data: t.flatten_all().unwrap().to_vec1::<f32>().unwrap(),
                    shape: t.dims().to_vec(),
                },
            );
        }
        let model = Model::new(cfg.clone(), &w, b3, &dev).expect("model");
        let opt_steps: BTreeMap<String, u64> =
            serde_json::from_value(state["opt_steps"].clone()).expect("opt steps");
        opt.load(&dir.join("opt.safetensors"), &opt_steps, &dev)
            .expect("optimizer state");
        batcher.restore(serde_json::from_value(state["data"].clone()).expect("data state"));
        let step = state["step"].as_u64().unwrap();
        println!(
            "[Resumed] {} at step {step}, corpus text {}",
            dir.display(),
            batcher.stream.state.texts
        );
        (model, step)
    } else {
        let model = Model::new(
            cfg.clone(),
            &read_npz(Path::new(&need("--init"))).expect("init.npz"),
            b3,
            &dev,
        )
        .expect("model");
        (model, 0)
    };
    let n_params: usize = model.vars.values().map(|v| v.elem_count()).sum();
    println!(
        "[hopf-train] {preset} · {:.1}M params · b3={b3} · {} corpus files · tokens/step {} · steps {}..{steps}",
        n_params as f64 / 1e6,
        batcher.stream.files().len(),
        bsz * accum * seq,
        start + 1
    );

    let t0 = std::time::Instant::now();
    let mut window = (std::time::Instant::now(), 0usize);
    for step in start + 1..=steps.min(start.saturating_add(stop_after)) {
        let mut micro = Vec::with_capacity(accum);
        for _ in 0..accum {
            let chunk = batcher.take(bsz * (seq + 1)).expect("corpus");
            let (mut x, mut y) = (Vec::with_capacity(bsz * seq), Vec::with_capacity(bsz * seq));
            for r in 0..bsz {
                x.extend_from_slice(&chunk[r * (seq + 1)..r * (seq + 1) + seq]);
                y.extend_from_slice(&chunk[r * (seq + 1) + 1..(r + 1) * (seq + 1)]);
            }
            micro.push((x, y));
        }
        let s = train_step(
            &model,
            &mut opt,
            &micro,
            bsz,
            seq,
            lr_at(step, steps, lr0),
            aux_coef,
            step,
        )
        .expect("train step");
        window.1 += bsz * accum * seq;
        if step % log_every == 0 || step == start + 1 {
            let tps = window.1 as f64 / window.0.elapsed().as_secs_f64();
            println!(
                "step {step:>7}/{steps} | ce {:.4} | aux {:.3} | gn {:.3} | lr {:.2e} | {tps:.0} tok/s",
                s.ce, s.aux, s.grad_norm, s.lr
            );
            window = (std::time::Instant::now(), 0);
        }
        if !s.ce.is_finite() {
            eprintln!("non-finite loss at step {step}; stopping without saving");
            return ExitCode::from(1);
        }
        if step % save_every == 0 || step == steps {
            ckpt.save(&model, &opt, step, &batcher.state(), &run)
                .expect("checkpoint");
            export::export(
                &cfg,
                &host_weights(&model).expect("weights"),
                &tokenizer_json,
                &model_id,
                &out,
            )
            .expect("export");
            println!(
                "[Saved] step {step}: {} and {}",
                ckpt.dir.display(),
                out.display()
            );
        }
    }
    println!("[hopf-train] done in {:.0}s", t0.elapsed().as_secs_f64());
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A kill between the two renames of `Ckpt::save` leaves no live directory; resume must find
    /// the complete `.ckpt.tmp` (newer) or `.ckpt.old`, and never a directory without state.json.
    #[test]
    fn resume_finds_a_complete_checkpoint_after_a_kill_between_renames() {
        let base = std::env::temp_dir().join(format!("hopf-ckpt-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        let ckpt = Ckpt {
            dir: base.join("m.uor-r4.ckpt"),
        };
        let tmp = ckpt.dir.with_extension("ckpt.tmp");
        let old = ckpt.dir.with_extension("ckpt.old");
        let complete = |d: &Path| {
            std::fs::create_dir_all(d).unwrap();
            std::fs::write(d.join("state.json"), b"{}").unwrap();
        };
        assert_eq!(ckpt.complete(), None);
        // Killed after rename(dir -> old), before rename(tmp -> dir): both are complete.
        complete(&old);
        complete(&tmp);
        assert_eq!(ckpt.complete(), Some(tmp.clone()));
        // A partial tmp (state.json not yet written) is skipped.
        std::fs::remove_file(tmp.join("state.json")).unwrap();
        assert_eq!(ckpt.complete(), Some(old.clone()));
        // Resuming from a fallback promotes it to the live path, so the next save's first step
        // (deleting .ckpt.tmp) cannot delete the state the run resumed from.
        complete(&tmp);
        ckpt.promote(&tmp).unwrap();
        assert!(ckpt.dir.join("state.json").is_file() && !tmp.exists());
        assert_eq!(ckpt.complete(), Some(ckpt.dir.clone()));
        // A live directory without state.json is never overwritten by a promotion.
        std::fs::remove_file(ckpt.dir.join("state.json")).unwrap();
        assert_eq!(ckpt.complete(), Some(old.clone()));
        assert!(ckpt.promote(&old).is_err() && old.join("state.json").is_file());
        std::fs::remove_dir_all(&base).unwrap();
    }
}
