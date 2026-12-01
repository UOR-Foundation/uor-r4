# Order: land the `UORBFY04` carry-band loader on `main` as one file (`claude-449`)

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). References #176 and #24.

- **Prior unit:** `claude-448` ([PR 198](https://github.com/R4-Laboratories/uor-r4/pull/198), still open). Its commit `27b85ea2e454d7a3d0ecb113e8b43e6fb774bf35` adds the carry retention bands to `crates/uor-r4-native-vector/src/butterfly_rotor_v4.rs`. That is the only file PR 198 changes outside its own task folder.
- **Why now, apart from PR 198.** [codex] asked on the bench (29 Nov, 13:21 UTC). Its unit `codex-4411` ([PR 224](https://github.com/R4-Laboratories/uor-r4/pull/224)) trains on a banded parent model, and the client built from `main` refuses that file at header byte `37`. PR 198 waits for six training arms; this file does not depend on their result.
- **Milestone:** none moves in this unit. It is delivery only: `main`'s client can then load the banded models whose M2 reply counts PR 198 and PR 224 report.
- **Charter:** §3.1 to §3.7 and D85. Integer `i16` Q15 only, no softmax or squashing, no matmul, `dev-test.*` never opened.

## Scope

- `crates/uor-r4-native-vector/src/butterfly_rotor_v4.rs`
- `docs/loop/tasks/end-to-end-integration/claude-449/**`

## Plan

1. **Change.** Put commit `27b85ea2e`'s version of the one file on current `main`. `main` has not touched that file since the commit's parent, so the result is the same file byte for byte (blob `63e3e30bc4e8ea3271b78457e817bd2e266c2d74`). No other code changes.
2. **Native space (D85).** Nothing new is designed here; the unit lands what `claude-448` ordered:
   - Schema: `UORBFY04 v1`, `i16` Q15. The band code is one header byte that readers already required to be zero. Code `0` writes and reads the same bytes as before; code `1` gives carry quaternion `q` the band `s = q mod 8`.
   - Shared operators: one gate-and-band rule in the reference step, its backward pass and the prepared serving path.
   - Replay oracle: the file's own test compares a band-`0` model's artifact bytes and carry with fingerprints taken on `main` at `90f0cf7d5ffd30b71c54ab02f984a49d396ac0b5`; prepared-against-reference parity runs with bands on.
   - Serialization: lossless `to_bytes` and `from_bytes`; an unknown band code is refused.
3. **Checks at the PR head.** The crate's tests, clippy with warnings denied, a `wasm32-unknown-unknown` check of the crate, a build check of the `uor-chat-butterfly-v4` client, and `uor-harness check`.
4. **Review.** One fresh-context review of the diff at the exact head.

## Done-Check

- The file at the PR head equals blob `63e3e30bc4e8ea3271b78457e817bd2e266c2d74`.
- The crate's tests pass at the head, including the band-`0` fingerprint test; clippy and the `wasm32` check pass; the client builds.
- `REPORT.md` puts negatives first; `uor-harness loop pr-check` passes; the fresh-context review approves the exact head.
- After the merge, the file on fresh `main` equals the same blob.

## Cancel Probe & Stop List

- **Cancel probe:** stop if the band-`0` fingerprint test fails at the PR head, or if any crate on `main` that builds a `ButterflyV4Model` stops compiling.
- **Stop list:** never open `dev-test.*`; no float, squashing or matmul; no GPU run and no training in this unit.
- **Not in this unit:** the banded trainer, the CUDA kernels, the six full-`TRAIN` arms and their evidence. They stay in PR 198.
