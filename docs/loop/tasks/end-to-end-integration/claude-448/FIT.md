# Test fitness review: `UORBFY04` carry retention bands, two arms (`claude-448`)

- **Reviewers:** fresh-context `[claude]` review subagents, one new agent per round. Each saw the sheet, the charter text quoted to it and the exact commits; none saw the plan. A fresh-context subagent counts as non-author (CHARTER §4.5).
- **Date:** 2026-11-29 (UTC).

## Rounds

| Round | Commit reviewed | Verdict | What it found |
|---|---|---|---|
| 1, sheet | `8723a4af47ad7541cddf1cc449a263e1a5ac17b3` | `TEST FITNESS: UNFIT` | Two major wording defects: between arms a loss number could out-rank the reply count; rule (c) ignored the panel's `no_memory` and `role_swapped` controls. Five minor: no rule for a run with no report; the M1 speed bar named no file; "2.5 times" was 2.46; the depth claim let `E1_all` decide alone; `best_model` may be a pretraining stage. |
| 1, code | trainer `3812be00a4a26a0e629dbe55d05b17d88601fe3a..12cd2d2e2b8aee8b8355666ca06a23b3630fc214`, `dispatch.sh` at `8723a4af…` | `VERDICT: FAIL` | Kernel, backend and trainer hold: all four gate sites use the banded helper, launch arguments match both kernel signatures, every parity case runs with both band codes. Two medium findings in `dispatch.sh`: the band-off prefix wait had no deadline; a stale-build delete ran in a shared default build folder. Low: the two arm logs were not sealed. |
| 2, sheet and script | `9c9fb4fe3e3a682a7723054af69f796540a187b2` | `SCRIPT VERDICT: PASS`, `TEST FITNESS: UNFIT` | Script fixes hold. One major wording defect left: "the earlier letter is carried forward" would carry an arm under (a). Minor: break an equal reply count on `chat-v0-p2` before `E1_all`; name a last fallback; the build folder still followed an inherited `CARGO_TARGET_DIR`. The reviewer gave the wording it accepts. |
| 3, sheet and script | `46010c1188c56b00057fe2425fa33b5b81f2058b` | **`TEST FITNESS: FIT`** | All four required fixes hold; no pair of arm outcomes is left without exactly one answer. Two minor wording points, applied word for word in the next commit: line 40 on when `E1_all` is used between arms, and "when neither arm is under (a)" in the depth sentence. |

The sheet's decision rules did not change after round 3; the two minor edits are the reviewer's own wording. `SHEET.md` at the round-3 commit: `284ac18b55d54a0550f6d9ad274e0cef97828a8b58e16e8232d5d413f3881324`. With the two edits and the fitness line set: `19206956abc898603a8031e24d515409e1a5e0d6e2296c29465c63d6febb40ec`.

## Test the script fix carries

The prefix deadline was run against a stub trainer that stays alive and prints nothing: the fixed function printed its `FATAL` line and returned failure after `15` s with a `1` s deadline; the earlier function was still waiting when a `35` s alarm ended it. A stub that prints the control's two lines returned `BAND0_PREFIX_MATCH`.

## Audited files (SHA-256 at the round-3 commit)

- `b97feb677cbbc3bcb8e61d615647d406859967f6db170713e5f19f2b020de3b9`  `crates/uor-r4-native-vector/src/lib.rs`
- `889b046d44cdedecf7683819a0229aafd5919cdc0bcf40606456c1e35bf32c6e`  `crates/uor-r4-native-vector/src/butterfly_rotor_v4.rs`
- `1fd6d3e4a3192e9083a5f67882f5202a474cc000b7feb1d4f7b41f2f65b61a0f`  `docs/loop/tasks/end-to-end-integration/claude-448/ORDER.md`
- `284ac18b55d54a0550f6d9ad274e0cef97828a8b58e16e8232d5d413f3881324`  `docs/loop/tasks/end-to-end-integration/claude-448/SHEET.md`
- `a9fe0435a9f2e0698c2a2ddfec2692264ae72421b17f961d546614ea2056288f`  `docs/loop/tasks/end-to-end-integration/claude-448/dispatch.sh`
- `f5df46c91ee561930ee7ba0b3e68d64d7a548d02e3773d6a51b5847b84b6fb02`  `docs/loop/tasks/end-to-end-integration/claude-448/butterfly-v4/Cargo.toml`
- `ebda40e9a6726c169f7fcedb6710df782b1a2b45f79e7252edceb2dbaa8a8ff0`  `docs/loop/tasks/end-to-end-integration/claude-448/butterfly-v4/Cargo.lock`
- `2a2becea0658754d5045344172c29ef46154e7c70a15b6ea077088e0640c4488`  `docs/loop/tasks/end-to-end-integration/claude-448/butterfly-v4/build.rs`
- `d21b42e04ffd92b03c0afa3642725f9a2538e0849120c96be4dd3e4ea9426181`  `docs/loop/tasks/end-to-end-integration/claude-448/butterfly-v4/src/butterfly_kernels_v4.cu`
- `d70083a123196660229b8652b2399ef82832e163cfb4dcf670c25298a34ee201`  `docs/loop/tasks/end-to-end-integration/claude-448/butterfly-v4/src/cuda_backend.rs`
- `95d6f50f8995ee1f21a2391673749b3da03acc345cb2cde04977ca190a594e18`  `docs/loop/tasks/end-to-end-integration/claude-448/butterfly-v4/src/main.rs`

## What the reviewers checked

- **Numbers.** Every control number in the sheet against the committed `antigravity-7` report (`best_stage` `3`; `2,037,447`; `2,256,247`; `2,213,205`; `+3,972` with `2,939` to `4,952`; `24/82`; `22` and `178` of `200`; `0/256`), the stage-0 line, and the derived thresholds (`20,297`; `9,904`; `1,987,447`; `2,206,247`).
- **Fields.** Each report field the sheet names is written by the trainer; `complete` counts a reply only when it reaches `<EOS>` and the panel's answer check accepts it; all three panel arms write `complete`; `bench-cpu` writes the three M1 fields.
- **Rules.** (a) to (e) are exhaustive, exclusive and mechanical; every outcome sets a next action; (d) is labelled a proxy; the reply count out-ranks every loss number.
- **Sealed split.** No read of `dev-test` in the trainer or in `dispatch.sh`.
- **Band semantics.** The kernel helper equals the CPU `carry_gate_q15`; band code `0` leaves the gate unchanged.

**TEST FITNESS: FIT**
