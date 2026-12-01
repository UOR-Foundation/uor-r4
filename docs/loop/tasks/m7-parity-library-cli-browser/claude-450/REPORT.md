# Report: the answering model in the browser Studio, with CLI-against-browser reply parity (`claude-450`)

Lab: claude. Item: [m7-parity-library-cli-browser](../../../../roadmap/items/m7-parity-library-cli-browser.md). References #94 and #31. Order: [ORDER.md](ORDER.md). Native-space items: [NATIVE-SPACE.md](NATIVE-SPACE.md).

Every claim below is [claude]'s. Counts are exact. A check that did not run is written `NOT_RUN`.

## What did not work

1. **The M7 headline stays `0`.** The unit's gate was reply parity on the reader carrier over `m2-reply512`, and that gate is met. The registered M7 bar is a different protocol on a different artifact: `m7-parity-prompts-v1`, eight prompts, 48 tokens, a fresh-process save and restore, on the accepted `UORLUT01` file. It was `NOT_RUN` here and the item's accepted-model count stays `0/8`. No decision card was written, because no bar, status, scope or stop rule changed.
2. **The published Studio does not list the reader.** The carrier has no public address. The Studio lists the entry only when a same-origin or loopback folder serves the two files. Hosting the carrier in public is a model release and needs the owner's words (ORDER, stop list). Nothing was uploaded and the Studio was not published.
3. **No host test of the reply export.** ORDER step 3 and the second Done-Check line asked for `cargo test` cases of `wasm_discrete_reply`. `wasm_serve` compiles only for `wasm32`, so a native test of the export could not be compiled, and commit `46d27a38483b72dcb12900aa3abdc6d2a5492f68` removed it. The export is exercised by the Node runs (512 rows and the controls) and by the Chrome runs (512 rows), not by `cargo test`. No control ran in Chrome.
4. **The reader is not a conversational model.** Fed its own earlier replies as history, it answers `36` of `512` rows. The Studio's chat path therefore writes every earlier turn with an empty reply, which is the shape of the TRAIN conversations. That rule is a serving choice, not something the reader learned.
5. **Told turns get wrong output in a live chat.** With the chat rule, each row's two told statements were sent as their own turns: `1,024` told turns. On `512` the reader holds no form and the Studio shows a notice. On the other `512` (each row's second statement) it answers a question nobody asked, for example "Your job is azure orchard." after "I currently live in violet hillside." This was seen in the built Studio in Chrome too.
6. **The same question asked a second time: `254` of `512`.** Measured through the worker under Node in chat mode. In raw mode it is `36` of `512`.
7. **`form_held` does not tell a statement from a question.** It is false on a row's first told turn and true on its second told turn and on every asked turn. The first history rule built on it was wrong: it gave `0` of `512` and then `146` of `512` before the TRAIN-format rule replaced it.
8. **The export computes each reply twice.** `wasm_discrete_reply` calls `question_reply` and then `Asked::reply` again to get the flag, and refuses if the two differ. The ids are the first call's.
9. **The reply path has no instruction count.** `scripts/audit_zero_matmul_wasm.py` passes `7` of `7` on the bundle, and all seven are stack symbols. It does not name `replyDiscrete`, and a symbol it names but cannot find fails the audit, so adding the row would fail every bundle built without `reader-serving`. That script is outside this unit's scope. The reader's reply path has the source read below and `NOT_RUN` for instruction classes, and the Studio shows no `float_ops` or `dense_matmul_ops` figure for the reader.
10. **One browser on one machine.** Headless Chrome 157.0.8103.38 on Linux x86_64 (Wick). No visible window, no macOS, no Safari, no Firefox, no phone.
11. **The bundle changed during the unit.** The first Node runs used a bundle built by hand, SHA-256 beginning `f07209ea`. The Studio build script produces a different file. Every number in this report is from the build-script bundle, `f59c5d56dd544a600cbaf5a07fc16e62f2f921c80f3d19bf87117150d6f56000`, except those from the runs made after `main` was merged, which say so where they appear (item 26).
12. **The Studio unit test does not load the real artifact.** Its worker is a stand-in, and its two positive loads check the SHA-256 of the test's own tokenizer bytes, because the listed tokenizer is not in the repository. The real load is covered only by the Chrome runs.
13. **Nothing here runs in CI.** No workflow builds the Studio or runs its Node tests. On Wick two of the seven Studio test files each have one failing test, both for a file that is not in the repository at `origin/main` either: `web/studio/foundry/.github/workflows/studio.yml`.
14. **48 host tests fail on Wick, none in code this unit changed.** `cargo test` on the integer crate fails 48 tests in 12 targets there, the same 48 with and without the reader feature. 46 report a missing file: bundles read by an absolute laptop path, and fixtures outside the part of the tree copied to Wick. 2 fail a disassembly check of the stack's step on that x86_64 host. The two Rust files this unit changed compile only for `wasm32`, so no native test compiles a changed line. The same tests were not run at `origin/main` on Wick for comparison, and the first run stopped at the first failing target and had to be repeated with `--no-fail-fast`.
15. **Tokens per second is not a throughput claim.** The engine-only figure in Chrome covers `6,664` ids in `0.042` s (`0.0410` s and `0.0326` s in two earlier runs). A reply is at most 48 table reads, and the span is too short to carry a rate.
16. **Loading Qwen3 after the reader drops the reader first.** The reader's worker is released before the Qwen3 load is known to succeed, so a failed Qwen3 load leaves no model loaded. The raw reader mode is not offered in the Studio.
17. **Slips while running.** The first Chrome wait accepted the page's opening title and read an empty report. A detached build kept its `ssh` attached. One `rsync` listing was cut short by `head`. `wasm-pack` was not on the non-interactive `PATH` on Wick. Each was fixed and re-run; none changed a result. The first version of this report counted `49` tests in the seven Studio test files; they held `50`.
18. **The first review found faults in this unit's own checks and in the Studio runtime.** Five fresh reviewers read head `1eaa0ee974afab291a1d30dc800b8c886a88dade`, each given the order and one part of the diff. One approved; four asked for changes: 1 high, 9 medium and 18 low findings in all.
    - The Chrome page run passed a panel with no rows as "0 of 0 equal" (high). The driver before the review still exits `0` on `[]`; this one refuses it.
    - A reader worker that raised an error stayed in place, so every later request waited for good. A refused load left the worker holding the 122 MB artifact. A message from a stopped worker could settle a newer request. A load cancelled while the worker was loading was kept.
    - The parity controls took any error for a refusal. A conversation on which the worker failed was not counted against the run. The Chrome report was not tied to the engine, glue and worker files that ran under Node. A misspelt flag was ignored.
    - The request count saw the page, its frames and those dedicated workers it attached to after they had started, and no WebSocket.
    - This report read as if its six controls had run in Chrome too, while NATIVE-SPACE.md listed five. It said CI runs the integer crate's tests on a full checkout, which was not checked and is not so for the reader feature, and said "six host tests read laptop paths", a count nothing supported. `web/README.md` named the bundle's feature as `serving-wasm`.
19. **A fix made for that review broke the Studio run's request count, and the run still passed.** Each worker is now held at its start until its requests are being recorded. The driver waited for each DevTools answer in turn, and a held service worker gives no answer until it is let go. The Studio's service worker never started: the log fell from `613` requests to `89` and two runs passed with it. It was found by comparing the two counts. The three commands now go out together, and the Studio run fails unless the service worker is active. With the old ordering that check fails after 60 s; with the new one the worker is active and `615` requests are logged (`617` at this revision, which makes more probe requests).
20. **Chrome's own traffic had to be told apart from the page's.** With one proxy for the whole browser, a run counted 11 requests that Chrome made for itself. The page now runs in a browser context of its own with its own proxy. Three things Chrome does in every such context still reached that proxy and are turned off by flag for the run: a standing connection to the default search engine, a question to that engine about AI Mode, and the autofill server. A Chrome that adds a fourth will fail the run until it is named.
21. **Chrome's autofill service tried to reach `content-autofill.googleapis.com` from the Studio's context**, 6 times in an 8-row run and 9 times in a 512-row run, until that Chrome feature was turned off. The attempts were refused at the proxy, so what they would have carried was not seen. They are the browser's doing and not the Studio's, and a person's own Chrome may make them.
22. **The second review found a gap in the request counts and an overstated summary.** Four fresh reviewers read head `e583f29b78e39e9d37b1e74b3fa847a68eaf14aa`, each given one part of the change since the first review. Two approved; two asked for changes: 1 high, 4 medium and 11 low findings in all.
    - Chrome sends loopback addresses past a proxy. A request to another loopback port was therefore seen only by the DevTools log, and that log does not reach a shared worker. Such a request from a shared worker was in neither count, and the probe did not test it (medium, in the driver).
    - A target that refused the request log was let go and ran unrecorded, and nothing said so (medium, in the driver).
    - The README and the plain summary claimed two counts without the loopback limit (medium, in the records).
    - The limits said the proxy would see a shared worker, which held only for an address that is not loopback, and they left out a window opened by the page (medium, in the records).
    - The plain summary said every fix had a test that fails without it. Six of the fixes had no such run (high).
    - Low, in the records: a pass written with no count; a summary sentence that contradicted the list of findings left open; the source read placed under "every number is from runs"; a sentence about CI with no source. Low, in the verifier: an empty panel stopped it on a `TypeError` with no message.
23. **A shared worker's request to another loopback port was in neither count.** Shown with the loopback setting taken out of this revision's driver: the proxy has neither the page's request to the other loopback port nor the shared worker's, the log has only the page's, and the run exits 1 on two probes. The context's proxy now takes loopback as well, the file server serves its own origin and writes every other request down, and three probes run before each leg.
24. **A refused request log gave a pass with fewer requests.** Shown by making the attached targets refuse the log: the driver at `e583f29b78e39e9d37b1e74b3fa847a68eaf14aa` passes with `12` requests where a clean run of it has `15`; this one exits 1 and names the two pages and the worker.
25. **A third reading found this report still saying more than was shown.** Two fresh reviewers read the changes from `e583f29b78e39e9d37b1e74b3fa847a68eaf14aa` to `ff521f4f20d1e86967fb2f368d0c28894406c705`: one the two scripts, one the records. The first approved with 2 low findings, each of which would fail a sound run and neither of which lets a request go uncounted; both are left and listed under Still open. The second asked for changes: 2 medium and 4 low findings, all in the wording of this report and of the notebook row.
    - A sentence said the proxy count does not depend on what made the request, where a window opened by the page was not tried (medium). Item 22 said the request log does not reach such a window, which was not tried either (medium).
    - Low: the lists of fixes left three changes out; item 22 did not name its four medium findings; the notebook row said the log covers the page's whole context, that it sees all three probes, and that the probes run "before the run", where they run before each leg; the review line called this reading recorded before it was.
    - All six are corrected in the revision that adds this item. The review of that revision is not in this file: the loop keeps a review as a record on the pull request.
26. **Merging `main` changed the bundle's bytes, after every run above.** `main` was merged into this branch at `2cb4342898a3b1c16e3b2619ce919f618bc57784`. It brought two Rust files of the integer crate from another unit (pull request 233): `native_occurrence/lexical.rs` and `native_occurrence/lexical_commit.rs`. No file of this unit changed. The bundle the build script makes from the merged sources is `9b49f92cf8cb4a30535c2261fc5615d74da5c76d6401910786c7e5add9d309e0` and no longer `f59c5d56dd544a600cbaf5a07fc16e62f2f921c80f3d19bf87117150d6f56000`; the glue and the worker script are the same bytes. The Studio and the command line were rebuilt from the merged sources and the four checks and the instruction audit run again: all pass with the same reply ids (Measurements, "After `main` was merged"). The crate's `cargo test` runs were not repeated with the two files. Another merge of `main` that touches this crate may change the bundle again.

## What changed

Eight commits on `claude/450-studio-answering-model` before this report, the last `6eb04c80e1187861a710fe6043dc21d8c1eb8ddb`.

- **Engine.** `crates/uor-r4-integer/src/wasm_serve.rs`: `wasm_discrete_reply` behind `reader-serving`; `wasm_discrete_info` reports the reader's SHA-256. `wasm_bindgen_exports.rs`: the `replyDiscrete` export. `web/studio/build_serve_wasm.sh` and `verify_studio_worker.mjs` build the bundle with `reader-serving`.
- **Worker.** `web/studio/assets/js/uor_model_worker.js`: it admits the carrier's schema; a `reply` action takes ids and returns ids; on a reader-carrying artifact `generate` builds the `User:` / `Assistant:` prompt with empty earlier replies, returns an empty reply with `stoppedBy: 'no-question'` when no form is held, and keeps the ladder's continuation as `fallbackText`. `reader_mode: 'raw'` and a prompt given as ids keep the engine's raw behaviour.
- **Parity gate.** `web/studio/verify_reader_parity.mjs` runs the command line, the engine under Node and the worker under Node, takes a browser report, and fails on any differing id. `web/studio/reader_parity.html` with `assets/js/reader_parity_page.js` is the browser page. `web/studio/verify_reader_browser.mjs` serves the page or the built Studio on a loopback port, drives headless Chrome over the DevTools protocol and counts the requests that leave the origin, in the DevTools request log and at a proxy.
- **Studio.** `foundry/studio/shell/uor-r4-runtime.mjs`: one entry, `uor-r4:m2-question-reader`, listed only with a same-origin or loopback mirror; the load checks the tokenizer's hash before fetching the artifact, the artifact's length and hash, and the reader, parent and tokenizer the engine reports; replies go through the worker. `chat-model-route.mjs` admits the name. `r4-agent-loop.mjs` gives the reader the bare user sentence, with no grounding text, system prompt or tool round. `tools/reader_model_entry.test.mjs` held ten tests at that commit. The two Qwen3 entries are unchanged and Qwen3 stays the default.
- **Records.** This report, [NATIVE-SPACE.md](NATIVE-SPACE.md), one row in `docs/research/notebook/m4-serving.md`, one dated paragraph in the roadmap item, and a section in `web/README.md`.
- **After the first review**, in commit `e583f29b78e39e9d37b1e74b3fa847a68eaf14aa`. No Rust file, and neither the worker script nor the bundle, changed.
  - `uor-r4-runtime.mjs`: a reader worker that raises an error, or whose load is refused, fails or is cancelled, is stopped and its owed requests are rejected; each worker's listeners hold that worker and no other. `reader_model_entry.test.mjs` now holds thirteen tests.
  - `verify_reader_parity.mjs`: the controls check the reason given for each refusal and have a passing twin where one exists; a failed conversation, a Chrome report from another engine, glue or worker file, a Chrome report whose own verdict is not `pass`, and an unknown flag each fail the run.
  - `reader_parity_page.js`: a request the worker does not answer in 120 s ends the page as failed; the report carries the hashes of the engine, glue and worker files the origin served.
  - `verify_reader_browser.mjs`: an empty panel and a short or missing count fail; the page runs in a browser context whose proxy is the script's own file server, and Chrome's own requests go to a second listener; a probe request shows both instruments count before their zeros are believed; workers are held at their start; WebSockets are counted; the Studio run requires an active service worker; the browser is stopped and the report written whatever fails.
- **After the second review**, in commit `ff521f4f20d1e86967fb2f368d0c28894406c705`. Two scripts and the records changed. No Rust file, no Studio source, and neither the worker script nor the bundle, changed.
  - `verify_reader_browser.mjs`: the page context's proxy takes loopback addresses too; the file server serves requests for its own origin and writes every other down; a request to another loopback port, and one from a shared worker, are probed before each leg; a target that refuses the request log fails the run; the report says how many targets of each kind were attached.
  - `verify_reader_parity.mjs`: an empty panel is refused before its first row is read, with a message.
- **`main` merged**, at `2cb4342898a3b1c16e3b2619ce919f618bc57784`. No file of this unit changed. Two Rust files of the integer crate came with it, and the bundle built from the merged sources has other bytes (item 26).
- **After the third reading**, in the commits after that merge: this report and the notebook row only (items 25 and 26). No script changed.

No artifact byte changed. Nothing was trained. No model file is committed. `dev-test.*` was not opened.

## Measurements

Inputs, all on Wick:

| File | SHA-256 | Bytes |
|---|---|---|
| Carrier | `604fcd03da9aa400a28756037e11fc5dce7bc95400ccac5c68a733c8d1a7e4dd` | 122,111,038 |
| Reader file | `44574adb84fd0c4cd30e8c182cf0f835b5d0348618b6b248b23c2c5742972c3c` | 35,574,650 |
| Parent, M1 seed-1 | `04652a3de8e966a23539b04fbd77c7d9872d9f13a541fcb224d48e766e2c147d` | 86,536,132 |
| Tokenizer | `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377` | 265,393 |
| Panel `m2-reply512` | `40e12f873873313bf3fe3bfb2bd25dade49a9040ed8ae11e481b61e7ec297f2e` | 512 rows |
| WASM bundle | `f59c5d56dd544a600cbaf5a07fc16e62f2f921c80f3d19bf87117150d6f56000` | built at `5ff6496c2b3eb9bb370b248fbf26fb7e886a2c4f`, and the same bytes when rebuilt at `e583f29b78e39e9d37b1e74b3fa847a68eaf14aa` |
| Engine glue script | `d97ac6d53c53b9d014c751ad32806cc1f398bccad0c4bf138c30670def91aee3` | |
| Worker script | `44273c803e75b5c41223d5ca7e8e6facc12304f959f4c73c99595ea239e74eec` | |
| Command-line binary | `a3037880935ab99a5151ae3fac8f02e80ca53dc720dadbe369986c8bb729c3f7` | |

The rebuilt carrier's hash is the one in the claude-443 decision card.

The run figures below (reply parity, controls, live chat, request counts, Chrome timings) are from runs made after the second review's fixes, with the scripts of this revision and the bundle and command-line binary in the table above. The reply counts and hashes are the same as in every earlier run. The runs made after `main` was merged, with the rebuilt bundle and binary, are under their own heading further down. The source read that ends this section is a reading at an older commit and not a run.

**Reply parity, limit 48, 512 rows.** The stream hashed is, for each row, the reply length as a little-endian `u64` and then each id as a little-endian `u32`.

| Host | Rows equal to the reference | Reply ids | SHA-256 of the stream |
|---|---|---|---|
| Command line, x86_64 Linux | 512 of 512 | 6,664 | `4554ffd949cfa82a4026619701d3f64e36b615f0aca5d05b383408d7ffe2a1f6` |
| Engine under Node | 512 of 512 | 6,664 | the same |
| Studio worker under Node, by ids | 512 of 512 | 6,664 | the same |
| Studio worker under Node, by chat messages | 512 of 512; prompt ids equal to the panel's on 512 of 512 | 6,664 | the same |
| Headless Chrome 157, parity page | 512 of 512 | 6,664 | the same |

The command line's served-words hash is `440d7cd0df34c1553fc72dab09030f88a1275f4a94d007f45200f121a46923de`, the value claude-443 recorded for this reader.

**Controls**, nine, all under Node. Each refusal is checked by the reason it gives.

- The carrier with one byte changed and changed back loads and names the same reader. With one reader byte changed, and with one parent byte changed, the load is refused: `question reader or parent binding mismatch`.
- A reply asked of the parent alone is refused by the engine (`this artifact carries no question reader`) and by the worker. Generation asked of the parent alone is refused by the worker.
- A prompt ending in the last id of the vocabulary is answered. The same prompt ending in the id after it is refused: `a prompt id is past the vocabulary`.
- A limit of two gives a prefix of the limit-48 reply.

**Live chat through the worker under Node**, 512 rows, each row's turns sent one at a time:

| Mode | Last reply equal to the reference | Told turns with no form | Same question asked again |
|---|---|---|---|
| Chat (earlier replies written empty) | 512 of 512 | 512 of 1,024 | 254 of 512 |
| Raw (earlier replies fed back) | 36 of 512 | 512 of 1,024 | 36 of 512 |

The worker failed on 0 conversations in either mode.

**HTTP and WebSocket requests that leave the origin: two counts, each made to show on every run that it counts.** The page runs in a browser context of its own. That context's proxy, for every address and for loopback too, is the script's file server: it serves requests for its own origin, writes any other down and forwards nothing. A proxy belongs to the context and not to a page or a worker: the probes show it counting a page's request and a shared worker's. A window opened by the page was not tried, and the proxy does not see UDP. The DevTools request log covers fewer things: the pages the script opens, and the frames, dedicated workers and service worker Chrome attaches under them, each held at its start until the log is on. A target that refuses the log fails the run. Three probes run before each leg. A page in the same context asks for a `.invalid` address and for another loopback port, and both counts must have both requests. A shared worker, which the log does not reach, asks for that other loopback port, and the proxy must have its request. Chrome's own requests go to a second listener and are counted apart.

| Run | Requests in the log | Targets attached | To another origin | From the page's context at the proxy | Probes as required | Chrome's own, refused |
|---|---|---|---|---|---|---|
| Parity page, 512 rows | 17 | 2 pages, 1 worker | 0 | 0 | 3 of 3 | 2, to `clients2.google.com` and `www.gstatic.com` |
| Built Studio, 8 conversations | 617 | 2 pages, 1 frame, 48 workers, 1 service worker | 0 | 0 | 3 of 3 | 2, to the same two hosts |
| Built Studio, 512 conversations | 617 | the same | 0 | 0 | 3 of 3 | 6, to those two, `optimizationguide-pa.googleapis.com` and `accounts.google.com` |

In each run the shared worker's request was at the proxy and not in the log, and no target refused the log. The two pages are the probe's and the leg's. The log's totals include the probe requests and the page that makes them. The two counts of requests elsewhere leave the three probes out.

**Headless Chrome, parity page.** Artifact load 1.711 s. The 512 rows took 0.281 s of wall time with worker round trips and 0.042 s inside the engine. The page was served the engine, glue and worker files hashed above. 0 page errors.

**Headless Chrome, the built Foundry Studio (488 files), Home Chat.** Models listed: `uor-r4:qwen3-0.6b`, `uor-r4:qwen3-1.7b`, `uor-r4:m2-question-reader`; the default is still `uor-r4:qwen3-0.6b`. The reader loaded 122,111,038 bytes in 1.909 s with its hash verified. 512 of 512 conversations ended in the reference reply. 1,536 user turns were sent, mean 15 ms a send. The Studio's service worker (`/sw.js`) was active with 2 caches. 0 page errors. The 8-conversation run: 8 of 8, 24 user turns, mean 9 ms a send.

**After `main` was merged** (item 26). Sources: commit `2cb4342898a3b1c16e3b2619ce919f618bc57784`, with this unit's files as at `ff521f4f20d1e86967fb2f368d0c28894406c705`. Before the copy to Wick, a checksum comparison of `crates/`, `Cargo.toml` and `Cargo.lock` with Wick's copy named exactly the two files of item 26. `build_foundry_studio.sh` exit 0, 488 files. Bundle `9b49f92cf8cb4a30535c2261fc5615d74da5c76d6401910786c7e5add9d309e0`; glue and worker script unchanged; command-line binary `dd4fdf488e8b96880287d95c7f023537f34386f4af5d4a485dba68f2aa9fc8c5`. Verify scripts unchanged.

| Check, with the rebuilt bundle and binary | Result |
|---|---|
| `verify_reader_parity.mjs` with the Chrome report and the recorded hash | `equal`, no failure, exit 0. Command line, engine under Node, Studio worker by ids and by chat messages, and Chrome: 512 of 512 each, 6,664 ids, stream hash `4554ffd949cfa82a4026619701d3f64e36b615f0aca5d05b383408d7ffe2a1f6`. Nine controls as before. Live chat as before: 512 of 512; 512 of 1,024 told turns with no form; 254 asked again; raw mode 36 and 36; 0 failed rows. |
| `verify_reader_browser.mjs page` | pass, 512 of 512. 17 requests in the log, 0 to another origin, 0 at the proxy, 3 of 3 probes, Chrome's own 2. Load 1.764 s, engine 0.0455 s. |
| `verify_reader_browser.mjs studio --rows 8` | pass, 8 of 8. 617 requests, 0, 0, 3 of 3 probes, Chrome's own 2. Load 1.993 s, mean 12 ms a send. |
| `verify_reader_browser.mjs studio --rows 512` | pass, 512 of 512, 1,536 user turns. 617 requests, 0, 0, 3 of 3 probes, Chrome's own 7, to the same four hosts. Load 2.091 s, mean 18 ms a send. |
| `scripts/audit_zero_matmul_wasm.py --serving --call-graph` on the rebuilt bundle | 7 of 7 pass, float 0 and unclassified 0 on each; `step` 152 integer multiplies and 24 integer divides, as before. `replyDiscrete`: `NOT_RUN` (item 9). |

The targets attached and the service worker's state were the same as in the table above, and no target refused the log. Report files on Wick: `parity-r4.json` (`77401b54c6cda47b7634bb9e78a67c273e42eb025bc23375e7113fc3aeb018b6`), `browser-page-r4.json` (`53fb64bae3159c5001f0f14e5a1074db51930c9c444b52cec341f00c53addbc2`), `browser-studio-r4-8.json` (`1f8d68cb31f6248822093f7acdd10e94a8ab9e1280d8143ee1d289ef44379a6c`), `browser-studio-r4-512.json` (`834ac0994cf4fee116a917ea43dfb8585177bea0a56ddbdfdd0ec09eb87397a0`).

Report files of the runs before the merge, on Wick, under `~/work/claude/c450/`: `parity-r3.json` (`78d2f2f9a35d7abee076ad2b30e6530eadfa75a5b99896354da7ff91019ea9ed`), `browser-page-r3.json` (`7d68f06326a67c2d52cc3a002d2e40b80c05ec7d141991cd073e01c4f67f935c`), `browser-studio-r3-8.json` (`475e013758174afabcadde7c576ed32db2073afba3d43d608d64d9f63c553307`), `browser-studio-r3-512.json` (`36e0ae19c30b8f391da04ab3849417b0fd4657e3b75b002d4af345907dd6470b`). They are not in the repository.

**Source read against §3.3**, at `6eb04c80e1187861a710fe6043dc21d8c1eb8ddb`, of `crates/uor-r4-discrete/src/conjunction.rs` before its test module and of `conjunction/{told,saved,route,kin,trunk_key,bind}.rs`:

- No `f32` or `f64` token in those files, in `wasm_serve.rs`, in `wasm_bindgen_exports.rs` or in `question-reader-d11.rs`.
- Every product of two values is one of four kinds: a prime-pair address (`primes[a] * primes[b]`), a cross-multiplied comparison of two ratios, index arithmetic (`frame * kept + turn`), or a shift amount.
- The octonion `product` in `bind.rs` is called when a bind table is built from a codebook and by a census. At load the table's words are read from the file and checked. A reply calls `BindTable::address`, which is a table read.
- No sum over products of two vectors and no row-by-column loop was found. This is a reading by the author, not a measurement.

## Checks run at the head

Run on Wick unless stated. This unit's Rust files at this report's head are those of `6eb04c80e1187861a710fe6043dc21d8c1eb8ddb`; two other Rust files of the integer crate came in with `main` (item 26). The JavaScript sources are this revision's: the changed files were copied to Wick and their SHA-256 compared with the laptop's (`verify_reader_browser.mjs` `626f478cc3f23b012401e4d13d4a0921357e7f7226edfdf9c3208ab97bb2b16e`, `verify_reader_parity.mjs` `a97864c7fd886a066208dfed25f747f53486030e63244c5eae6bd001e7b699ef`, `reader_parity_page.js` `fa6ff3af76265d7d36acd5e5ccb9d9b295efb2c49133f3885c6f353f523b3d49`).

Run at the merged sources, `2cb4342898a3b1c16e3b2619ce919f618bc57784`, with the rebuilt bundle and command-line binary:

- `build_foundry_studio.sh`: exit 0, 488 files, holding neither verify script. `cargo build --release --locked -p uor-r4-integer --features reader-serving --bin question-reader-d11`: exit 0.
- `verify_reader_parity.mjs` with the Chrome report and the recorded hash: `equal`, exit 0. `verify_reader_browser.mjs page`, `studio --rows 8` and `studio --rows 512`: pass, exit 0 each.
- The instruction audit on the rebuilt bundle: 7 of 7 pass.

Run at `ff521f4f20d1e86967fb2f368d0c28894406c705`, with the bundle built before the merge. The revisions since change this report and the notebook row and no script, so "this one" below is that commit's script:

- `verify_reader_parity.mjs` with the Chrome report and the recorded hash: verdict `equal`, no failure, exit 0.
- `verify_reader_browser.mjs page`: pass, 512 of 512. `verify_reader_browser.mjs studio --rows 8`: pass, 8 of 8. `--rows 512`: pass, 512 of 512.
- `reader_model_entry.test.mjs` on the laptop: 13 of 13. `node --check` on the two scripts changed since `e583f29b78e39e9d37b1e74b3fa847a68eaf14aa`, on the laptop: exit 0.

Run at `e583f29b78e39e9d37b1e74b3fa847a68eaf14aa` and not again. The two scripts changed since are not read by these, and the built Studio holds neither:

- `build_foundry_studio.sh`: exit 0, 488 files; the bundle and the worker script have the hashes above.
- `node --test` on seven Studio test files on Wick: 53 tests, 51 pass, 2 fail (item 13). `reader_model_entry.test.mjs` there: 13 of 13.
- `node --check` on the four scripts that commit changed, on the laptop: exit 0.

Fixes shown by a run without them:

- The runtime's first-review fix set aside: `reader_model_entry.test.mjs` gives 9 pass and 4 fail. Three one-line changes to the runtime each make exactly one test fail: dropping the `sha256_verified` check, counting every mirror as off-origin, and loosening the tokenizer-label check.
- An empty panel in the driver: the driver before the first review exits 0 with "0/0 all rows equal"; this one exits 1, "the panel has no rows".
- One conversation forced to count as failed, and a Chrome report naming another engine file: this verifier gives `differs` and names both; the verifier before the first review gives `equal`, exit 0.
- A Chrome report whose own verdict is `fail`: this verifier gives `differs`, exit 1; the same script with that one check taken out gives `equal`, exit 0.
- A misspelt flag, `--browser-reprot`: the verifier before the first review ignores it, compares no Chrome report and gives `equal`, exit 0; this one stops on "unknown argument", exit 1.
- The service worker held at its start (item 19): the Studio run fails; with the fix it passes.
- The loopback setting taken out (item 23): exit 1 on two probes; with it, pass.
- Attached targets made to refuse the log (item 24): the driver at `e583f29b78e39e9d37b1e74b3fa847a68eaf14aa` passes with 12 requests; this one exits 1.
- An empty panel in the verifier: at `e583f29b78e39e9d37b1e74b3fa847a68eaf14aa` it exits 1 on a `TypeError` with no message; this one exits 1 with "the panel has no rows". Neither prints a report. This is a clearer message, not a false pass caught.

Checks seen to fail when they should, which are not fixes:

- A wrong recorded hash: verdict `differs`, exit 1.
- A request that reaches the page's proxy fails the run. Five runs failed that way, each on requests Chrome made for itself: one with a single proxy for the whole browser and four with the context's own (items 20 and 21).
- The shared worker's probe aimed at the page's own origin, in a copy of this revision's driver with that one line changed: exit 1 on that probe alone, with 512 of 512 replies equal. Run after the third reading, whose scripts reviewer named it as a gate to run.

Changed after a review and not shown to matter by a run without the change. Where one of these was run, the run passed, and no run was made in which it had to fail:

- The reason checks in the controls. Each control passes with the reason quoted above; no run was made in which a refusal came for another reason.
- WebSocket counting in the request log. No page here opens a WebSocket.
- The parity page's 120 s limit on a request to its worker.
- The driver's refusal of a short or missing count in the page's report.
- The driver's refusal of a misspelt flag. The driver before the first review was not run with one.
- A Chrome report made with another glue or worker file. Only another engine file was run.
- The first probe, to an address that is not loopback. No run was made with a proxy or a log that misses it.
- Frames, dedicated workers and the service worker held at their start until the log is on. No run was made without the hold. Item 19's run shows only the release that follows it: with the service worker held and not released, the Studio run fails.
- The driver stopping the browser and writing its report whatever fails.
- The count of attached targets in the driver's report, which is a new field and not a check.

Run at `6eb04c80e1187861a710fe6043dc21d8c1eb8ddb` and not again. No Rust file of this unit changed since. The two Rust files that came in with `main` (item 26) were in none of these runs, and the audit line here is the one on the bundle built before the merge:

- `cargo test --no-fail-fast -p uor-r4-integer --features reader-serving`: 85 test targets, 1,026 passed, 48 failed, 10 ignored. With `--features serving-wasm` and no reader: 84 targets, 1,024 passed, 48 failed, 10 ignored. The 48 failing tests have the same names in both runs and sit in 12 targets (item 14). The second Done-Check line, "host tests pass", is therefore not shown on Wick. The `fmt / clippy / tests / no_std / κ` job in `.github/workflows/ci.yml` runs `cargo nextest run --workspace` with default features, which do not include `reader-serving`. That is read from the workflow file and not taken from a CI run; no CI job ran this crate's tests with the reader feature.
- `cargo test -p uor-r4-reader-runtime`: 105 passed, 0 failed.
- `cargo check -p uor-r4-integer --target wasm32-unknown-unknown --features reader-serving --lib`: exit 0.
- `scripts/audit_zero_matmul_wasm.py --serving --call-graph` on the bundle: 7 of 7 pass, float 0 and unclassified 0 on each; `step` counts 152 integer multiplies and 24 integer divides, which D80 and D81 allow. `replyDiscrete`: `NOT_RUN` (item 9).

Review: five fresh reviewers at `1eaa0ee974afab291a1d30dc800b8c886a88dade` (item 18), four at `e583f29b78e39e9d37b1e74b3fa847a68eaf14aa` (item 22) and two at `ff521f4f20d1e86967fb2f368d0c28894406c705` (item 25). The review of this file's last revision is not in this file.

## Skills used

`.agents/skills/native-space-cycle/SKILL.md`, for the five items in [NATIVE-SPACE.md](NATIVE-SPACE.md). None beyond that and the loop's own steps.

## Still open

- **Release.** The owner's words on hosting the carrier and its tokenizer in public. With them, the entry's two addresses are set and the Studio is published from clean `main`.
- **Instruction count of the reply path.** A row for `replyDiscrete` in the WASM audit, selected by its own flag so that bundles built without the reader still pass.
- **The registered M7 protocol.** Untouched by this unit: it still needs the accepted `UORLUT01` artifact.
- **A reader that keeps told turns.** A later development reader, SHA-256 beginning `5aa32190`, is not what this unit serves. Whether it removes items 5 and 6 is unmeasured.
- **Other browsers and machines**, and a visible window.
- **CI.** No job builds the Studio or runs the web checks; `studio.yml` is missing from the Foundry folder.
- **Limits of the two request counts.** Both count HTTP and WebSocket requests. Neither sees UDP, so a WebRTC connection would be missed by both. The proxy count covers the page's whole browser context: a shared worker is probed on every run; a window opened by the page was not tried. The DevTools log covers pages, frames, dedicated workers and the service worker, and does not reach a shared worker. The proxy's zero depends on three Chrome flags (item 20). Chrome's own requests are counted and not judged.
- **Two low findings of the third reading, left as they are.** Both are in the driver and both would fail a sound run. A WebSocket from the page to its own origin reaches the proxy as a `CONNECT` and would be counted as going elsewhere; no page here opens one. A target that Chrome is closing may answer the request-log command with a message other than the one the driver lets pass, and would then be named as refusing the log; this depends on timing and did not happen in the runs above.
- **Six low findings of the second review, left as they are.** In the runtime: the guard that keeps a loaded Qwen3 model's state when a stale reader worker stops has no test, and the failed-load path clears that state without the guard; by reading, nothing reaches either today. In the driver: a missing build file or a bad argument stops it before any report is written, with a message and a non-zero exit; a page call that never settles while Chrome stays up hangs the run; WebRTC is not forced through the proxy. In the parity page: the 120 s limit also covers the artifact load, so a slow machine could fail a sound run.
- **Four low findings of the first review, left as they are.** In the worker: a load refused for its hash leaves the engine's handle unfreed; a reply limit above 256 is refused where it could be capped; on a turn with no question the tokens-per-second figure is computed from the fallback text's ids; raw mode writes the shown replies into the history.

## Plain summary

The model that answers questions now runs in the browser Studio. On 512 test conversations the browser gives exactly the reply the command line gives, token for token, and the built Studio's chat ends all 512 in the expected answer. While it did, the Studio's page made no HTTP or WebSocket request outside its own address, by two separate counts that each have to show on every run that they count; Chrome itself tried to reach Google services, and those calls were refused and counted apart. When `main` was merged in afterwards, the engine file's bytes changed with another unit's code; the Studio and the command line were rebuilt, and the parity and browser checks passed again with the same replies; the crate's own tests were not run again. Two rounds of review and a third reading of the last changes found real faults in the checks, in this report's wording and in how the Studio handles a model load that fails. The high and medium ones are fixed. The report lists which fixes were shown by a run without them and which were not, and twelve low findings are left and listed. It answers the kind of question it was trained on and nothing else: a second statement gets an answer nobody asked for, and a repeated question is right about half the time. It is not on the public Studio, because putting the model file online is a release that waits for the owner. The M7 milestone count does not move.
