//! TRAIN-only source gradients and the experiment's explicit optimizer permissions.
use super::{Example, Res, Served};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use uor_r4_native_vector::{
    butterfly_rotor::{ButterflyLinear, ButterflyLinearGrad},
    butterfly_rotor_v4::{
        ButterflyV4AdamState, ButterflyV4Grad, ButterflyV4Model,
    },
};

pub struct Gradient {
    q: ButterflyLinearGrad,
    k: ButterflyLinearGrad,
    shift: Vec<Vec<i64>>,
    gate: Vec<Vec<i64>>,
}
fn grad_slices(g: &ButterflyLinearGrad) -> [&[i64]; 3] {
    [&g.b_in, &g.diag_q12, &g.b_out]
}
fn grad_slices_mut(g: &mut ButterflyLinearGrad) -> [&mut [i64]; 3] {
    [&mut g.b_in, &mut g.diag_q12, &mut g.b_out]
}
fn grad_info<'a>(slices: impl IntoIterator<Item = &'a [i64]>) -> Value {
    let mut h = Sha256::new();
    let mut l1 = 0u128;
    let mut nonzero = 0usize;
    for s in slices {
        for &v in s {
            h.update(v.to_le_bytes());
            l1 += u128::from(v.unsigned_abs());
            nonzero += usize::from(v != 0);
        }
    }
    json!({"sha":format!("{:x}",h.finalize()),"l1":l1.to_string(),"nonzero":nonzero})
}
impl Gradient {
    pub fn stats(&self) -> Value {
        json!({"wq":grad_info(grad_slices(&self.q)),"wk":grad_info(grad_slices(&self.k)),
            "shift_mix":grad_info(self.shift.iter().map(Vec::as_slice)),"gate_bias":grad_info(self.gate.iter().map(Vec::as_slice))})
    }
    pub fn trunk_nonzero(&self) -> bool {
        self.shift
            .iter()
            .chain(&self.gate)
            .flatten()
            .any(|&v| v != 0)
    }
    pub fn zero(&self) -> bool {
        !self.trunk_nonzero()
            && grad_slices(&self.q)
                .into_iter()
                .chain(grad_slices(&self.k))
                .flatten()
                .all(|&v| v == 0)
    }
    pub fn odd(&mut self, b: &Self) {
        for (a, b) in grad_slices_mut(&mut self.q)
            .into_iter()
            .chain(grad_slices_mut(&mut self.k))
            .zip(grad_slices(&b.q).into_iter().chain(grad_slices(&b.k)))
        {
            for (a, &b) in a.iter_mut().zip(b) {
                *a = ((i128::from(*a) - i128::from(b)) / 2) as i64;
            }
        }
    }
}
pub fn gradient(
    model: &ButterflyV4Model,
    work: &mut ButterflyV4Grad,
    served: &Served,
    e: &Example,
    gold: Option<usize>,
    trunk: bool,
) -> Res<(Gradient, u64)> {
    work.zero_out();
    work.g_kv
        .as_mut()
        .ok_or("model missing source reader")?
        .trunk = trunk;
    let (loss, n) = model.accumulate_research_source_grad(
        &e.row.tokens,
        &e.steps,
        gold,
        &served.state,
        &served.history,
        work,
    )?;
    if n != u64::from(gold.is_some()) {
        return Err("source target count mismatch".into());
    }
    let g = work.g_kv.as_ref().ok_or("missing native source gradient")?;
    Ok((
        Gradient {
            q: g.wq.clone(),
            k: g.wk.clone(),
            shift: work
                .g_layers
                .iter()
                .map(|l| l.g_shift_mix.clone())
                .collect(),
            gate: work
                .g_layers
                .iter()
                .map(|l| l.g_gate_bias.clone())
                .collect(),
        },
        loss,
    ))
}
pub fn update(
    model: &mut ButterflyV4Model,
    adam: &mut ButterflyV4AdamState,
    work: &mut ButterflyV4Grad,
    g: &Gradient,
    trunk: bool,
    seed: u64,
) -> Res<()> {
    work.zero_out();
    let kv = work.g_kv.as_mut().ok_or("missing native source gradient")?;
    kv.wq.clone_from(&g.q);
    kv.wk.clone_from(&g.k);
    if trunk {
        for (i, l) in work.g_layers.iter_mut().enumerate() {
            l.g_shift_mix.clone_from(&g.shift[i]);
            l.g_gate_bias.clone_from(&g.gate[i]);
        }
    }
    // The real optimizer supplies the stream cursor for each native array. Commit only
    // the permitted words, even for legacy frozen arrays outside the optimizer's clamp.
    let mut proposed = model.clone();
    proposed.apply_adamw_step(work, adam, 8192, 0, 16, true, true, seed);
    let kv = proposed.kv.take().ok_or("missing proposed read")?;
    let live = model.kv.as_mut().ok_or("missing live read")?;
    live.wq = kv.wq;
    live.wk = kv.wk;
    if trunk {
        for (old, new) in model.layers.iter_mut().zip(proposed.layers) {
            old.shift_mix_q15 = new.shift_mix_q15;
            old.gate_bias_q15 = new.gate_bias_q15;
        }
    }
    model.step = proposed.step;
    Ok(())
}
pub struct Weights {
    q: ButterflyLinear,
    k: ButterflyLinear,
    shift: Vec<Vec<i16>>,
    gate: Vec<Vec<i16>>,
}
fn lin_slices(l: &ButterflyLinear) -> [&[i16]; 3] {
    [&l.b_in.shears, &l.diag_q12, &l.b_out.shears]
}
fn words_hash<'a>(slices: impl IntoIterator<Item = &'a [i16]>) -> String {
    let mut h = Sha256::new();
    for s in slices {
        for v in s {
            h.update(v.to_le_bytes());
        }
    }
    format!("{:x}", h.finalize())
}
fn changes<'a>(
    a: impl IntoIterator<Item = &'a [i16]>,
    b: impl IntoIterator<Item = &'a [i16]>,
) -> usize {
    a.into_iter()
        .flatten()
        .zip(b.into_iter().flatten())
        .filter(|(x, y)| x != y)
        .count()
}
impl Weights {
    pub fn read(m: &ButterflyV4Model) -> Res<Self> {
        let kv = m.kv.as_ref().ok_or("missing native reader")?;
        Ok(Self {
            q: kv.wq.clone(),
            k: kv.wk.clone(),
            shift: m.layers.iter().map(|l| l.shift_mix_q15.clone()).collect(),
            gate: m.layers.iter().map(|l| l.gate_bias_q15.clone()).collect(),
        })
    }
    pub fn hashes(&self) -> Value {
        json!({"wq":words_hash(lin_slices(&self.q)),"wk":words_hash(lin_slices(&self.k)),
            "shift_mix":words_hash(self.shift.iter().map(Vec::as_slice)),"gate_bias":words_hash(self.gate.iter().map(Vec::as_slice))})
    }
    pub fn changes(&self, b: &Self) -> (usize, usize, usize, usize) {
        (
            changes(lin_slices(&self.q), lin_slices(&b.q)),
            changes(lin_slices(&self.k), lin_slices(&b.k)),
            changes(
                self.shift.iter().map(Vec::as_slice),
                b.shift.iter().map(Vec::as_slice),
            ),
            changes(
                self.gate.iter().map(Vec::as_slice),
                b.gate.iter().map(Vec::as_slice),
            ),
        )
    }
    pub fn restore(&self, m: &mut ButterflyV4Model) -> Res<()> {
        let k = m.kv.as_mut().ok_or("missing native reader")?;
        k.wq.clone_from(&self.q);
        k.wk.clone_from(&self.k);
        for (i, l) in m.layers.iter_mut().enumerate() {
            l.shift_mix_q15.clone_from(&self.shift[i]);
            l.gate_bias_q15.clone_from(&self.gate[i]);
        }
        Ok(())
    }
}
