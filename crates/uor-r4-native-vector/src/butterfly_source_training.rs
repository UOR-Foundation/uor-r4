//! Isolated CPU research entry for address-supervised native V4 BPTT.
use super::*;
use crate::source_credit::{source_credit, SourceCredit};

pub(super) struct SourceObservation<'a> {
    served: &'a ButterflyV4FastSession,
    history: &'a [KvStepCache],
    candidate_steps: &'a [usize],
    gold_step: Option<usize>,
}

impl SourceObservation<'_> {
    pub(super) fn credit(
        &self,
        mem: &KvMemory,
        caches: &[TokenV4StepCache],
        carry: &[Vec<i32>],
        shift_hist: &[Vec<i32>],
    ) -> Result<Option<SourceCredit>> {
        let c = caches
            .last()
            .and_then(|t| t.kv.as_ref())
            .ok_or_else(|| invalid("no native source training cache"))?;
        let s = self
            .served
            .kv_last
            .as_ref()
            .ok_or_else(|| invalid("no served source cache"))?;
        if mem != &self.served.kv_mem
            || carry != self.served.carry
            || shift_hist != self.served.shift_hist
            || c != s
            || !caches
                .iter()
                .map(|t| t.kv.as_ref())
                .eq(self.history.iter().map(Some))
        {
            return Err(invalid("source train/serve state mismatch"));
        }
        if self.candidate_steps.windows(2).any(|w| w[0] >= w[1]) {
            return Err(invalid("source steps must be strictly increasing"));
        }
        let entries: Vec<_> = (mem.start..mem.keys.len())
            .filter(|&e| {
                self.candidate_steps
                    .binary_search(&mem.entry_step[e])
                    .is_ok()
            })
            .collect();
        if entries.len() != self.candidate_steps.len() || entries.len() < 2 {
            return Err(invalid(
                "source candidate missing from visible native memory",
            ));
        }
        self.gold_step
            .map(|step| {
                let i = self
                    .candidate_steps
                    .binary_search(&step)
                    .map_err(|_| invalid("gold not in source"))?;
                source_credit(mem, c, entries[i], &entries)
            })
            .transpose()
    }
}

impl ButterflyV4Model {
    /// Add final-boundary source-address adjoints to the existing native BPTT path.
    /// The ordinary next-token loss is masked at every step. An absent gold supplies no adjoint.
    /// `grad.g_kv.trunk` controls propagation into the recurrent layers, as in token training.
    pub fn accumulate_research_source_grad(
        &self,
        prompt: &[u16],
        candidate_steps: &[usize],
        gold_step: Option<usize>,
        served: &ButterflyV4FastSession,
        history: &[KvStepCache],
        grad: &mut ButterflyV4Grad,
    ) -> Result<(u64, u64)> {
        if prompt.is_empty() || served.tokens_seen != prompt.len() as u64 {
            return Err(invalid("source observation must cover the complete prompt"));
        }
        // Existing next-token BPTT forwards all but the last ID. The appended ID is
        // never forwarded or supervised and enables the final prompt step to participate.
        let mut tokens = prompt.to_vec();
        tokens.push(0);
        let mask = vec![0; tokens.len()];
        let rows = if self.has_lookback() {
            lookback_rows_for_stream(&tokens, self.cfg.vocab)
        } else {
            Vec::new()
        };
        let ctx = if self.has_context_rows() {
            crate::butterfly_context_rows::context_rows_for_stream(&tokens)
        } else {
            Vec::new()
        };
        let mut state = self.new_session();
        self.accumulate_sequence_grad_inner(
            &tokens,
            &mask,
            &rows,
            &ctx,
            &mut state.carry,
            &mut state.shift_hist,
            false,
            0,
            grad,
            Some(&SourceObservation {
                served,
                history,
                candidate_steps,
                gold_step,
            }),
            false,
            None,
            crate::prediction_competition::PredictionCreditMode::Combined,
            None,
            None,
        )
    }
}
