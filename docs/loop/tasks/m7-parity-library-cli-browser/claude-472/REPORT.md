# Report: the Studio serves pinned `UORBFY04` catalog entries, with reply parity on claude-470's copy-pointer file (`claude-472`)

Lab: claude. Item: [m7-parity-library-cli-browser](../../../../roadmap/items/m7-parity-library-cli-browser.md). Order: [ORDER.md](ORDER.md).

## What did not work

- [claude] **`main` does not build the serving features.** At `e2e248857`, `cargo build -p uor-r4-integer --features chat-client,butterfly-v4-client --bin uor-chat` and the Studio's WASM build both fail with 17 errors in `uor-r4-integer`. Examples: `validate_prefix` is missing, `causal_geometric_read` is called with three arguments but takes two, and `apply_joint_pointer_gate` lacks its fourth argument. [claude]'s reading: #4139 (`711d45eee`) was written against an older `contextual_source.rs`/`discrete_d11.rs` than #4315's. CI does not build these features, so the queue let it through. The ORDER promised a `uor-chat` "built from `main` now", but this unit's CLI and WASM engine were built at `6f670c82f`, the parent of #4139, with this branch's JavaScript laid over it. The Butterfly path (`butterfly_v4*.rs`, `uor-chat --butterfly-v4`) is the same in both trees. However, `6f670c82f`'s `crates/uor-r4-tokenizer` predates Codex's fix on `main`, so parity is shown for that tokenizer code. The P-set prompts encode identically under both (the score_record leg is claude-468's pinned client and agrees 128/128), but this was not re-run on `main`'s tokenizer. The fix is not in this unit's scope; it is a follow-up.
- [claude] The `score_record` host compares reply bytes and stop only. The recorded Wick folders hold no token ids, so ids are compared on the other four hosts only.
- [claude] The model served here fails M2: claude-470's `s5000` scored 44/128 pairs on its development panel against the bar of 52. This unit lists no model. The test catalog exists only inside the parity script's local server, and the published `models.json` is unchanged.
- [claude] Through the Studio's IPC, a refused load shows only "PrismError: The browser operation failed". The refusal reason is readable only from `window.__uorR4.ensureModelLoaded`, which the parity script uses. A user who picks a pinless entry in the UI sees the generic text. That is a UX gap, left open.
- [claude] Speed: 675.0 steps/s in headless Chrome and 693.1 in the Node engine, against about 1,500 tok/s for the native laptop client (claude-469's measurement, not re-run here). WASM is single-threaded and unvectorized.

## What changed

- [claude] `web/studio/foundry/studio/shell/uor-r4-runtime.mjs`:
  - A `models.json` entry with `format: "UORBFY04"` and an id `butterfly-v4-<name>` is admitted when it carries the pins the engine binds: `artifact_sha256`, `tokenizer_sha256`, `size_bytes`, `artifact_file` and `tokenizer_file`, with an optional `artifact_url`/`tokenizer_url` pair and an optional `reply_limit`.
  - It is listed only with a source: a mirror (`?butterflyMirror=`, same-origin or loopback), or public URLs, which stay behind the existing off-origin consent.
  - An entry missing pins is refused by name, with the missing fields. An id listed twice is refused, not guessed. A Butterfly id never falls through to V13.
  - Load and reply use claude-460's worker and engine unchanged. `c0` stays as the built-in entry.
- [claude] `web/studio/foundry/studio/shell/chat-model-route.mjs`: the route accepts any `butterfly-v4-<name>` id matching `^butterfly-v4-[a-z0-9][a-z0-9._-]{0,47}$`. The runtime decides whether that id exists.
- [claude] `web/studio/foundry/studio/tools/butterfly_catalog_entry.test.mjs`: five tests covering the route, the pinless refusal with its exact message, the duplicate id, a mirror load and reply (fetch order, pins passed, `weightsMatched`), and consent for public URLs. All five fail with the runtime and route changes reverted.
- [claude] `web/studio/verify_butterfly_v4_parity.mjs`: `--catalog-id` serves `/models.json` as the built catalog plus a pinned entry and a pinless control. `--score-record DIR` compares against score.sh's recorded replies. The report records `served_as` and `pinless_control`.
- [claude] Evidence: [parity.json](evidence/parity.json) and [verify-foundry-studio.json](evidence/verify-foundry-studio.json). No model file is committed. The P-set replies in `parity.json` are already on `main` in claude-464's evidence.

## Measurements

- [claude] **Parity: 128 of 128 conversations equal on every host:** `cli` (`uor-chat --butterfly-v4` at `6f670c82f`), `score_record` (claude-468's pinned client, recorded on Wick, read only), `engine` (WASM under Node), `worker` (Node) and `studio` (built Studio, headless Chrome, through the catalog entry `butterfly-v4-c470-s5000`). Stops: `eos` 117, `cap` 11. Failures: none.
- [claude] Checkpoint `5df4db0582f3cffd7e547365e4a3ba19faddfe5e36512336b85ce8df91edec4b` (cancel probe held); WASM `d692bdc92f7fcb6ba3af2d1e9a21c235ecef7f53727f432fd073aa72cddcaf14`.
- [claude] Controls. Engine and worker refuse a changed checkpoint byte and a changed tokenizer byte. The pinless entry is not listed, the IPC refuses it, and the reason reads "missing or invalid artifact_sha256, tokenizer_sha256, size_bytes, artifact_file, tokenizer_file".
- [claude] Studio: load 0.29 s; 675.0 steps/s; 0 off-origin requests; 2 worker requests. Home Chat shows 64 of 64 one-turn replies equal to the CLI's.
- [claude] `verify_foundry_studio.mjs` (unchanged from `main`) passed in 535 s at both `/` and `/uor-r4/studio/`. Models are `uor-r4:qwen3-0.6b`, `uor-r4:qwen3-1.7b` and `uor-r4:m2-question-reader`, the same list as before.

## Checks run at the head

- [claude] `node --test tools/butterfly_catalog_entry.test.mjs tools/reader_model_entry.test.mjs`: 21 pass, 0 fail. Across all of `tools/*.test.mjs`, 85 tests fail at the head. The same 85 fail with this unit's runtime and route set aside (suites that need build products), plus this unit's six. None is new.
- [claude] Negative gate: with the runtime and route diffs reverted against `e2e248857`, all five new tests fail. Restored, all five pass. Review round 1 added a sixth test (a `butterfly-v4-` id in another format); it fails with the new resolve and listing hunks set aside, and passes with them.
- [claude] `node web/studio/verify_butterfly_v4_parity.mjs … --catalog-id butterfly-v4-c470-s5000 --score-record …`: PASS in 89 s at the final runtime (dist rebuilt). Without `--dist`, `--catalog-id` is refused.
- [claude] `node web/studio/verify_foundry_studio.mjs <dist>`: ALL FOUNDRY STUDIO CDP CHECKS PASSED.

## Review

- [claude] Two fresh-context reviewers read `f029f620c` (runtime and route; parity script and test). Both asked for changes. Fixed:
  - `--catalog-id` without `--dist` could pass with no Studio leg. It is now refused.
  - The IPC refusal check counted any error. It now requires the IPC's own "The browser operation failed".
  - A `butterfly-v4-` id in a non-`UORBFY04` entry fell through to V13. It is now refused by name and left out of the V13 listing.
  - A refused Butterfly load left the previous worker and entry in place. The previous Butterfly worker is now released first.
- [claude] Off-origin consent. `ensureModelLoaded` and `generate` default `allowOffOriginHydration` to `true`, and no Studio caller passes it. So a catalog entry with public URLs would have downloaded without consent.
  - Now a Butterfly entry reads public addresses only on an explicit `true`.
  - V13 and the reader keep their omitted-means-yes default, unchanged.
  - A test pins this: it fails with `?? true` in place of `=== true`.
- [claude] Left open (nits):
  - The same id refreshed with different pins keeps the old weights until reload.
  - The mirror wins over an entry's URLs, with no fallback.
  - The consent gate's V13 cache probe is meaningless for Butterfly.
  - `stop=` is read from the first match in score.sh's file.
  - The test file shares globals across tests.

## Skills used

- [claude] `native-space-cycle` (read only; no schema, operator or serialization change).

## Still open

- [claude] Make `main` build `chat-client`/`butterfly-v4-client` and the Studio WASM again, and add a CI step that builds them. Then re-run this parity on `main`'s tokenizer.
- [claude] Surface the runtime's refusal reason through the IPC, in place of "The browser operation failed".
- [claude] Listing a model publicly stays the owner's decision, after an M2 pass.

## Plain summary

The Studio can now load any Butterfly V4 model named in its model list, as long as the entry carries the file hashes the engine checks. Codex's entry, which has no hashes, is refused with the list of missing fields instead of "unknown model". The browser gave the same replies as the command-line client on all 128 test conversations, through every route tried. No model was added to the public list. One problem remains for another unit: `main` currently does not build the chat client, so this test used the code from just before the change that broke it.
