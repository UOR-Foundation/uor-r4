//! The reference training step: gradient accumulation over micro-batches, `clip_grad_norm_(1.0)`,
//! torch's foreach AdamW (lr 5e-4, betas (0.9, 0.95), eps 1e-8, weight decay 0.1 on every
//! parameter) and the warmup + cosine schedule.

use std::collections::BTreeMap;

use candle_core::{Result, Tensor};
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
    m: Tensor,
    v: Tensor,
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
}

impl Default for AdamW {
    fn default() -> Self {
        AdamW {
            beta1: 0.9,
            beta2: 0.95,
            eps: 1e-8,
            weight_decay: 0.1,
            state: BTreeMap::new(),
        }
    }
}

impl AdamW {
    /// Writes the moments to `path` (safetensors, keys `m.<name>` and `v.<name>`); returns the
    /// per-parameter step counts, which go in the checkpoint's JSON.
    pub fn save(&self, path: &std::path::Path) -> Result<BTreeMap<String, u64>> {
        let mut map = std::collections::HashMap::new();
        for (k, s) in &self.state {
            map.insert(format!("m.{k}"), s.m.clone());
            map.insert(format!("v.{k}"), s.v.clone());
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
            self.state.insert(k.clone(), Moments { m, v, step });
        }
        Ok(())
    }

    pub fn step(&mut self, model: &Model, grads: &BTreeMap<String, Tensor>, lr: f64) -> Result<()> {
        for (name, g) in grads {
            let p = &model.vars[name];
            let st = match self.state.get_mut(name) {
                Some(s) => s,
                None => {
                    let z = g.zeros_like()?;
                    self.state.entry(name.clone()).or_insert(Moments {
                        m: z.clone(),
                        v: z,
                        step: 0,
                    })
                }
            };
            st.step += 1;
            let decayed = (p.as_tensor() * (1.0 - lr * self.weight_decay))?;
            st.m = (&st.m + ((g - &st.m)? * (1.0 - self.beta1))?)?.detach(); // lerp, weight < 0.5 branch
            st.v = ((&st.v * self.beta2)? + (g.sqr()? * (1.0 - self.beta2))?)?.detach();
            // Guard: a moment that tracked ops would keep past steps' graphs alive. candle's backward
            // returns detached gradients today (checked 8 Dec: removing every detach still passes G2).
            if st.m.track_op() || st.v.track_op() || g.track_op() {
                candle_core::bail!("optimizer state for {name} still tracks a graph");
            }
            let bc1 = 1.0 - self.beta1.powi(st.step as i32);
            let bc2 = 1.0 - self.beta2.powi(st.step as i32);
            let denom = ((st.v.sqrt()? / bc2.sqrt())? + self.eps)?;
            let upd = ((&st.m / &denom)? * (lr / bc1))?;
            p.set(&(decayed - upd)?)?;
        }
        Ok(())
    }
}

/// `clip_grad_norm_(params, max_norm)`: the 2-norm of the per-tensor 2-norms; every gradient is
/// scaled by `min(1, max_norm / (norm + 1e-6))`. Returns the norm before clipping.
pub fn clip_grad_norm(grads: &mut BTreeMap<String, Tensor>, max_norm: f64) -> Result<f64> {
    let mut sq = Vec::with_capacity(grads.len());
    for g in grads.values() {
        sq.push(g.sqr()?.sum_all()?.sqrt()?);
    }
    let total = Tensor::stack(&sq, 0)?
        .sqr()?
        .sum_all()?
        .sqrt()?
        .to_scalar::<f32>()? as f64;
    let coef = (max_norm / (total + 1e-6)).min(1.0);
    for g in grads.values_mut() {
        *g = (&*g * coef)?.detach();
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
    let mut grads: BTreeMap<String, Tensor> = BTreeMap::new();
    let (mut ce_s, mut aux_s) = (0.0, 0.0);
    for (x, y) in micro {
        let f = model.forward(x, b, t, false)?;
        let ce = cross_entropy(&f.logits, y)?;
        let loss = ((&ce + (&f.aux * aux_coef)?)? / accum)?;
        let gs = loss.backward()?;
        for (name, var) in &model.vars {
            if let Some(g) = gs.get(var) {
                let acc = match grads.remove(name) {
                    Some(a) => (a + g.detach())?.detach(),
                    None => g.detach(),
                };
                grads.insert(name.clone(), acc);
            }
        }
        ce_s += ce.to_scalar::<f32>()? as f64 / accum;
        aux_s += f.aux.to_scalar::<f32>()? as f64 / accum;
    }
    let grad_norm = clip_grad_norm(&mut grads, 1.0)?;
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
