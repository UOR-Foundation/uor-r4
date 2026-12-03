//! S36 research-only prediction-driven surrogate source score adjoints.
//! This changes backward ONLY; all model serving and sparse forward stay original.
//! Never uses a gold source address, source span, actor boundary, or value label.
use crate::butterfly_kvread::{
    kv_backward_step, KvBackState, KvCopyGrad, KvMemory, KvRead, KvReadGrad, KvStepCache,
    KV_KEY_DIM, KV_SCORE_SHIFT,
};
use crate::butterfly_rotor::ACT_CLAMP;
use crate::{Error, Result};

/// Fixed Q12 surrogate score-adjoint gain, selected before S36 model execution.
/// This is NOT the exact derivative of Q15 sparsemax or top-k.
pub const PREDICTION_COMPETITION_UPSCALE_Q12: i64 = 4096;

fn invalid(s: &str) -> Error {
    Error::Invalid(s.to_owned())
}

fn rounded_shift(v: i128, shift: u32) -> i64 {
    ((v + (1i128 << (shift - 1))) >> shift).clamp(i128::from(i64::MIN), i128::from(i64::MAX)) as i64
}

fn act(v: i64) -> i32 {
    v.clamp(-i64::from(ACT_CLAMP), i64::from(ACT_CLAMP)) as i32
}

/// Candidate-adjoint evidence before routing to query/keys. Each per-head entry is
/// a visible causal occurrence. The copy contribution routes the original
/// hierarchical coarse/fine next-token error through the same gate, without
/// requiring that the candidate was selected in the forward top-eight.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PredictionCandidateCredit {
    pub head: usize,
    pub entry: usize,
    pub selected: bool,
    pub read: i64,
    pub copy: i64,
    pub centered: i64,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PredictionCompetitionEvidence {
    pub visible: usize,
    pub off_support: usize,
    pub read_nonzero: usize,
    pub copy_nonzero: usize,
    pub centered_nonzero: usize,
    /// S42 read-only source competition evidence, not a model parameter.
    pub candidates: Vec<PredictionCandidateCredit>,
}

/// Exact original pre-mix next-token derivatives at the hierarchical outputs.
/// These are loss-derived coarse and target-cell fine adjoints, *not* labeled
/// source addresses and not values or actor annotations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PredictionCopyCredit {
    pub coarse: [i32; 64],
    pub fine: [i32; 64],
    pub target_cell: usize,
}

/// Training-only ablation switch. Does not alter original sparse forward or
/// the native on-support gradient, only S36's additional off-support surrogate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PredictionCreditMode {
    ReadOnly,
    CopyOnly,
    Combined,
}

impl PredictionCreditMode {
    pub fn read_enabled(self) -> bool {
        !matches!(self, Self::CopyOnly)
    }
    pub fn copy_enabled(self) -> bool {
        !matches!(self, Self::ReadOnly)
    }
}

/// Inject the same extrapolated candidate score gradient through native
/// query/key butterfly projections. Exact native backward still handles
/// residual, copy gate, value, and all original on-support terms.
#[allow(clippy::too_many_arguments)]
pub fn kv_backward_step_prediction_competition(
    kv: &KvRead,
    mem: &KvMemory,
    cache: &KvStepCache,
    dx: &mut [i32],
    copy: Option<&KvCopyGrad>,
    st: &mut KvBackState,
    grad: &mut KvReadGrad,
    vocab_perm: &[u16],
    copy_credit: Option<&PredictionCopyCredit>,
    mode: PredictionCreditMode,
) -> Result<PredictionCompetitionEvidence> {
    let dim = dx.len();
    let t = cache.step;
    let heads = cache.heads();
    if dim != kv.norm_q12.len()
        || cache.q_out.len() != dim
        || mem.keys.len() != mem.values.len()
        || mem.keys.len() != mem.tokens.len()
        || mem.keys.len() != mem.entry_step.len()
        || t >= st.dc.len()
    {
        return Err(invalid(
            "prediction competition: invalid memory/parameter/target dimensions",
        ));
    }
    if let Some(c) = copy_credit {
        if c.target_cell >= 64 {
            return Err(invalid(
                "prediction competition: target coarse cell out of range",
            ));
        }
    }

    // Let original path run first, accumulating existing on-support gradients.
    // In reverse chronological BPTT the source key steps have not yet run.
    let original_dx = dx.to_vec();
    kv_backward_step(kv, mem, cache, dx, copy, st, grad)?;

    if mem.start == mem.keys.len() {
        return Ok(PredictionCompetitionEvidence::default());
    }
    if heads * KV_KEY_DIM > dim {
        return Err(invalid(
            "prediction competition: insufficient projected head dimensions",
        ));
    }

    // Q15 residual-read adjoint uses identical rounding and gain as original KV backward.
    // Gather original per-head copy dp where the current forward did not use cursor votes.
    let mut dr = vec![0i32; dim];
    for d in 0..dim {
        dr[d] = rounded_shift(
            i128::from(original_dx[d]) * i128::from(kv.o_gain_q12[d]),
            12,
        )
        .clamp(-i64::from(ACT_CLAMP), i64::from(ACT_CLAMP)) as i32;
    }

    // Defer clamping until every candidate has contributed; otherwise the
    // entry iteration order can itself alter the surrogate's query adjoint.
    let mut dq_wide = vec![0i128; dim];
    let mut stats = PredictionCompetitionEvidence::default();
    if st.dc_x.len() != heads - 1 {
        return Err(invalid(
            "prediction competition: native key-adjoint head dimension mismatch",
        ));
    }

    for h in 0..heads {
        let (picked, _, _, gate, _, cursor) = cache.head(h);
        let mut credits = Vec::with_capacity(mem.keys.len() - mem.start);
        let mut acc = 0i128;
        let mut head_read_nonzero = 0usize;
        let mut head_copy_nonzero = 0usize;
        for e in mem.start..mem.keys.len() {
            // The sequence's final memory also contains future entries, which
            // must never compete at an earlier query step.
            if mem.entry_step[e] > t {
                continue;
            }
            // Read pathway: derivative of the candidate's counterfactual Q15
            // weight through the same residual value projection.
            let mut dot = 0i128;
            for (g, u) in dr.iter().zip(&mem.values[e]) {
                dot += i128::from(*g) * i128::from(*u);
            }
            let read = if mode.read_enabled() {
                rounded_shift(dot, 15)
            } else {
                0
            };

            // Original hierarchical coarse/fine copy-head loss supplies
            // dL/d(copy vote) for a *counterfactual* unselected occurrence.
            // A copy cursor doesn't depend on current scores, so block this.
            let copy_credit = if mode.copy_enabled() && cursor.is_empty() {
                if let Some(c) = copy_credit {
                    let token = usize::from(mem.tokens[e]);
                    let slot = usize::from(*vocab_perm.get(token).ok_or_else(|| {
                        invalid("prediction competition: memory token outside vocabulary")
                    })?);
                    let coarse = slot / 64;
                    let c_part = rounded_shift(i128::from(c.coarse[coarse]) * i128::from(gate), 15);
                    let f_part = if coarse == c.target_cell {
                        rounded_shift(i128::from(c.fine[slot % 64]) * i128::from(gate), 15)
                    } else {
                        0
                    };
                    c_part.saturating_add(f_part)
                } else {
                    0
                }
            } else {
                0
            };

            head_read_nonzero += usize::from(read != 0);
            head_copy_nonzero += usize::from(copy_credit != 0);
            let v = i128::from(read) + i128::from(copy_credit);
            credits.push((e, v, read, copy_credit));
            acc += v;
        }
        stats.visible += credits.len();
        stats.off_support += credits.iter().filter(|(e, _, _, _)| !picked.contains(e)).count();
        stats.read_nonzero += head_read_nonzero;
        stats.copy_nonzero += head_copy_nonzero;
        if credits.is_empty() {
            continue;
        }
        let mean = acc.div_euclid(credits.len() as i128);
        let q = &cache.q_out[h * KV_KEY_DIM..(h + 1) * KV_KEY_DIM];
        for (e, credit, read, copy_credit) in credits {
            let centered = credit - mean;
            stats.candidates.push(PredictionCandidateCredit {
                head: h,
                entry: e,
                selected: picked.contains(&e),
                read,
                copy: copy_credit,
                centered: centered.clamp(i128::from(i64::MIN), i128::from(i64::MAX)) as i64,
            });
            let dz = centered * i128::from(PREDICTION_COMPETITION_UPSCALE_Q12);
            if dz == 0 {
                continue;
            }
            stats.centered_nonzero += 1;
            let key_step = mem.entry_step[e]
                .checked_sub(1)
                .ok_or_else(|| invalid("prediction competition: invalid source key lag"))?;
            if key_step >= t || key_step >= st.dc.len() {
                return Err(invalid("prediction competition: key outside causal past"));
            }
            let key = mem.key(h, e);
            let dc = if h == 0 {
                &mut st.dc[key_step]
            } else {
                &mut st.dc_x[h - 1][key_step]
            };
            for d in 0..KV_KEY_DIM {
                let qpart = rounded_shift(dz * i128::from(key[d]), KV_SCORE_SHIFT);
                let kpart = rounded_shift(dz * i128::from(q[d]), KV_SCORE_SHIFT);
                let pos = h * KV_KEY_DIM + d;
                dq_wide[pos] += i128::from(qpart);
                dc[d] = dc[d].saturating_add(kpart);
            }
        }
    }

    let dq_full = dq_wide
        .iter()
        .map(|&x| act(x.clamp(i128::from(i64::MIN), i128::from(i64::MAX)) as i64))
        .collect::<Vec<_>>();
    let dn_q = kv
        .wq
        .backward(&cache.q_out, &cache.q_zmid, &dq_full, &mut grad.wq)?;
    if grad.trunk {
        let dq_trunk = crate::butterfly_rotor_v3::rmsnorm_backward_fast_q15(
            &cache.x_trunk,
            &kv.norm_q12,
            cache.rms,
            &dn_q,
            &mut grad.norm,
        );
        for (x, add) in dx.iter_mut().zip(dq_trunk) {
            *x = act(i64::from(*x) + i64::from(add));
        }
    }
    Ok(stats)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::butterfly_kvread::{kv_forward, KvCopyGate};

    fn fixture() -> (KvRead, KvMemory, KvStepCache, Vec<u16>) {
        let dim = 64;
        let mut kv = KvRead::new_seeded(dim, 36).unwrap();
        kv.copy = Some(KvCopyGate::new(dim));
        kv.o_gain_q12.fill(0); // isolate prediction-copy credit
        let mut mem = KvMemory::default();
        let mut last = None;
        // Thirteen tokens yield twelve actual memory entries, so top-eight
        // really does exclude a causal candidate in this unit fixture.
        for t in 0..13 {
            let token = if t % 2 == 0 {
                10 + t as u16
            } else {
                70 + t as u16
            };
            let mut x = (0..dim)
                .map(|d| 300 + d as i32 * 23 + t as i32 * 101)
                .collect::<Vec<_>>();
            let embedding = (0..dim)
                .map(|d| 100 + d as i16 * 3 + t as i16 * 7)
                .collect::<Vec<_>>();
            last = Some(kv_forward(&kv, &mut mem, &mut x, &embedding, token).unwrap());
        }
        let vocab_perm = (0..256).map(|i| i as u16).collect();
        (kv, mem, last.unwrap(), vocab_perm)
    }

    fn projection(g: &KvReadGrad) -> Vec<i64> {
        let mut v = g.wq.b_in.clone();
        v.extend(&g.wq.diag_q12);
        v.extend(&g.wq.b_out);
        v.extend(&g.wk.b_in);
        v.extend(&g.wk.diag_q12);
        v.extend(&g.wk.b_out);
        v
    }

    #[test]
    fn prediction_copy_credit_reaches_off_support_keys_without_source_addresses() {
        let (kv, mem, cache, perm) = fixture();
        let mut first = PredictionCopyCredit {
            coarse: [0; 64],
            fine: [0; 64],
            target_cell: 0,
        };
        first.coarse[0] = 2048;
        first.coarse[1] = -2048;
        let mut swapped = first.clone();
        swapped.coarse[0] = -2048;
        swapped.coarse[1] = 2048;
        let mut gradients = Vec::new();
        for label in [&first, &swapped] {
            let mut dx = vec![0; 64];
            let mut st = KvBackState::new(mem.steps, 64);
            let mut g = KvReadGrad::zeros_for(&kv);
            let ev = kv_backward_step_prediction_competition(
                &kv,
                &mem,
                &cache,
                &mut dx,
                None,
                &mut st,
                &mut g,
                &perm,
                Some(label),
                PredictionCreditMode::Combined,
            )
            .unwrap();
            assert!(ev.off_support > 0);
            assert!(ev.copy_nonzero > 0);
            assert_eq!(ev.read_nonzero, 0); // read output gain disabled
            assert!(ev.centered_nonzero > 0);
            assert!(st.dc.iter().any(|row| row.iter().any(|&x| x != 0)));
            gradients.push(projection(&g));
        }
        assert_ne!(gradients[0], gradients[1]);
        assert!(gradients[0].iter().any(|&x| x != 0));
    }

    #[test]
    fn no_prediction_read_or_copy_signal_leaves_geometry_unmodified() {
        let (kv, mem, cache, perm) = fixture();
        let mut dx = vec![0; 64];
        let mut st = KvBackState::new(mem.steps, 64);
        let mut grad = KvReadGrad::zeros_for(&kv);
        let ev = kv_backward_step_prediction_competition(
            &kv,
            &mem,
            &cache,
            &mut dx,
            None,
            &mut st,
            &mut grad,
            &perm,
            None,
            PredictionCreditMode::Combined,
        )
        .unwrap();
        assert_eq!(ev.centered_nonzero, 0);
        assert_eq!(ev.read_nonzero, 0);
        assert_eq!(ev.copy_nonzero, 0);
        assert!(projection(&grad).iter().all(|&x| x == 0));
    }
}
