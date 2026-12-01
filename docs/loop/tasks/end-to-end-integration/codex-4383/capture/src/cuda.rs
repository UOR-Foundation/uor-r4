//! Use the original, pinned sm89 V3 compact replay ABI and recurrence.
#![allow(dead_code)]

include!("../../../codex-4360/runner/src/bin/device.rs");

pub(super) struct CaptureEngine(Engine);

impl CaptureEngine {
    pub(super) fn new(model: &ButterflyV3Model, artifact: &[u8], cubin: Vec<u8>) -> Result<Self> {
        Ok(Self(Engine::new(model, artifact, cubin)?))
    }

    pub(super) fn identity(&self) -> super::CudaIdentity {
        super::CudaIdentity {
            cubin_sha256: super::CUBIN_SHA256,
            gpu: self.0.gpu_name.clone(),
            compute_capability: self.0.gpu_cc,
        }
    }

    pub(super) fn capture<'a>(
        &self,
        prompt: &'a super::PromptMap,
        model: &ButterflyV3Model,
    ) -> Result<super::Capture<'a>> {
        let mut state = model.new_session().into();
        super::capture(prompt, |inputs| {
            state = self
                .0
                .launch(
                    model.cfg,
                    &state,
                    Request {
                        inputs,
                        steps: inputs.len(),
                        rollout: false,
                        eos: [0; 2],
                        targets: [0; 2],
                    },
                )?
                .state;
            // Engine::launch restores carry from carry_gl in ascending layer
            // order. The last layer uses the same offset as session.carry.last().
            super::CommittedState::project(&state.carry, &state.shift_hist, state.tokens_seen)
        })
    }
}
