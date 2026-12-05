# ORDER: end-to-end-integration, claude-497 (workstream E, unit E3: prepared attention ButterflyLinear projections)

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). Workstream E (D95, owner 5 Dec 15:27Z). PM coordinator brief 5 Dec 15:43Z. Follows claude-496 (E2). Not a bar, status or scope change.

## Measured before this ORDER (Wick 9950X, core 12, 5 Dec)

Attention Q/K/V/O run `ButterflyLinear::forward` → `LiftingButterfly::forward_inplace` (`butterfly_rotor.rs:278`), which recomputes `givens_beta_q15` (an i64 divide) per pair per call. The trunk already serves through `PreparedButterflyV4::from_lifting` (antigravity-6). Share of serve step at ctx 512: 19.4% generic build, about 44% native.

## Design

`ButterflyV4Prepared` builds, from an immutable `&ButterflyV4Model`, a prepared projection per attention layer: `b_in`/`b_out` as `PreparedButterflyV4` plus the Q12 diagonal applied with the reference's own i64-clamp `round_shift_q12` (not the trunk's i32 helper). The serve path calls it instead of `ButterflyLinear::forward`. Training, `step`, backward and CUDA are untouched. D85: this is a cached-coefficient form of the same operator; the equivalence is pinned by tests that run in the normal `cargo test`, as for the trunk.

## Cancel probe (run first)

Test: prepared projection vs `ButterflyLinear::forward(..).0`, end to end, on all four projections at the attention dims, with:
- the real shears from `stage4.uorbfy04` and synthetic shear sets (all +32767, all −32767, all `i16::MIN`, all zero, alternating extremes);
- 10^5 random vectors, plus edge vectors with entries in {ACT_CLAMP−1, ACT_CLAMP, ACT_CLAMP+1, 2^30, i32::MAX, i32::MIN}, single spikes, and norm2 just either side of `SAFE_NORM2`.

Assert `stages <= 12` for the attention dims. A difference is class `instrument/implementation` (same arithmetic by construction): route the offending inputs to the exact reference path once. Cancel only if no routing that keeps a gain reaches parity.

## Gates (done when, all `host`)

1. **Parity:** eval digest `b29b03cf…6286` unchanged (64 prompts, 35,968 positions) on Wick at each E2 level (forced, printed) and on the M1. The kit's fail-closed 16-token `Prepared == step` check passes; `bench-cpu` replay_diffs 0. Add a test that `step_greedy` per-token hidden states equal `ButterflyV4Model::step` on stage4 prompts. Add a staleness test: change one attention shear in the model, require a rebuilt `Prepared` to follow it.
2. **Speed:** baseline = the E2 build at main's head before this PR. Same session, 5 A/B pairs, core 12, level named per host (Wick: v4 auto). PASS at ≥ 1.15× median serve tok/s on that build. Generic-build numbers reported beside. Below 1.15×: keep only if not slower (median ≥ baseline − max(spread, 1%)); slower means revert.
3. **M1:** decode tok/s at ctx 512 before and after, back to back.
4. **WASM:** `butterfly-v4-serving` wasm32 build compiles; wasm parity if Studio serves attention checkpoints.
5. **Negative gate:** sabotage the prepared diagonal by one LSB, confirm the probe test and digest fail, restore.
6. **Tests:** `cargo test -p uor-r4-native-vector --features butterfly-research` green on Wick and M1.

## Not in scope

GPU, training or backward paths, checkpoint format, other sublayers.

## Scope

- `crates/uor-r4-native-vector/src/**`
- `docs/loop/tasks/end-to-end-integration/claude-497/**`

Cost: $0. Branch `claude/project-thread-nn04j7`, restarted from main after E2 merges.

Red team (fresh-context reviewer, 5 Dec): START WITH CHANGES; changes applied in this text (end-to-end projection test incl. the Q12 diagonal, named edge inputs and synthetic shears, staleness test, implementation-class differences, 5 A/B pairs).
