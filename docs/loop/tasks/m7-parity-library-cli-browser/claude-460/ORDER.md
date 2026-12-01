# Order: the trained Butterfly V4 model `c0` in the Studio, with reply parity against `uor-chat` (`claude-460`)

Lab: claude. Item: [m7-parity-library-cli-browser](../../../../roadmap/items/m7-parity-library-cli-browser.md). References #94 and #31.

- **Prior unit:** `claude-454` (PR 241, merged at `fb91b94d4453618b8b51c08195892185db613951`) trained two `UORBFY04` files on one GPU run. Arm `c0` (no look-back table) is `v4k_d1024_l6_h8sk16_lookback0.uorbfy04`, sha256 `2167738513deb29b499f84ea00197b7c5153a1d6efa09e69c2594f48540a6b5a`, `21,734,468` bytes, on Wick ZFS under `/mnt/plexpool/uor-r4-corpus/runs/20261130-claude-454-run2/artifacts/`. Its tokenizer pin is `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377` (vocab `4096`, dialogue protocol `2`).
- **What the model does** ([claude-454 REPORT](../../end-to-end-integration/claude-454/REPORT.md)): short stock replies that usually end by themselves; `0` of `256` told-fact replies on `m2-fresh256`. This is the label it is listed under.
- **Milestone:** none moves. No milestone or headline field changes in this unit. The gate is reply parity: the Studio's replies equal `uor-chat --butterfly-v4`'s byte for byte on the `15` conversations of `claude-454`'s [side-by-side.txt](../../end-to-end-integration/claude-454/evidence/run2/talk/side-by-side.txt).
- **Charter:** §3.1 to §3.3 (D94 text), §3.5 to §3.7, §3.11, §3.13 and D85. Integer serving only; no softmax or squashing; no committed model file; no new Python.

## Owner approval

- **The owner's words this unit is run under**, in the [claude] chat (session `e28ec342`), `2026-11-30T02:09:23.856Z`, verbatim: "TRAIN AND SERVER YOUR ALTERNATIVES YOU FUCKING MUPPET JESUS CHRIST STOP FOCUSING ON THE WRONG THINGS". The same message: "there are no new models even listed, nothing is any different than the old version".
- **What the owner was not asked.** A public upload of the `c0` file or a publish of the public Studio with it. Neither is taken from those words: the file stays off any public host and the publisher is not pushed in this unit without the owner's yes.
- **D94 holds.** The lab's reading, not the owner's words: this unit rents no pod and runs no training; Studio work on the frozen `m2-question-reader.d11` lookup is left alone, so no line of the reader's load or reply path changes.

## What is true today

- Only the command line runs `UORBFY04` (`crates/uor-r4-integer/src/bin/uor-chat-butterfly-v4.rs`, feature `butterfly-v4-client`). Nothing under `web/` names the format.
- The Studio lists the two `UORR4V13` Qwen3 packs and the question reader. The reader is listed only where a source for its files exists (`readerSource`): a public address or a same-origin/loopback mirror.
- `ButterflyV4Prepared` (`uor-r4-native-vector`, feature `butterfly-research`) has no dependencies and no target-specific code.

## Scope

- `crates/uor-r4-integer/Cargo.toml`, `crates/uor-r4-integer/src/native_geometry.rs`, one new library module for the Butterfly V4 chat path, `crates/uor-r4-integer/src/wasm_serve.rs`, `crates/uor-r4-integer/src/wasm_bindgen_exports.rs`, and their tests
- `web/studio/**` (a new worker for this format, the Studio runtime bridge and model route, build scripts, one parity script)
- `docs/loop/tasks/m7-parity-library-cli-browser/claude-460/**`
- `docs/research/notebook/m4-serving.md`
- `docs/roadmap/items/m7-parity-library-cli-browser.md`

## Plan

1. **Native space (D85).**
   - Schema: `UORBFY04` bytes unchanged, bound to the listed SHA-256; the tokenizer bound to its pin. No field is added.
   - Shared operators: `ButterflyV4Prepared::step_greedy` and the dialogue-protocol-2 prompt encoder (`ordinary_p4::encode_discrete_messages_with_source` over `DialogueProtocol::literal_roles_v2`), the same Rust the command line runs. No reply logic in JavaScript; the reply bytes come from the tokenizer's own `decode_bytes`.
   - Replay oracle: for each of the `15` conversations, the reply bytes and the stop reason from the Studio equal the command line's, and the emitted ids equal the ids in the command line's `--trace`.
   - Gradient and update: none. Nothing is trained; no artifact byte changes.
   - Serialization: none new.
2. **Engine.** A library module with the plain reply path (no copy or learned source): bind tokenizer and checkpoint by SHA-256, encode messages, greedy decode to `<|eos|>`, `<|bos|>` or the cap, exactly as `decode_greedy` does. A feature `butterfly-v4-serving` builds it into the WASM engine with two exports: load, and reply (ids, stop, bytes). Host tests on a toy model.
3. **Studio.** A worker of its own for this format, so the reader's worker is not touched. One entry, `uor-r4:butterfly-v4-c0`, labelled with what the model does, listed only when its files can be read (a same-origin or loopback mirror, `?butterflyMirror=`). The chat sends the whole conversation, the model's earlier replies included, as the command line reads a messages file.
4. **Parity gate.** One script: the command line, the engine under Node, the Studio worker under Node, and the built Studio in headless Chrome, on the `15` conversations; fails on any differing byte, id or stop. Controls: a changed checkpoint byte and a changed tokenizer byte are refused.
5. **Preview.** Serve the built Studio from the laptop with the mirror and show the owner.

## Done-Check

- Host tests pass with `butterfly-v4-serving`; the Studio engine builds; the reader's `reader-serving` tests still pass.
- The parity script reports `15` of `15` equal on every host, both controls refused.
- The owner has seen a local preview.
- `REPORT.md` puts what did not work first; one notebook row; `uor-harness loop pr-check` passes; fresh-context exact-head review; merged and verified on fresh `main`.

## Cancel Probe & Stop List

- **Cancel probe:** stop if the `c0` file on Wick does not hash to the listed SHA-256, or if the engine built for WASM gives a reply byte the command line does not.
- **Stop list:** no training and no rented pod (D94); no change to any artifact byte; no public upload of the model file and no push of the public Studio without the owner's yes; no change to the Qwen3 entries or to the question reader's load and reply path; `dev-test.*` stays sealed; no API key read or printed.
