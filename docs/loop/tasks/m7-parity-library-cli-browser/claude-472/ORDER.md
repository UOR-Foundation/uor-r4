# Order: the Studio loads any pinned `UORBFY04` catalog entry, with reply parity on claude-470's copy-pointer file (`claude-472`)

Lab: claude. Item: [m7-parity-library-cli-browser](../../../../roadmap/items/m7-parity-library-cli-browser.md). References #94 and #31.

- **Why.** [claude] Codex's admission check ([codex-4411 studio-admission.json](../../end-to-end-integration/codex-4411/evidence/studio-admission.json)) added a `UORBFY04` entry (`butterfly-v4-4411`) to the Studio's `models.json`. The runtime refused it with `Unknown UOR-R4 model id: butterfly-v4-4411`. A Butterfly model that passes M2 could not be listed without more runtime work.
- **What is true today** ([claude]'s reading of `main` at `e2e248857`):
  - `claude-460` (PR 252) built the WASM engine (`crates/uor-r4-integer/src/butterfly_v4_chat.rs`, feature `butterfly-v4-serving`) and its worker (`web/studio/assets/js/butterfly_v4_worker.js`). They serve exactly one hard-coded entry, `butterfly-v4-c0`, and only from a mirror.
  - `getCatalog` drops every `models.json` entry that is not `UORR4V13`, so the dispatch never finds a Butterfly id from the catalog.
  - The parity gate ran only on `c0`, a file with no key-value read and no copy pointer. claude-470's `kv-ptr-adv` `s5000` (`5df4db05…`, header flags KV + copy + advance) has never run in a browser.
- **Milestone:** none moves. The gate is reply parity: on the claude-470 P set, the Studio's replies to a catalog-listed Butterfly entry equal `uor-chat --butterfly-v4`'s byte for byte, with the same text and stop. The P set is the 128 conversations `claude-462/gate0e/score.sh` wrote for `kv-ptr-adv-P-client` on Wick. The comparison is against both the reply bytes recorded there by claude-468's pinned `uor-chat` and a `uor-chat` built from `main` now.
- **Charter:** §3.1–§3.3, §3.5–§3.7, §3.11, §3.13, D85, D94. Integer serving only; no softmax or squashing; no matmul; no committed model file; no new Python.

## Owner approval

- [claude] No new owner words. This unit continues the owner's standing direction recorded in claude-460's ORDER ("TRAIN AND SERVER YOUR ALTERNATIVES", 2026-11-30T02:09:23Z). It was dispatched by the claude lab's top session as preparation, so a model that passes M2 can be listed without further runtime work.
- **Not taken from those words:** listing or publishing any model. The published `models.json` and `verify_foundry_studio.mjs`'s expected model list do not change, and no file is uploaded anywhere.

## Scope

- `web/studio/foundry/studio/shell/uor-r4-runtime.mjs` (catalog-driven Butterfly entries; `c0` stays as the built-in entry)
- `web/studio/verify_butterfly_v4_parity.mjs` (a catalog-entry mode and a recorded-reply leg from score.sh's folders)
- `docs/loop/tasks/m7-parity-library-cli-browser/claude-472/**`, one notebook row
- Not touched: `crates/uor-r4-tokenizer` (Codex is fixing it on `main`), the V13 and reader paths, other sessions' files on Wick (read only).

## Plan

1. **Native space (D85).** Schema, operators and serialization are unchanged: the engine is claude-460's `ChatModel` over `ButterflyV4Prepared::step_greedy`, the same Rust `uor-chat --butterfly-v4` runs. Replay oracle: reply bytes, content ids and stop equal on every conversation. No gradient and no update.
2. **Runtime.** A `models.json` entry with `format: "UORBFY04"` is admitted when it carries the pins the engine binds: `artifact_sha256`, `tokenizer_sha256`, `size_bytes`, and `artifact_file`/`tokenizer_file`. It must also have a source: a same-origin or loopback mirror, or public URLs behind the existing off-origin consent. An entry missing pins is refused by name with the missing field, not "Unknown model id". Load and reply use claude-460's worker and engine unchanged.
3. **Parity.** Run the parity script on the 128 P conversations against the `s5000` file through a served `models.json` holding the entry. It covers the CLI built from `main`, the recorded Wick replies, the engine and worker under Node, and the built Studio in headless Chrome. Controls: a changed checkpoint byte and a changed tokenizer byte are refused; a pinless entry is refused by its reason.
4. **Unchanged listing.** `verify_foundry_studio.mjs` passes with its expected model list unchanged.

## Done-Check

- Parity 128/128 on every host, both controls refused; `verify_foundry_studio.mjs` unchanged and passing; REPORT with negatives first; fresh-context exact-head review; merged and verified on fresh `main`.

## Cancel Probe & Stop List

- **Cancel probe:** stop if the `s5000` file does not hash to `5df4db0582f3cffd7e547365e4a3ba19faddfe5e36512336b85ce8df91edec4b`, or if the WASM engine gives any reply byte, id or stop the command line does not.
- **Stop list:** no training, no rented pod (D94); no artifact byte changed; no publish and no public listing; no edit under `crates/uor-r4-tokenizer`; nothing written under another session's Wick folders.
