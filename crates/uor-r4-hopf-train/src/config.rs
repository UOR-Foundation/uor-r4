//! Model shapes (`PRESETS` in train_uor_r4_gpu.py) and the host weight store keyed by the torch
//! `state_dict` names, so checkpoints and parity dumps move between the two trainers unchanged.

use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq)]
pub struct Cfg {
    pub vocab: usize,
    pub hidden: usize,
    pub inter: usize,
    pub layers: usize,
    pub heads: usize,
    pub kv_heads: usize,
    pub max_seq: usize,
    pub num_experts: usize,
    pub top_k: usize,
    pub expert_inter: usize,
    pub planes: usize,
}

impl Cfg {
    pub fn head_dim(&self) -> usize {
        self.hidden / self.heads
    }
    pub fn is_moe(&self) -> bool {
        self.num_experts > 1
    }

    pub fn preset(name: &str, vocab: usize) -> Option<Cfg> {
        let c = |layers, hidden, inter, heads, kv_heads, max_seq, num_experts, top_k, expert_inter| Cfg {
            vocab,
            hidden,
            inter,
            layers,
            heads,
            kv_heads,
            max_seq,
            num_experts,
            top_k,
            expert_inter,
            planes: 1,
        };
        Some(match name {
            "exp-hopf-moe-380m" | "hopf-moe-380m" => c(16, 768, 384, 12, 4, 1024, 24, 2, 384),
            // parity_ref.py TINY
            "parity-tiny" => c(2, 64, 32, 4, 2, 32, 4, 2, 32),
            _ => return None,
        })
    }

    /// `(name, rows, cols)` of every ternary matrix and `(name, len)` of every f32 vector, in the
    /// exporter's order, with the state_dict key each comes from.
    pub fn export_order(&self) -> Vec<Entry> {
        let mut v = vec![Entry::t("embed", "embed.weight"), Entry::f("final_norm", "final_norm.weight")];
        for i in 0..self.layers {
            let p = format!("layers.{i}");
            v.push(Entry::f(&format!("l{i}.in_norm"), &format!("{p}.input_norm.weight")));
            v.push(Entry::f(&format!("l{i}.post_norm"), &format!("{p}.post_norm.weight")));
            for (n, k) in [("q", "q_proj"), ("k", "k_proj"), ("v", "v_proj"), ("o", "o_proj")] {
                v.push(Entry::t(&format!("l{i}.{n}"), &format!("{p}.{k}.weight")));
            }
            if self.is_moe() {
                v.push(Entry::f(&format!("l{i}.router"), &format!("{p}.moe.router.weight")));
                v.push(Entry::f(&format!("l{i}.hopf_bias"), &format!("{p}.moe.hopf_phase_bias")));
                for e in 0..self.num_experts {
                    for (n, k) in [("gate", "gate_proj"), ("up", "up_proj"), ("down", "down_proj")] {
                        v.push(Entry::t(&format!("l{i}.e{e}.{n}"), &format!("{p}.moe.experts.{e}.{k}.weight")));
                    }
                }
            } else {
                for (n, k) in [("gate", "gate_proj"), ("up", "up_proj"), ("down", "down_proj")] {
                    v.push(Entry::t(&format!("l{i}.{n}"), &format!("{p}.{k}.weight")));
                }
            }
        }
        v
    }
}

#[derive(Clone, Debug)]
pub struct Entry {
    pub name: String,
    pub key: String,
    pub ternary: bool,
}

impl Entry {
    fn t(name: &str, key: &str) -> Self {
        Entry { name: name.into(), key: key.into(), ternary: true }
    }
    fn f(name: &str, key: &str) -> Self {
        Entry { name: name.into(), key: key.into(), ternary: false }
    }
}

/// A host tensor: row-major f32 data and its shape.
#[derive(Clone, Debug)]
pub struct HostTensor {
    pub data: Vec<f32>,
    pub shape: Vec<usize>,
}

pub type Weights = BTreeMap<String, HostTensor>;

/// Read an `np.savez` file of float32 arrays.
pub fn read_npz(path: &std::path::Path) -> candle_core::Result<Weights> {
    let mut w = Weights::new();
    for (name, t) in candle_core::Tensor::read_npz(path)? {
        let shape = t.dims().to_vec();
        let data = t.to_dtype(candle_core::DType::F32)?.flatten_all()?.to_vec1::<f32>()?;
        w.insert(name, HostTensor { data, shape });
    }
    Ok(w)
}
