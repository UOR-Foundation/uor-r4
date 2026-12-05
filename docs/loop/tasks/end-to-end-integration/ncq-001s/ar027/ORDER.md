# AR-027: native integer geometric relation transport, implementation and falsification

**Frozen Dec 5 2026 before source change or experiment.** Work in clean origin/main branch at f933fa1a93819f93ac1288d8fac4746e249e2d5b. Shared dirty research worktree is protected. The original model, serialization, S21 TEST and original next-BPE objective must stay canonical. No transformer, softmax, dense runtime matrix multiply, float optimizer, or physical gold source-address oracle.

## Hypothesis and first bounded native mechanism

The original causal KV writer/reader is missing a learned geometry that conditions relational memory selection. Introduce an opt-in 64D pairwise fixed-point rotation (32 independent 2-coordinate Givens operators) after the original native learned Q and K projection and before causal physical KV scoring, writer key commit and sparsemax/copy. All 64 dimensions retained. Writer transports key by negative angle, reader transports query by positive angle; context-dependent state is provided by original learned WQ/WK, while learned transport angles are global parameters (not yet a full relation model). Rotations use Q15 integer multiply, i64 accumulations, explicit rounding and clamp. Identity theta zero must be exact, not merely almost identity. Do not claim this globally shared operator is sufficient for semantic binding. Same angles apply for all previous-key entries and current query; no changing past memory when a later actor query changes.

Both native reference and prepared serving call the same kv_forward seam. Research-only opt-in angle configuration must affect BOTH paths and preserve prepared/reference equality at EVERY token, exact one-step physical writer lag, causal visibility, and unchanged original model serialization. A frozen original UORBFY04 checkpoint must rehash identically. Run bounded original S49 actor fixtures and unrelated prose; never access S21 TEST.

## Training and semantic falsifier

The training signal for any learned angle must come from original true masked hierarchical next-BPE loss, not source-address labels. Derive and verify integer-safe Q/K rotation adjoints to the source read and angle gradient, with finite-difference/rounding sanity checks. If the existing native BPTT cannot be legally wired in a single iteration, report it as UNIMPLEMENTED and do not call global angles trained. Compare identity, nonzero initialized and, only if verified, actual original NTP-trained angles with matched zero / wrong-target controls. No arbitrary choice by which source key is correct.

Strict actual native generation and physical key identity across reciprocal actor questions are distinct gates. Promoting requires at least 2 correct reciprocal physical SOURCE pairs, one real correct second-presented native BPE and one generated complete reciprocal episode, with original ordinary masked next-BPE loss no worse than matched zero. Otherwise FAIL. Any improvement in raw physical scores with no native generated token is an unqualified exploratory proxy only.

## Evidence and integration

Before source code, commit this ORDER. Before model inference, commit executable. Run targeted core/reference+prepared tests and independent saved-only score/metadata audit. Keep original source/model hashes and negative controls. Publish clean direct-to-origin/main PR with protected auto-merge when checks green, no bypass; research code may be added safely but never a failed model/promoted serving change. No original checkpoint overwrite.
