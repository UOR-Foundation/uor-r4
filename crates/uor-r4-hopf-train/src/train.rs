//! The reference training step: gradient accumulation over micro-batches, `clip_grad_norm_(1.0)`,
//! torch's foreach AdamW (lr 5e-4, betas (0.9, 0.95), eps 1e-8, weight decay 0.1 on every
//! parameter) and the warmup + cosine schedule.

use std::collections::BTreeMap;

use candle_core::{Result, Tensor, Var, D};
use serde::{Deserialize, Serialize};

use crate::model::{cross_entropy, Model};

/// The script's schedule: linear warmup to `base` over `min(400, max(10, steps // 20))` steps,
/// then a cosine down to 0.1·base at `steps`.
pub fn lr_at(step: u64, steps: u64, base: f64) -> f64 {
    let warmup = 400.min(10.max(steps / 20));
    if step < warmup {
        return base * step as f64 / warmup as f64;
    }
    let progress = (step - warmup) as f64 / 1.max(steps - warmup) as f64;
    base * (0.1 + 0.9 * 0.5 * (1.0 + (std::f64::consts::PI * progress).cos()))
}

struct Moments {
    m: Var,
    v: Var,
    step: u64,
}

/// `torch.optim.AdamW` as its multi-tensor (foreach) path computes it. A parameter whose gradient
/// is absent this step (`grad is None`, e.g. an expert no token reached) is skipped entirely:
/// no decay, no moment update, no step count.
pub struct AdamW {
    pub beta1: f64,
    pub beta2: f64,
    pub eps: f64,
    pub weight_decay: f64,
    state: BTreeMap<String, Moments>,
    /// Gradient accumulators, one fixed buffer per parameter (not checkpointed: empty between
    /// steps in meaning, reset by the first micro-batch of each step).
    acc: BTreeMap<String, Var>,
}

impl Default for AdamW {
    fn default() -> Self {
        AdamW {
            beta1: 0.9,
            beta2: 0.95,
            eps: 1e-8,
            weight_decay: 0.1,
            state: BTreeMap::new(),
            acc: BTreeMap::new(),
        }
    }
}

impl AdamW {
    /// Writes the moments to `path` (safetensors, keys `m.<name>` and `v.<name>`); returns the
    /// per-parameter step counts, which go in the checkpoint's JSON.
    pub fn save(&self, path: &std::path::Path) -> Result<BTreeMap<String, u64>> {
        let mut map = std::collections::HashMap::new();
        for (k, s) in &self.state {
            map.insert(format!("m.{k}"), s.m.as_tensor().clone());
            map.insert(format!("v.{k}"), s.v.as_tensor().clone());
        }
        candle_core::safetensors::save(&map, path)?;
        Ok(self
            .state
            .iter()
            .map(|(k, s)| (k.clone(), s.step))
            .collect())
    }

    pub fn load(
        &mut self,
        path: &std::path::Path,
        steps: &BTreeMap<String, u64>,
        dev: &candle_core::Device,
    ) -> Result<()> {
        let mut map = candle_core::safetensors::load(path, dev)?;
        self.state.clear();
        for (k, &step) in steps {
            let m = map
                .remove(&format!("m.{k}"))
                .ok_or_else(|| candle_core::Error::Msg(format!("checkpoint lacks m.{k}")))?;
            let v = map
                .remove(&format!("v.{k}"))
                .ok_or_else(|| candle_core::Error::Msg(format!("checkpoint lacks v.{k}")))?;
            self.state.insert(
                k.clone(),
                Moments {
                    m: Var::from_tensor(&m)?,
                    v: Var::from_tensor(&v)?,
                    step,
                },
            );
        }
        Ok(())
    }

    pub fn step(&mut self, model: &Model, grads: &BTreeMap<String, Tensor>, lr: f64) -> Result<()> {
        // Moments for every parameter up front (zero, step 0): allocated lazily, an expert's first
        // gradient put long-lived buffers among the step's temporaries and the pool kept growing.
        // A parameter with no gradient is still skipped below, so the numbers are unchanged.
        for (name, var) in &model.vars {
            if !self.state.contains_key(name) {
                let z = || Var::zeros(var.shape(), var.dtype(), var.device());
                self.state.insert(
                    name.clone(),
                    Moments {
                        m: z()?,
                        v: z()?,
                        step: 0,
                    },
                );
            }
        }
        for (name, g) in grads {
            let p = &model.vars[name];
            let st = match self.state.get_mut(name) {
                Some(s) => s,
                None => self.state.entry(name.clone()).or_insert(Moments {
                    m: Var::zeros(g.shape(), g.dtype(), g.device())?,
                    v: Var::zeros(g.shape(), g.dtype(), g.device())?,
                    step: 0,
                }),
            };
            st.step += 1;
            // The moments are updated in place (Var::set copies into the same buffer), as the
            // parameters are. Rebinding them to freshly allocated tensors every step grew GPU memory
            // ~0.7 GB per step at 380M and ran out of memory (8 Dec): the long-lived state landed at a
            // new address each step and the stream-ordered pool could not reclaim its chunks.
            if g.track_op() {
                candle_core::bail!("gradient for {name} still tracks a graph");
            }
            let decayed = (p.as_tensor() * (1.0 - lr * self.weight_decay))?;
            let (m, v) = (st.m.as_tensor(), st.v.as_tensor());
            st.m.set(&(m + ((g - m)? * (1.0 - self.beta1))?)?)?; // lerp, weight < 0.5 branch
            st.v.set(&((v * self.beta2)? + (g.sqr()? * (1.0 - self.beta2))?)?)?;
            let bc1 = 1.0 - self.beta1.powi(st.step as i32);
            let bc2 = 1.0 - self.beta2.powi(st.step as i32);
            let denom = ((st.v.as_tensor().sqrt()? / bc2.sqrt())? + self.eps)?;
            let upd = ((st.m.as_tensor() / &denom)? * (lr / bc1))?;
            p.set(&(decayed - upd)?)?;
        }
        Ok(())
    }
}

/// `clip_grad_norm_(params, max_norm)`: the 2-norm of the per-tensor 2-norms; every gradient is
/// scaled by `min(1, max_norm / (norm + 1e-6))`. Returns the norm before clipping.
/// The gradients are scaled in place in their accumulator buffers.
fn clip_grad_norm(grads: &[&Var], max_norm: f64) -> Result<f64> {
    let mut sq = Vec::with_capacity(grads.len());
    for g in grads {
        // Rows first: candle's sum_all reduces a whole tensor in one block, which is slow on large ones.
        let s = g.as_tensor().sqr()?;
        let s = if s.rank() > 1 { s.sum(D::Minus1)? } else { s };
        sq.push(s.sum_all()?.sqrt()?);
    }
    let total = Tensor::stack(&sq, 0)?
        .sqr()?
        .sum_all()?
        .sqrt()?
        .to_scalar::<f32>()? as f64;
    let coef = (max_norm / (total + 1e-6)).min(1.0);
    for g in grads {
        g.set(&(g.as_tensor() * coef)?)?;
    }
    Ok(total)
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StepStats {
    pub step: u64,
    pub lr: f64,
    pub ce: f64,
    pub aux: f64,
    pub grad_norm: f64,
}

/// Hands the CUDA stream-ordered pool's free memory back to the device. Called between
/// micro-batches, when only long-lived state (parameters, moments, accumulators) is allocated.
/// Without it the pool's reserved memory grew ~0.7 GB per micro-batch on real text while its used
/// memory stayed flat at ~7.8 GB (fragmentation from the micro-batch's changing expert row
/// counts), and a 32-micro-batch step at 380M ran out of 24 GB (8 Dec). With it, reserved holds
/// at ~11.5 GB; 380M at batch 2 peaks at 15.9 GB.
fn trim_pool(model: &Model) -> Result<()> {
    use candle_core::backend::BackendDevice;
    use candle_core::cuda::cudarc::driver::sys;
    let Some(var) = model.vars.values().next() else {
        return Ok(());
    };
    let candle_core::Device::Cuda(dev) = var.device() else {
        return Ok(());
    };
    dev.synchronize()?;
    // Keep up to 14 GiB reserved so the next micro-batch reuses warm memory (2,700 tok/s at 380M,
    // batch 2, against 2,590 trimming to zero); only the excess goes back.
    let keep: usize = 14 << 30;
    let mut pool = std::ptr::null_mut();
    // SAFETY: plain driver calls on the context candle made current; the pool handle is the
    // device's default pool, which the driver owns.
    let r = unsafe {
        let r = sys::cuDeviceGetDefaultMemPool(&mut pool, dev.cuda_stream().context().cu_device());
        if r != sys::CUresult::CUDA_SUCCESS {
            r
        } else {
            sys::cuMemPoolTrimTo(pool, keep)
        }
    };
    if r != sys::CUresult::CUDA_SUCCESS {
        candle_core::bail!("trimming the CUDA memory pool: {r:?}");
    }
    Ok(())
}

/// One optimizer step over `micro` = [(inputs, targets)] of shape b×t each.
pub fn train_step(
    model: &Model,
    opt: &mut AdamW,
    micro: &[(Vec<u32>, Vec<u32>)],
    b: usize,
    t: usize,
    lr: f64,
    aux_coef: f64,
    step: u64,
) -> Result<StepStats> {
    let accum = micro.len() as f64;
    // Fixed accumulator buffers, allocated once for every parameter and written in place.
    // Rebinding each parameter's sum to a new tensor on every micro-batch put long-lived buffers
    // among that micro-batch's activations; the stream-ordered pool kept growing and a 32-step
    // accumulation ran out of memory at 380M (8 Dec).
    for (name, var) in &model.vars {
        if !opt.acc.contains_key(name) {
            opt.acc.insert(
                name.clone(),
                Var::zeros(var.shape(), var.dtype(), var.device())?,
            );
        }
    }
    let mut have = std::collections::BTreeSet::new();
    let (mut ce_s, mut aux_s) = (0.0, 0.0);
    for (x, y) in micro {
        trim_pool(model)?;
        let f = model.forward(x, b, t, false)?;
        let ce = cross_entropy(&f.logits, y)?;
        let loss = ((&ce + (&f.aux * aux_coef)?)? / accum)?;
        let gs = loss.backward()?;
        for (name, var) in &model.vars {
            if let Some(g) = gs.get(var) {
                let buf = &opt.acc[name];
                if have.insert(name.clone()) {
                    buf.set(g)?;
                } else {
                    buf.set(&(buf.as_tensor() + g)?)?;
                }
            }
        }
        ce_s += ce.to_scalar::<f32>()? as f64 / accum;
        aux_s += f.aux.to_scalar::<f32>()? as f64 / accum;
    }
    let bufs: Vec<&Var> = have.iter().map(|n| &opt.acc[n]).collect();
    let grad_norm = clip_grad_norm(&bufs, 1.0)?;
    let grads: BTreeMap<String, Tensor> = have
        .iter()
        .map(|n| (n.clone(), opt.acc[n].as_tensor().detach()))
        .collect();
    opt.step(model, &grads, lr)?;
    Ok(StepStats {
        step,
        lr,
        ce: ce_s,
        aux: aux_s,
        grad_norm,
    })
}

#[cfg(test)]
mod tests {
    use super::lr_at;

    #[test]
    fn schedule_matches_the_script() {
        // steps=50: warmup = min(400, max(10, 2)) = 10.
        assert_eq!(lr_at(1, 50, 3e-3), 3e-3 * 0.1);
        assert_eq!(lr_at(10, 50, 3e-3), 3e-3);
        assert!((lr_at(50, 50, 3e-3) - 3e-4).abs() < 1e-18);
        // steps=30000: warmup = min(400, 1500) = 400.
        assert_eq!(lr_at(200, 30000, 5e-4), 2.5e-4);
    }
}
