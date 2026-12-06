//! Training-only original-occurrence hinge adjoints for the V4 integer sparse read.
//! No model update, serving change, or language-retrieval qualification.
use crate::butterfly_kvread::{
    kv_backward_step, kv_score, KvBackState, KvCopyGrad, KvMemory, KvRead, KvReadGrad, KvStepCache,
    KV_KEY_DIM, KV_SCORE_SHIFT,
};
use crate::{Error, Result};

pub const SOURCE_CREDIT_MARGIN: i64 = 1024;
/// Fixed Q12 scale before round-shift; avoids near-zero gradients at typical Q15 activations.
/// It scales a dot-score surrogate, not the exact derivative of integer rounding.
pub const SOURCE_CREDIT_UPSCALE_Q12: i64 = 4096;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceCredit {
    pub gold_entry: usize,
    pub rival_entry: usize,
    pub gold_step: usize,
    pub rival_step: usize,
    pub gold_key_step: usize,
    pub rival_key_step: usize,
    pub loss: i64,
    pub query_grad: [i32; KV_KEY_DIM],
    pub gold_key_grad: [i32; KV_KEY_DIM],
    pub rival_key_grad: [i32; KV_KEY_DIM],
}

fn invalid(s: &str) -> Error {
    Error::Invalid(s.to_owned())
}

fn rs18(v: i64) -> i32 {
    ((v.saturating_mul(SOURCE_CREDIT_UPSCALE_Q12) + (1i64 << (KV_SCORE_SHIFT - 1)))
        >> KV_SCORE_SHIFT)
        .clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
}

/// Training-only original occurrence credit. Candidate entries are absolute,
/// strictly increasing, and must come from one causal visible passage.
pub fn source_credit(
    mem: &KvMemory,
    cache: &KvStepCache,
    gold_entry: usize,
    source_entries: &[usize],
) -> Result<SourceCredit> {
    let len = mem.keys.len();
    if cache.q_out.len() < KV_KEY_DIM
        || mem.values.len() != len
        || mem.tokens.len() != len
        || mem.entry_step.len() != len
        || source_entries.len() < 2
    {
        return Err(invalid(
            "source credit: malformed memory, query, or candidate set",
        ));
    }
    if gold_entry < mem.start || gold_entry >= len {
        return Err(invalid("source credit: gold entry absent or BOS-hidden"));
    }
    if cache.step >= mem.steps
        || mem.entry_step[gold_entry] == 0
        || mem.entry_step[gold_entry] >= cache.step
    {
        return Err(invalid("source credit: future or current gold source"));
    }
    let mut previous = None;
    for &e in source_entries {
        if e < mem.start || e >= len || mem.entry_step[e] == 0 || mem.entry_step[e] >= cache.step {
            return Err(invalid("source credit: candidate not visible past source"));
        }
        if previous.is_some_and(|p| e <= p) {
            return Err(invalid(
                "source credit: candidate indices must strictly increase",
            ));
        }
        previous = Some(e);
    }
    if !source_entries.contains(&gold_entry) {
        return Err(invalid(
            "source credit: labeled occurrence missing from candidate source",
        ));
    }
    let q: &[i32; KV_KEY_DIM] = cache.q_out[..KV_KEY_DIM]
        .try_into()
        .map_err(|_| invalid("source credit: invalid query coordinates"))?;
    let mut rival = None;
    let mut best = i32::MIN;
    for &e in source_entries {
        if e == gold_entry {
            continue;
        }
        let score = kv_score(q, &mem.keys[e]);
        if rival.is_none() || score > best {
            rival = Some(e);
            best = score;
        }
    }
    let rival_entry = rival.ok_or_else(|| invalid("source credit: sole candidate"))?;
    if mem.entry_step[rival_entry] == mem.entry_step[gold_entry] {
        return Err(invalid("source credit: duplicate source step"));
    }
    let gold_score = kv_score(q, &mem.keys[gold_entry]);
    let loss = (SOURCE_CREDIT_MARGIN + i64::from(best) - i64::from(gold_score)).max(0);
    let mut query_grad = [0; KV_KEY_DIM];
    let mut gold_key_grad = [0; KV_KEY_DIM];
    let mut rival_key_grad = [0; KV_KEY_DIM];
    if loss > 0 {
        for d in 0..KV_KEY_DIM {
            query_grad[d] =
                rs18(i64::from(mem.keys[rival_entry][d]) - i64::from(mem.keys[gold_entry][d]));
            gold_key_grad[d] = rs18(-i64::from(q[d]));
            rival_key_grad[d] = rs18(i64::from(q[d]));
        }
    }
    let gold_step = mem.entry_step[gold_entry];
    let rival_step = mem.entry_step[rival_entry];
    Ok(SourceCredit {
        gold_entry,
        rival_entry,
        gold_step,
        rival_step,
        gold_key_step: gold_step - 1,
        rival_key_step: rival_step - 1,
        loss,
        query_grad,
        gold_key_grad,
        rival_key_grad,
    })
}

/// Route source-key credit to its actual previous source token step.
/// This mutates caller-owned adjoints only; no optimizer or serving change.
pub fn route_source_credit(
    credit: &SourceCredit,
    cache: &KvStepCache,
    state: &mut KvBackState,
) -> Result<()> {
    if credit.gold_key_step >= cache.step
        || credit.rival_key_step >= cache.step
        || cache.step >= state.dc.len()
        || credit.gold_key_step >= state.dc.len()
        || credit.rival_key_step >= state.dc.len()
    {
        return Err(invalid("source credit: key lag outside sequence"));
    }
    for d in 0..KV_KEY_DIM {
        state.dc[credit.gold_key_step][d] =
            state.dc[credit.gold_key_step][d].saturating_add(i64::from(credit.gold_key_grad[d]));
        state.dc[credit.rival_key_step][d] =
            state.dc[credit.rival_key_step][d].saturating_add(i64::from(credit.rival_key_grad[d]));
    }
    Ok(())
}

/// Verify gradients can flow into real native butterfly query and key weights.
/// prior caches must be actual native steps, not artificial projected vectors.
pub fn project_source_credit(
    kv: &KvRead,
    credit: &SourceCredit,
    query_cache: &KvStepCache,
    gold_prior: &KvStepCache,
    rival_prior: &KvStepCache,
    grad: &mut KvReadGrad,
) -> Result<()> {
    let dim = kv.norm_q12.len();
    if dim < KV_KEY_DIM
        || query_cache.step <= credit.gold_key_step
        || query_cache.step <= credit.rival_key_step
        || gold_prior.step != credit.gold_key_step
        || rival_prior.step != credit.rival_key_step
        || query_cache.q_out.len() != dim
        || query_cache.q_zmid.len() != dim
        || gold_prior.c_out.len() != dim
        || gold_prior.c_zmid.len() != dim
        || rival_prior.c_out.len() != dim
        || rival_prior.c_zmid.len() != dim
    {
        return Err(invalid(
            "source credit: cached projection step/shape mismatch",
        ));
    }
    let mut q = vec![0; dim];
    let mut g = vec![0; dim];
    let mut r = vec![0; dim];
    q[..KV_KEY_DIM].copy_from_slice(&credit.query_grad);
    g[..KV_KEY_DIM].copy_from_slice(&credit.gold_key_grad);
    r[..KV_KEY_DIM].copy_from_slice(&credit.rival_key_grad);
    kv.wq
        .backward(&query_cache.q_out, &query_cache.q_zmid, &q, &mut grad.wq)?;
    kv.wk
        .backward(&gold_prior.c_out, &gold_prior.c_zmid, &g, &mut grad.wk)?;
    kv.wk
        .backward(&rival_prior.c_out, &rival_prior.c_zmid, &r, &mut grad.wk)?;
    Ok(())
}

/// Training-only variant of one native V4 reverse step.
/// Without a source label this calls the original kv_backward_step unchanged.
/// With source credit at the final query step, key adjoints are stored at
/// the preceding source-key positions and consumed by earlier native steps.
/// Query credit uses the existing butterfly projection backward.
///
/// No optimizer update is performed. The caller must supply a gold address
/// only at training time and process the original native caches in reverse.
pub fn kv_backward_step_with_source_credit(
    kv: &KvRead,
    mem: &KvMemory,
    cache: &KvStepCache,
    dx: &mut [i32],
    copy: Option<&KvCopyGrad>,
    state: &mut KvBackState,
    grad: &mut KvReadGrad,
    credit: Option<&SourceCredit>,
) -> Result<()> {
    if credit.is_some() && cache.heads() > 1 {
        return Err(invalid("source credit: the read has more than one head (claude-474)"));
    }
    if let Some(c) = credit {
        if cache.q_out.len() != kv.norm_q12.len()
            || cache.q_zmid.len() != kv.norm_q12.len()
            || dx.len() != kv.norm_q12.len()
        {
            return Err(invalid("source credit: query projection shape mismatch"));
        }
        route_source_credit(c, cache, state)?;
    }
    kv_backward_step(kv, mem, cache, dx, copy, state, grad)?;
    if let Some(c) = credit {
        let mut q = vec![0; kv.norm_q12.len()];
        q[..KV_KEY_DIM].copy_from_slice(&c.query_grad);
        let dn = kv
            .wq
            .backward(&cache.q_out, &cache.q_zmid, &q, &mut grad.wq)?;
        if grad.trunk {
            let dq_trunk = crate::butterfly_rotor_v3::rmsnorm_backward_fast_q15(
                &cache.x_trunk,
                &kv.norm_q12,
                cache.rms,
                &dn,
                &mut grad.norm,
            );
            if dq_trunk.len() != dx.len() {
                return Err(invalid("source credit: trunk gradient shape mismatch"));
            }
            for (x, add) in dx.iter_mut().zip(dq_trunk) {
                *x = (i64::from(*x) + i64::from(add)).clamp(
                    -i64::from(crate::butterfly_rotor::ACT_CLAMP),
                    i64::from(crate::butterfly_rotor::ACT_CLAMP),
                ) as i32;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> (KvMemory, KvStepCache) {
        let mut mem = KvMemory::default();
        for t in 0..4 {
            let mut k = [0; KV_KEY_DIM];
            k[0] = (t as i32 + 1) * (1 << 18);
            mem.keys.push(k);
            mem.values.push(vec![0; KV_KEY_DIM]);
            mem.tokens.push((20 + t) as u16);
            mem.entry_step.push(t + 1);
        }
        mem.steps = 6;
        let cache = KvStepCache {
            step: 5,
            x_trunk: vec![0; KV_KEY_DIM],
            n: vec![0; KV_KEY_DIM],
            rms: 1,
            q_out: vec![1 << 18; KV_KEY_DIM],
            q_zmid: vec![0; KV_KEY_DIM],
            c_out: vec![0; KV_KEY_DIM],
            c_zmid: vec![0; KV_KEY_DIM],
            relation_raw_q: None,
            relation_raw_c: None,
            u_out: vec![0; KV_KEY_DIM],
            u_zmid: vec![0; KV_KEY_DIM],
            picked: vec![3],
            z: vec![4 << 18],
            p: vec![32768],
            support: 1,
            r: vec![0; KV_KEY_DIM],
            g: 0,
            g_pre: 0,
            cursor: vec![],
            extra: vec![],
            residual: true,
        };
        (mem, cache)
    }
    #[test]
    fn off_support_gold_is_creditable_and_key_step_is_previous() {
        let (mem, cache) = fixture();
        let c = source_credit(&mem, &cache, 0, &[0, 1, 2, 3]).unwrap();
        assert!(c.loss > 0);
        assert_eq!(c.rival_entry, 3);
        assert_eq!(c.gold_step, 1);
        assert_eq!(c.gold_key_step, 0);
        assert_eq!(c.rival_step, 4);
        assert_eq!(c.rival_key_step, 3);
        assert!(c.query_grad[0] > 0);
        assert!(c.gold_key_grad[0] < 0);
        let mut state = KvBackState::new(6, KV_KEY_DIM);
        route_source_credit(&c, &cache, &mut state).unwrap();
        assert!(state.dc[0][0] < 0 && state.dc[3][0] > 0);
        assert_eq!(state.dc[1][0], 0);
        assert_eq!(state.dc[4][0], 0);
    }
    #[test]
    fn reject_hidden_absent_future_and_invalid_candidates() {
        let (mut mem, cache) = fixture();
        assert!(source_credit(&mem, &cache, 4, &[0, 1, 2, 3]).is_err());
        assert!(source_credit(&mem, &cache, 0, &[1, 2, 3]).is_err());
        assert!(source_credit(&mem, &cache, 0, &[0, 0]).is_err());
        assert!(source_credit(&mem, &cache, 0, &[0]).is_err());
        mem.start = 1;
        assert!(source_credit(&mem, &cache, 0, &[0, 1, 2, 3]).is_err());
        mem.start = 0;
        mem.entry_step[0] = 5;
        assert!(source_credit(&mem, &cache, 0, &[0, 1, 2, 3]).is_err());
    }
    #[test]
    fn no_hinge_loss_means_no_gradient_swapped_label_changes_direction() {
        let (mem, cache) = fixture();
        let top = source_credit(&mem, &cache, 3, &[0, 1, 2, 3]).unwrap();
        assert_eq!(top.loss, 0);
        assert_eq!(top.query_grad, [0; KV_KEY_DIM]);
        assert_eq!(top.gold_key_grad, [0; KV_KEY_DIM]);
        let low = source_credit(&mem, &cache, 0, &[0, 1, 2, 3]).unwrap();
        assert!(low.loss > 0);
        assert_ne!(low.query_grad, top.query_grad);
    }
    #[test]
    fn zero_query_has_bounded_query_but_zero_key_adjoint() {
        let (mem, mut cache) = fixture();
        cache.q_out.fill(0);
        let c = source_credit(&mem, &cache, 0, &[0, 1]).unwrap();
        assert_eq!(c.loss, SOURCE_CREDIT_MARGIN);
        assert_ne!(c.query_grad[0], 0);
        assert_eq!(c.gold_key_grad, [0; KV_KEY_DIM]);
        assert_eq!(c.rival_key_grad, [0; KV_KEY_DIM]);
    }

    #[test]
    fn reciprocal_hinges_use_the_other_fact_even_when_a_distractor_scores_higher() {
        let (mut mem, mut question_a) = fixture();
        mem.keys[0][0] = 1 << 14;
        mem.keys[1][0] = -(1 << 14);
        question_a.q_out.fill(0);
        question_a.q_out[0] = 1 << 14;
        let mut question_b = question_a.clone();
        question_b.q_out[0] = 1 << 12;

        // The actual integer margins are +2048 and -512. Their positive sum
        // must not cancel the hinge on the question that selects the wrong fact.
        let pair = [0, 1];
        let correct_a = source_credit(&mem, &question_a, 0, &pair).unwrap();
        let correct_b = source_credit(&mem, &question_b, 1, &pair).unwrap();
        assert_eq!((correct_a.rival_entry, correct_b.rival_entry), (1, 0));
        assert_eq!((correct_a.loss, correct_b.loss), (0, 1536));
        assert_eq!(correct_a.query_grad, [0; KV_KEY_DIM]);
        assert!(correct_b.query_grad[0] > 0);

        let exchanged_a = source_credit(&mem, &question_a, 1, &pair).unwrap();
        let exchanged_b = source_credit(&mem, &question_b, 0, &pair).unwrap();
        assert_eq!((exchanged_a.loss, exchanged_b.loss), (3072, 512));
        assert_eq!(exchanged_b.query_grad[0], -correct_b.query_grad[0]);
        let all_sources = source_credit(&mem, &question_a, 0, &[0, 1, 2, 3]).unwrap();
        assert_eq!(all_sources.rival_entry, 3);
        assert!(all_sources.loss > correct_a.loss);
    }
}
