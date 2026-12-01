# Order: the answering model in the browser Studio, with CLI-against-browser reply parity (`claude-450`)

Lab: claude. Item: [m7-parity-library-cli-browser](../../../../roadmap/items/m7-parity-library-cli-browser.md). References #94 and #31.

- **Prior units:** `claude-443` carried the trained question reader in a D11 artifact and answered `m2-reply512` from it, `512` of `512` rows token for token ([DECISION.md](../../m2-train-grounded-replies/claude-443/DECISION.md), [NATIVE-SPACE.md](../../m2-train-grounded-replies/claude-443/NATIVE-SPACE.md)). `codex-4196` left this item's accepted-artifact count at `0/8`.
- **Owner direction, in the [claude] chat on 29 November 2026.** The owner asked: "how is this going? are you ever going to publish updates to the studio? antigravity finished a ton of AI's I think and so did you, are they being planned on being added to the wasm serving in a fast way that we've discovered? is that part of the plan still?" [claude] asked whether the next unit should be a Studio update. The owner's answer: "Yes, Studio first".
- **Milestone:** M7 headline, "native model served through the API, WASM and Studio", today `0`, target `1`. The gate of this unit is reply parity on the model that answers: the reply ids the browser gives on the `512` rows of `m2-reply512` are the ids the command line gives. Tokens per second is reported; it is not the gate.
- **Charter:** §3.1 to §3.3, §3.7, §3.11, §3.13 and D85. Integer serving only, no softmax or squashing, no dense multiplication, no new Python, no committed model file. `dev-test.*` is not opened.

## What is true today

- The live Studio's model picker lists two `UORR4V13` Qwen3 packs ([antigravity], item `studio-lexlean-mvm-workbench`). It lists no model trained in this repository.
- The Studio's WASM engine is built with `serving-wasm` only. The question reader needs `reader-serving`, so the browser engine refuses the answering artifact's schema today.
- The engine has no reply export. `question_reply` is reached only from the `question-reader-d11` command.
- The answering artifact is not on the laptop any more. Its reader file is on Wick; its parent is the public M1 seed-1 file.

## Scope

- `crates/uor-r4-integer/src/wasm_serve.rs`, `crates/uor-r4-integer/src/wasm_bindgen_exports.rs` and their tests
- `web/studio/**` (worker, Studio runtime bridge, build scripts, one parity script)
- `docs/loop/tasks/m7-parity-library-cli-browser/claude-450/**`
- `docs/research/notebook/m4-serving.md`
- `docs/roadmap/items/m7-parity-library-cli-browser.md`

## Plan

1. **Artifact.** Rebuild the carrier with `question-reader-d11 pack` from the public M1 seed-1 file and the reader file on Wick. Continue only if its SHA-256 is the one in the `claude-443` decision card. The file is not committed (§3.13).
2. **Native space (D85).**
   - Schema: `uor-r4.lut-discrete-question-reader/1`, the M1 D11 bytes unchanged in front of a `UORRDR04` reader, bound by SHA-256. No field is added. A reply call carries no state from one call to the next.
   - Shared operators: one source, `uor-r4-reader-runtime`, reached through `IntegerDiscreteModel::question_reply`. The command line and the `wasm32` engine compile that source. No reply logic is written in JavaScript.
   - Replay oracle: the reply ids of all `512` rows as little-endian `u32` words, hashed with SHA-256, compared across three hosts: the command line, the engine under Node, and the engine in a real browser. The `claude-443` record of that hash is the fourth reference.
   - Gradient and update: none. Nothing is trained and no artifact byte changes.
   - Serialization: `pack` of two files pinned by hash; no numeric conversion.
3. **Engine.** Add `wasm_discrete_reply` and its `replyDiscrete` export behind `reader-serving`. `wasm_discrete_info` reports the reader's SHA-256. Host tests: a carried toy reader replies through the export as through the model; an artifact with no reader and an id past the vocabulary are refused.
4. **Build.** Build the Studio engine with `reader-serving`.
5. **Worker.** Admit the reader schema, add a reply action that takes ids and returns ids, and let generation on a reader-carrying artifact build the `User:` / `Assistant:` prompt the reader was trained on.
6. **Parity gate.** One script runs the three hosts on `m2-reply512` and fails on any differing id. Controls: a changed artifact byte is refused; an artifact with no reader cannot reply.
7. **Studio.** One model entry and one chat path through the worker. Measure tokens per second in the browser. The two Qwen3 entries are not changed.
8. **Source read against §3.3.** Read the reply path line by line for dense multiplication, hand loops included, before any claim. A finding makes every result here diagnostic and goes first in the report.
9. **Publish.** Hosting the artifact file in public is a model release and needs the owner's words. The Studio is published from clean `main` after the merge.

## Done-Check

- The rebuilt artifact has the recorded SHA-256.
- Host tests pass with `reader-serving`; the `serving-wasm` build without it still compiles and its tests pass.
- The parity script reports `512` of `512` rows equal on all three hosts and both controls refused.
- The Studio answers a prompt from the panel with the panel's reference text, in a real browser, from the worker.
- `REPORT.md` puts what did not work first; one notebook row; a decision card if the M7 headline is to move; `uor-harness loop pr-check` passes; fresh-context exact-head review; merged and verified on fresh `main`.

## Cancel Probe & Stop List

- **Cancel probe:** stop if the rebuilt artifact's hash differs from the record, or if the engine built with `reader-serving` gives a reply id the command line does not.
- **Stop list:** no training; no change to any artifact byte; no public upload of the model file without the owner's release words; no change to the Qwen3 entries or to another lab's Studio work; `dev-test.*` stays sealed.
