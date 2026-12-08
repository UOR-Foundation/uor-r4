//! The UorR4Model of train_uor_r4_gpu.py with B2 (ternary embedding lookup tied with the head),
//! B4 (one quantizer) and optional B3 (6-bit activation STE), on candle autograd. Parameters are
//! candle `Var`s keyed by the torch state_dict names.

use std::collections::BTreeMap;

use candle_core::{DType, Device, Result, Tensor, Var, D};

use crate::config::{Cfg, HostTensor, Weights};
use crate::moe_ops::{Combine, Dispatch, Gather};
use crate::ops::{tsallis_attn, TernarySte, X6Ste};

pub struct Model {
    pub cfg: Cfg,
    pub b3: bool,
    pub dev: Device,
    pub vars: BTreeMap<String, Var>,
    rope_cos: Tensor, // [max_seq, half]
    rope_sin: Tensor,
}

pub struct Forward {
    pub logits: Tensor, // [N, V]
    pub aux: Tensor,    // scalar
    pub hidden: Vec<Tensor>,
    pub head_in: Tensor, // final rms output, the 6-bit-quantized input of the tied head
}

/// `compute_token_hopf_s3`, op for op in f32.
pub fn hopf_quat(idx: &[u32], b: usize, t: usize) -> Vec<f32> {
    let mut q = Vec::with_capacity(b * t * 4);
    let frac = |x: f32| x - x.floor();
    let half_pi = (0.5 * std::f64::consts::PI) as f32;
    let two_pi = (2.0 * std::f64::consts::PI) as f32;
    for bi in 0..b {
        for p in 0..t {
            let tok = (idx[bi * t + p] & 4095) as f32;
            let pos = p as f32;
            let eta = half_pi * frac(tok * 0.61803398875f32 + pos * 0.03125f32);
            let xi1 = two_pi * frac(tok * 0.38196601125f32 + pos * 0.078125f32);
            let xi2 = two_pi * frac(tok * 0.23606797750f32 + pos * 0.125f32);
            let (ce, se) = (eta.cos(), eta.sin());
            q.extend_from_slice(&[
                ce * xi1.cos(),
                ce * xi1.sin(),
                se * xi2.cos(),
                se * xi2.sin(),
            ]);
        }
    }
    q
}

fn tsallis16(s: &Tensor) -> Result<Tensor> {
    // u = clamp(1 + d/16, 0, 1) with d = s - max <= 0, so only the lower clamp can bind.
    let m = s.max_keepdim(D::Minus1)?;
    let d = s.broadcast_sub(&m)?;
    let u = ((d / 16.0)? + 1.0)?.relu()?;
    let w = u.sqr()?.sqr()?.sqr()?.sqr()?;
    w.broadcast_div(&w.sum_keepdim(D::Minus1)?)
}

impl Model {
    pub fn new(cfg: Cfg, weights: &Weights, b3: bool, dev: &Device) -> Result<Model> {
        // A token id past the table would read out of bounds on the GPU; refuse a mismatched init.
        match weights.get("embed.weight") {
            Some(e) if e.shape == [cfg.vocab, cfg.hidden] => {}
            Some(e) => candle_core::bail!(
                "embed.weight is {:?}, the config needs [{}, {}] (tokenizer vocab, hidden)",
                e.shape,
                cfg.vocab,
                cfg.hidden
            ),
            None => candle_core::bail!("weights lack embed.weight"),
        }
        let mut vars = BTreeMap::new();
        for (k, HostTensor { data, shape }) in weights {
            vars.insert(
                k.clone(),
                Var::from_tensor(&Tensor::from_vec(data.clone(), shape.as_slice(), dev)?)?,
            );
        }
        // RoPE tables as the reference builds them (CPU f32).
        let hd = cfg.head_dim();
        let half = hd / 2;
        let inv: Vec<f32> = (0..half)
            .map(|i| 1.0 / 10000f32.powf(i as f32 * 2.0 / hd as f32))
            .collect();
        let mut cos = Vec::with_capacity(cfg.max_seq * half);
        let mut sin = Vec::with_capacity(cfg.max_seq * half);
        for t in 0..cfg.max_seq {
            for f in &inv {
                let a = t as f32 * f;
                cos.push(a.cos());
                sin.push(a.sin());
            }
        }
        let rope_cos = Tensor::from_vec(cos, (cfg.max_seq, half), dev)?;
        let rope_sin = Tensor::from_vec(sin, (cfg.max_seq, half), dev)?;
        Ok(Model {
            cfg,
            b3,
            dev: dev.clone(),
            vars,
            rope_cos,
            rope_sin,
        })
    }

    pub fn var(&self, k: &str) -> &Tensor {
        self.vars
            .get(k)
            .unwrap_or_else(|| panic!("no parameter {k}"))
            .as_tensor()
    }

    fn ste(&self, k: &str) -> Result<Tensor> {
        self.var(k).apply_op1(TernarySte)
    }

    fn act(&self, x: &Tensor) -> Result<Tensor> {
        if self.b3 {
            x.contiguous()?.apply_op1(X6Ste)
        } else {
            Ok(x.clone())
        }
    }

    /// TernaryLinear: x [N, in] → [N, out].
    fn lin(&self, x: &Tensor, k: &str) -> Result<Tensor> {
        self.act(x)?.matmul(&self.ste(k)?.t()?)
    }

    fn rms(&self, x: &Tensor, k: &str) -> Result<Tensor> {
        let r = (x.sqr()?.mean_keepdim(D::Minus1)? + 1e-5)?
            .sqrt()?
            .recip()?;
        x.broadcast_mul(&r)?.broadcast_mul(self.var(k))
    }

    fn rope(&self, x: &Tensor, t: usize) -> Result<Tensor> {
        let half = self.cfg.head_dim() / 2;
        let cos = self.rope_cos.narrow(0, 0, t)?;
        let sin = self.rope_sin.narrow(0, 0, t)?;
        let x0 = x.narrow(D::Minus1, 0, half)?;
        let x1 = x.narrow(D::Minus1, half, half)?;
        let a = (x0.broadcast_mul(&cos)? - x1.broadcast_mul(&sin)?)?;
        let b = (x0.broadcast_mul(&sin)? + x1.broadcast_mul(&cos)?)?;
        Tensor::cat(&[a, b], D::Minus1)
    }

    /// HopfSparseMoe: x [N, C], hq [N, 4] → (out [N, C], aux).
    fn moe(&self, x: &Tensor, hq: &Tensor, p: &str) -> Result<(Tensor, Tensor)> {
        let (n, c) = x.dims2()?;
        let (e_n, k) = (self.cfg.num_experts, self.cfg.top_k);
        let logits = (x.matmul(&self.var(&format!("{p}.moe.router.weight")).t()?)?
            + hq.matmul(&self.var(&format!("{p}.moe.hopf_phase_bias")).t()?)?)?;
        let full = tsallis16(&logits)?;
        let idx = logits
            .arg_sort_last_dim(false)?
            .narrow(1, 0, k)?
            .contiguous()?;
        let topw = tsallis16(&logits.gather(&idx, 1)?)?;
        // One host read per layer for the dispatch lists (torch.where order: token, then slot).
        let idx_h = idx.to_vec2::<u32>()?;
        let mut counts = vec![0usize; e_n];
        let mut lists: Vec<Vec<(u32, u32)>> = vec![Vec::new(); e_n];
        for (t, row) in idx_h.iter().enumerate() {
            for (s, &e) in row.iter().enumerate() {
                counts[e as usize] += 1;
                lists[e as usize].push((t as u32, (t * k + s) as u32));
            }
        }
        let frac: Vec<f32> = counts
            .iter()
            .map(|&c| (c as f32 * (1.0 / k as f32)) / n as f32)
            .collect();
        let frac = Tensor::from_vec(frac, e_n, &self.dev)?;
        let aux = ((frac * full.mean(0)?)?.sum_all()? * e_n as f64)?;
        // Grouped experts. Only experts that received tokens take part (an unused expert keeps no
        // gradient, as in torch). Experts are sorted by load and cut into groups whose padding to
        // the group's busiest expert stays within PAD_SLACK of the real rows; each group runs one
        // batched product per projection over its stacked weights.
        const PAD_SLACK: f64 = 0.15; // 0.35 and 0.7 measured no faster (8 Dec, 4090), and use more memory
        let mut active: Vec<usize> = (0..e_n).filter(|&e| !lists[e].is_empty()).collect();
        active.sort_by_key(|&e| std::cmp::Reverse(lists[e].len()));
        let mut groups: Vec<(Vec<usize>, usize)> = Vec::new(); // (experts, cap)
        for &e in &active {
            let len = lists[e].len();
            if let Some((members, cap)) = groups.last_mut() {
                let real: usize = members.iter().map(|&m| lists[m].len()).sum::<usize>() + len;
                if ((members.len() + 1) * *cap) as f64 <= (1.0 + PAD_SLACK) * real as f64 {
                    members.push(e);
                    continue;
                }
            }
            groups.push((vec![e], len));
        }
        let mut slots: Vec<Vec<u32>> = Vec::with_capacity(active.len());
        let mut caps = Vec::with_capacity(active.len());
        for (members, cap) in &groups {
            for &e in members {
                slots.push(lists[e].iter().map(|&(_, f)| f).collect());
                caps.push(*cap);
            }
        }
        let Device::Cuda(cd) = &self.dev else {
            candle_core::bail!("moe: CUDA only")
        };
        let disp = Dispatch::new(cd, n, k, &slots, &caps)?;
        let xs = x.contiguous()?.apply_op1(Gather(disp.clone()))?;
        let mut ys = Vec::with_capacity(groups.len());
        let mut row = 0;
        for (members, cap) in &groups {
            let g_n = members.len();
            let stack = |proj: &str| -> Result<Tensor> {
                let ws: Vec<&Tensor> = members
                    .iter()
                    .map(|&e| self.var(&format!("{p}.moe.experts.{e}.{proj}.weight")))
                    .collect();
                let (rows, cols) = ws[0].dims2()?;
                // The ternary quantizer works per row and 32-column block, so quantizing the
                // stack equals quantizing each expert on its own.
                Tensor::cat(&ws, 0)?
                    .apply_op1(TernarySte)?
                    .reshape((g_n, rows, cols))
            };
            let xa = self.act(&xs.narrow(0, row, g_n * cap)?.reshape((g_n, *cap, c))?)?;
            let g = xa.matmul(&stack("gate_proj")?.transpose(1, 2)?)?.silu()?;
            let u = xa.matmul(&stack("up_proj")?.transpose(1, 2)?)?;
            ys.push(
                self.act(&(g * u)?)?
                    .matmul(&stack("down_proj")?.transpose(1, 2)?)?
                    .reshape((g_n * cap, c))?,
            );
            row += g_n * cap;
        }
        let ys = if ys.len() == 1 {
            ys.pop().unwrap()
        } else {
            Tensor::cat(&ys, 0)?
        };
        let out = ys.apply_op2(&topw.flatten_all()?, Combine(disp))?;
        Ok((out, aux))
    }

    /// Forward over token ids `idx` ([b, t] row-major).
    pub fn forward(&self, idx: &[u32], b: usize, t: usize, keep_hidden: bool) -> Result<Forward> {
        let cfg = &self.cfg;
        let (h, kv, hd, c) = (cfg.heads, cfg.kv_heads, cfg.head_dim(), cfg.hidden);
        let n = b * t;
        let ids = Tensor::from_vec(idx.to_vec(), n, &self.dev)?;
        let table = self.ste("embed.weight")?; // B2: lookup and head read the same ternary table
        let mut x = table.index_select(&ids, 0)?;
        let hq = Tensor::from_vec(hopf_quat(idx, b, t), (n, 4), &self.dev)?;
        let mut aux_total = Tensor::zeros((), DType::F32, &self.dev)?;
        let mut hidden = Vec::new();
        for i in 0..cfg.layers {
            let p = format!("layers.{i}");
            let hn = self.rms(&x, &format!("{p}.input_norm.weight"))?;
            let q = self
                .lin(&hn, &format!("{p}.q_proj.weight"))?
                .reshape((b, t, h, hd))?
                .transpose(1, 2)?;
            let k = self
                .lin(&hn, &format!("{p}.k_proj.weight"))?
                .reshape((b, t, kv, hd))?
                .transpose(1, 2)?;
            let v = self
                .lin(&hn, &format!("{p}.v_proj.weight"))?
                .reshape((b, t, kv, hd))?
                .transpose(1, 2)?;
            let q = self.rope(&q, t)?;
            let k = self.rope(&k, t)?;
            let a = tsallis_attn(&q, &k, &v)?.transpose(1, 2)?.reshape((n, c))?;
            x = (x + self.lin(&a, &format!("{p}.o_proj.weight"))?)?;
            let h2 = self.rms(&x, &format!("{p}.post_norm.weight"))?;
            if cfg.is_moe() {
                let (o, aux) = self.moe(&h2, &hq, &p)?;
                x = (x + o)?;
                aux_total = (aux_total + aux)?;
            } else {
                let g = self.lin(&h2, &format!("{p}.gate_proj.weight"))?.silu()?;
                let u = self.lin(&h2, &format!("{p}.up_proj.weight"))?;
                x = (x + self.lin(&(g * u)?, &format!("{p}.down_proj.weight"))?)?;
            }
            if keep_hidden {
                hidden.push(x.detach().reshape((b, t, c))?);
            }
        }
        let xf = self.rms(&x, "final_norm.weight")?;
        let logits = self.act(&xf)?.matmul(&table.t()?)?;
        let aux = (aux_total / cfg.layers.max(1) as f64)?;
        Ok(Forward {
            logits,
            aux,
            hidden,
            head_in: xf.detach(),
        })
    }
}

/// Mean token cross-entropy, logits [N, V], targets [N].
pub fn cross_entropy(logits: &Tensor, targets: &[u32]) -> Result<Tensor> {
    let n = targets.len();
    let y = Tensor::from_vec(targets.to_vec(), (n, 1), logits.device())?;
    let m = logits.max_keepdim(1)?.detach();
    let lse = (logits.broadcast_sub(&m)?.exp()?.sum_keepdim(1)?.log()? + m)?;
    (lse - logits.gather(&y, 1)?)?.mean_all()
}
