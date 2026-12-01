# Report: release of the answering reader's artifact and its entry in the Studio (`claude-452`)

Lab: claude. Item: [m7-parity-library-cli-browser](../../../../roadmap/items/m7-parity-library-cli-browser.md). References #94 and #31. Order: [ORDER.md](ORDER.md). Model card as uploaded: [MODEL-CARD.md](MODEL-CARD.md).

Every claim below is [claude]'s. Counts are exact. A check that did not run is written `NOT_RUN`.

The owner's release, in the [claude] chat on 30 November 2026 at about 00:15 UTC. [claude] asked: "Do I have your words to host the reader's carrier publicly and publish the Studio with it — yes, release it, or not yet?" The owner's answer: "Yes, release it".

## What did not work

1. **The publish and the live check are not in this report.** The publisher needs a clean checkout of merged `main`, so the public Studio is published after this pull request merges. Until then the public Studio lists two Qwen3 packs and not the reader. ORDER's third Done-Check line is open at the merge. The publish result, the new `gh-pages` head, the rollback command and the live check go on pull request 237 as a comment and on the bench as a line. The publish was rehearsed before the merge with nothing pushed (Measurements). The publisher's dry run stopped at item 18, and comparing the tree staged for that rehearsal with the live tree showed item 10.
2. **The model card had four errors before upload.** The draft gave the reader in this file the `m2-fresh256b` count of 124 of 128; that count belongs to a sibling reader file whose SHA-256 begins `9db7e834`. It gave the header as 256 bytes in the wrong order, where the file has an 8-byte magic, an 8-byte length and a 240-byte JSON header. It called the reader the project's first model that answers a question, with no record behind the claim. It swapped the 254 and the 36 of the two chat modes. A fresh reader and [claude]'s own check against the records found these. A second fresh reader found two more wordings: an overlap between training values and fresh panels stated as impossible where the record gives an estimate, and CPU and GPU steps worded unevenly. All were corrected before anything was uploaded. No third reader read the final card.
3. **The first fresh reader ran out of context** after checking 2 of 7 records, and its one high finding was a misreading. A second reader, given exact line ranges, finished.
4. **The Hugging Face repository holds a fifth file.** Hugging Face created `.gitattributes` when the repository was created. ORDER's stop list names four files. This unit did not upload the fifth and left it in place.
5. **No service worker controlled the page in the no-mirror browser check.** A plain static file server gave the built Studio to the laptop browser, and the service worker's registration did not complete there (console: "An unknown error occurred when fetching the script"). A probe that [claude] ran on that page found `/sw.js` answering 200 and no worker in control, and the console has a second error, a 404. The probe itself asked for `service-worker.js` and got a 404, so that second error may be the probe's own request and not the page's. The cause of the failed registration was not found. So the public download was not tested with the service worker in control. By reading, the service worker passes a shell page's request to another origin straight to the network (`sw.template.js`, lines 240 to 242); that is a reading, not a measurement. The headless-Chrome Studio legs do run with the service worker active, and they read a mirror.
6. **The browser did not show the byte counts or hashes of the public download.** Resource timing reports 0 bytes for a response from another origin. That the bytes were checked in the browser rests on the runtime's own check, which refuses a file whose SHA-256 differs, and on the entry test. The hashes of the public files were measured by an anonymous `curl` download. This check also left no saved report: what is written here about it was copied by [claude] from the browser tool's output. The page, parity, Studio-8 and Studio-512 reports named in the checks list are files on Wick.
7. **The download starts with no consent question.** `ensureModelLoaded` and `generate` allow a download from another origin by default, and the Studio's three callers pass no override. The first message to the reader therefore downloads the tokenizer's 265,393 bytes and then the artifact's 122,111,038 without asking, as the Qwen3 packs do. The entry test covers the refusal for a caller that turns the default off; no Studio caller does. This unit did not change it.
8. **The whole Studio test folder fails tests on Wick, with and without this change.** On the partial copy of item 10, with the two changed files at their `origin/main` bytes: 507 tests, 424 pass, 83 fail. On that copy at this unit's bytes: 509 tests, 426 pass, 83 fail, the same 83 names. On the complete tree of commit `c02a727c4bf9075d715bb5f322b0226185cec056`: 509 tests, 428 pass, 81 fail. All 81 names are among the 83. The two that no longer fail are "Stage A4 buildStandardsIndex and host.js wire verdant-3d template cleanly" and "Stage A5 vTensor quarantine doc, standards index, host bridge, and Cargo quarantine hold". The comparison with `origin/main` bytes was not repeated on the complete tree. In the complete tree's log 136 lines contain `ENOENT` and 32 lines name `web/studio/foundry/.github/workflows/studio.yml`, which `origin/main` does not hold. The 81 failures were not sorted by cause.
9. **Two Wick build starts failed** on path dependencies the source copy lacked: `third_party`, then `docs/labs/m1-d11-artifact-scorer/instrument`. Both were copied in and the third start built.
10. **The first Wick build came from a partial copy of the sources, and one of its files was short.** That copy was a `git archive` of commit `78d6df2e84c7057d6f1e5fb057f14055fa0db397` for `crates`, `web`, `scripts`, `xtask`, `tools` and the manifests, the two folders of item 9, and the two changed Studio files. It had no `CHARTER.md`, no `AGENTS.md` and no `docs/integration/DECISIONS.md`. `scripts/studio/build-standards-index.mjs` reads those three and gives an empty text for a missing file with no error. The built `standards-index.json` therefore had 16 sections in 23,084 bytes, where the live page's has 38 in 59,009. No check of this unit or of `claude-450` reads that count. It was found by comparing the publisher's staged tree with the live tree file by file. The Studio was then rebuilt on Wick from every tracked file of commit `c02a727c4bf9075d715bb5f322b0226185cec056`: 32,754 files, one SHA-256 list of them made on each machine, the two lists equal (list SHA-256 `ee1ba054c97df1104c4d2ea12ff3559a37478fc5fc763041f9881442a59eacac`). The rebuild's index has 38 sections. Its bundle and command line have the SHA-256 of the first build. Four files of the built Studio differ between the two builds: `manifest.json`, `provenance.json`, `standards-index.json` and `sw.js`. The measurements below are the rebuild's unless a row says otherwise.
11. **One conversation, not a panel, in the no-mirror check.** It sent three turns once.
12. **`NOT_RUN` in this unit.** Any browser but Chrome 156 on macOS, headless Chrome 157 on Linux and headless Chrome 158 on macOS. A phone. The registered M7 bar `m7-parity-prompts-v1`. An instruction count of the reply path, as in item 9 of the `claude-450` report. The comparison of item 8 on the complete tree.
13. **Slips while running.** Wick's `src` and `target` were removed minutes before the release was approved, which cost a rebuild. A detached build kept its `ssh` attached. A `cd` into the scratchpad reset the shell's folder, twice. An unquoted glob aborted two searches. The preview tool looked for its launch file in the main checkout, so the static server ran as a background command and was stopped by its process id. The copy of the complete tree to Wick was started with both a pipe and a redirect on the same input; the shell joined the two and the hash lists show the copy is complete, but the command was wrong. A first comparison of failing test names ran on unsorted lists and was redone sorted. No result in this report rests on one of these: the hash lists check the copy, and the comparison was redone. Items 10 and 18 are slips that would have changed what was published.
14. **The reader answered a statement nobody asked about.** In the no-mirror conversation the second told statement, "I currently live in violet hillside.", got the reply "Your job is azure orchard.". On the 512 conversations of the built Studio, 512 of 1,024 told turns got an answer in place of the no-question notice. The model card says so under "What it does not do". This unit did not change it.
15. **The artifact's bytes come from a second host.** `huggingface.co` answers the artifact's address with a redirect to `us.aws.cdn.hf.co`. The runtime's consent record and its provenance name `huggingface.co`. The SHA-256 check is what ties the bytes to the entry.
16. **The guard for an entry with no source has no test now.** The shipped entry always has a source, so that branch cannot be reached through it, and the case that covered it is one of the two that were replaced.
17. **Two fresh readers read head `38a69a47c6dba66a6060fc3ba0bfd6fd81b987cd`.** The reader of the code approved, with 3 low findings and one note: items 15 and 16 are two of them and are left; the date in the runtime's comment is the UTC date and was left; the note asked for an anonymous download from the pinned address, which had been made. The reader of the records asked for changes, with 3 medium and 6 low findings, all in wording: a releases row that said the Studio reads the file before the public page is published, item 14 missing from this section, and no word that the no-mirror check left no saved report, then six smaller ones. All nine are corrected in the commit after that head.
18. **The publisher's own Studio check failed on this change, after a counted approval and green CI.** `web/studio/verify_foundry_studio.mjs` asserted that the Studio lists exactly the two Qwen3 packs. This unit's entry makes the reader always listed, so the check stops there: "Expected dual built-in models", with the three names it got. Earlier heads of this report wrote that check `NOT_RUN` and said the publisher would run it before the push. Head `0e6a0299908e84e2873dd0a5d1d7b3c0622f56f5` had its approval and ten green checks with the fault in it, because no CI job runs the web checks and [claude] had not rehearsed the publisher. The fault was found by a dry run of the publisher from a clean clone at that head. By [claude]'s reading of the publisher, which runs this check before it pushes, a publish from `main` at that head would have stopped here and needed a second pull request; that was not tried. The check now expects the three names in order, and one line is added: the default model stays `uor-r4:qwen3-0.6b`. The added line was shown to fail afterwards, in a scratch clone at commit `c02a727c4bf9075d715bb5f322b0226185cec056`: with its expected name changed to `uor-r4:qwen3-1.7b`, the check exits 1 at that line after 5 seconds and prints the default it found, `{"name":"uor-r4:qwen3-0.6b","provider":"uor-r4"}`. The clone's file was then restored. This report's own table had listed three models since its first head.
19. **A third fresh reader read head `0e6a0299908e84e2873dd0a5d1d7b3c0622f56f5`** and approved with 3 low findings, all wording: the publish written as done in two files before it had run; the 404 of item 5 counted as the page's; and three sentences it could not check against what it was given. Commit `c02a727c4bf9075d715bb5f322b0226185cec056` corrects them, except the plain summary's "half of such turns", which is left. That reader did not read the change of item 18, which came after it.
20. **Three more fresh readers read head `47618fbf56c9e40f0ffeece4c1ffc4ff33df6068`, and one of them asked for changes.** The first ran out of context after the check's change, which it found correct by reading, with one low finding: the default-model line had not been shown to fail (item 18 now has that run). It did not reach this report. Two more then read this report's changed lines, half each. One approved with low findings. The other asked for changes with one high, two medium and two low findings. The high one: the plain summary said every check was run again on the rebuild, where the no-mirror browser check was not. The two medium: the publisher's dry run was credited with finding item 10, which the comparison of trees found; and a CI job running that dry run was credited with catching item 10, which it would not. The commit after that head, `f97e562eba5e9e92cbcba4a3377dedfea1615428`, corrects these. One more fresh reader read that commit, found the eight corrections made, and asked for one more correction and a change of tense: the plain summary called the files of the no-mirror check byte-equal in the two builds, where four built files differ, `sw.js` among them. The next commit, `886ee80fe37ef813a20a2c0a8f77cdee0308ffd8`, corrects both. Any later reading will be in the review record on pull request 237, which will be posted after this report's last commit and will list every finding and which were left as they are.

## What changed

In the repository:

- `web/studio/foundry/studio/shell/uor-r4-runtime.mjs`: the reader entry's `artifact_url` and `tokenizer_url`, `null` before, now name the two public files. Both are built from one constant that holds the repository and one full commit hash, so a later commit there cannot change the bytes fetched. A same-origin or loopback mirror is still read in place of them when one is set. The entry stays `primary: false`. The message of the guard for an entry with no source was reworded.
- `web/studio/foundry/studio/tools/reader_model_entry.test.mjs`: two cases replaced by four, 15 tests in the file. The catalog lists the reader with both addresses pinned to one 40-character revision and fetches nothing. A mirror on this origin or on loopback is read in place of the public address, and a mirror elsewhere is never read. Without consent, a caller that turns the default off is refused by name before a byte is fetched. With no mirror the tokenizer and then the artifact are fetched from the public address, and nothing else from there.
- `web/studio/verify_foundry_studio.mjs`: the publisher's Studio check expects the two Qwen3 packs and the reader, in that order, where it expected the two packs; one added line checks that the default model is still `uor-r4:qwen3-0.6b` (item 18). The file is not part of the built Studio.
- `web/README.md`: the reader is public; the Studio reads it from the pinned commit; the Chrome check of the Studio uses a mirror and does not test the public address.
- `docs/products/releases-and-artifacts.md`: one row for the new repository and one clause that points here.
- `docs/research/notebook/m4-serving.md`: one row.
- This folder: `ORDER.md`, `MODEL-CARD.md`, this report.

No Rust file changed. The `crates` tree at this branch is `origin/main`'s, `f1c4bd4f5023630551f5fe88b7a4d3f9dd7b67d4`, at `origin/main` `b78ef180fcd48ce53d16973105eec0d85b262491`.

Outside the repository: the public Hugging Face model repository [`caseyallard/uor-r4-m2-question-reader`](https://huggingface.co/caseyallard/uor-r4-m2-question-reader), MIT, created by this unit, at commit `ebe9540694a3297fb8a21de410d5b31925b21f05`. No artifact byte was changed and nothing was trained.

## Measurements

**The public files**, downloaded with no login from `https://huggingface.co/caseyallard/uor-r4-m2-question-reader/resolve/ebe9540694a3297fb8a21de410d5b31925b21f05/`:

| File | Bytes | SHA-256 | Against the record |
|---|---:|---|---|
| `m2-question-reader.d11` | 122,111,038 | `604fcd03da9aa400a28756037e11fc5dce7bc95400ccac5c68a733c8d1a7e4dd` | Equal to the carrier of `claude-450` |
| `tokenizer-seed-1.json` | 265,393 | `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377` | Equal to the tokenizer of `claude-450` |
| `README.md` | 9,149 | `1b2d74fd01f5d02ba0de49f42363e4734bcd3111d0e4b8d00d0eb72a828c4244` | Equal to `MODEL-CARD.md` at commit `641a03740a54e2bff15ce87ec9492c79c713ce73` |
| `SHA256SUMS` | 253 | `05faaec6a744bc62e97ec5b889f04329e67d622436f11776442ae37442a08aad` | `shasum -c` passes on the three files above |

The repository's public record, read with no login, says it is not private and not gated, with licence `mit`, at that commit. It lists five files: the four above and `.gitattributes` (item 4).

**Cross-origin headers**, asked with `Origin: https://r4-laboratories.github.io`:

| File | Hop | Status | `access-control-allow-origin` |
|---|---|---|---|
| Tokenizer | `huggingface.co` | 307 | the asking origin |
| Tokenizer | `huggingface.co`, cache path | 200 | the asking origin |
| Artifact | `huggingface.co` | 302 | the asking origin |
| Artifact | `us.aws.cdn.hf.co` | 200 | `*` |

**Build on Wick** (x86_64 Linux, CPU only). Two builds: the first from the partial copy, the rebuild from the complete tree of commit `c02a727c4bf9075d715bb5f322b0226185cec056` (item 10).

| Output | First build | Rebuild | Against `claude-450` |
|---|---|---|---|
| `web/studio/pkg/uor_r4_integer_bg.wasm` | SHA-256 `9b49f92cf8cb4a30535c2261fc5615d74da5c76d6401910786c7e5add9d309e0` | The same | Equal |
| `question-reader-d11` | SHA-256 `dd4fdf488e8b96880287d95c7f023537f34386f4af5d4a485dba68f2aa9fc8c5` | The same | Equal |
| Built Studio | 488 files | 488 files | Equal count |
| Sections in `standards-index.json` | 16 | 38 | The live page has 38 |

**The entry test**, `reader_model_entry.test.mjs`:

| Where | Entry | Tests | Pass | Fail |
|---|---|---:|---:|---:|
| Laptop, Node 26.4.0 | At head `38a69a47c6dba66a6060fc3ba0bfd6fd81b987cd` | 15 | 15 | 0 |
| Laptop, Node 26.4.0 | The same head with the runtime's change set aside as a patch, then restored | 15 | 11 | 4 |
| Wick, Node 22.23.4 | The same code bytes, on the rebuild's tree | 15 | 15 | 0 |

The four that fail with the change set aside are the four new cases. The set-aside run was made on the laptop only.

**The `claude-450` checks on the rebuild**, on the 512 rows of `m2-reply512` at a limit of 48, artifact read from a local copy. The first build gave the same counts in every row of this table.

| Check | Result |
|---|---|
| Parity page, headless Chrome 157 | 512 of 512 replies equal to the reference; 6,664 ids; stream SHA-256 `4554ffd949cfa82a4026619701d3f64e36b615f0aca5d05b383408d7ffe2a1f6`; 0 requests to another origin in 17 |
| Four hosts (command line, engine under Node, Studio worker under Node, that Chrome report) | Verdict `equal`, no failures, every host 6,664 ids with that stream hash |
| Live chat under Node, chat mode | Last reply equal to the reference on 512 of 512; the same question asked again, 254 of 512 |
| Live chat under Node, raw mode | 36 of 512 and 36 of 512 |
| Built Studio Home Chat, 8 conversations | 8 of 8 end in the reference reply; 0 requests to another origin in 617; service worker activated |
| Built Studio Home Chat, 512 conversations | 512 of 512 end in the reference reply; 512 of 1,024 told turns shown the no-question notice; 0 requests to another origin in 617; service worker activated |
| Models the built Studio lists | `uor-r4:qwen3-0.6b` (default), `uor-r4:qwen3-1.7b`, `uor-r4:m2-question-reader` |

Both Studio legs read the two files from a loopback mirror, so their zero says nothing about the public address.

**The publisher's dry run on the rebuild.** `scripts/studio/build-and-publish.sh` with `--no-build`, on the laptop, from a clean clone at commit `c02a727c4bf9075d715bb5f322b0226185cec056` holding the rebuild's `pkg`, `pkg-mvm` and `dist`. Nothing was pushed. Exit 0.

| Step | Result |
|---|---|
| `verify_studio_worker.mjs` | "ALL STUDIO WORKER CHECKS PASSED" |
| `verify_foundry_studio.mjs web/studio/dist` | "ALL FOUNDRY STUDIO CDP CHECKS PASSED" in headless Chrome 158.0.8127.38 on macOS, with both Qwen3 pack mirrors; both origin paths list the three models |
| `scripts/audit_zero_matmul_wasm.py` with `--serving --call-graph --tap` | 7 of 7 entries ok, each with float 0 and unclassified 0, on bundle `9b49f92cf8cb4a30535c2261fc5615d74da5c76d6401910786c7e5add9d309e0` |
| Staged Studio | 488 files, 77,037,568 bytes |
| Against live `gh-pages` head `59e5104bb679aabac643ada3c048678c7ebd2dec` | The local publish commit changes 14 files under `studio/`, with 814 lines added and 245 removed. `models.json` is not among them: its blob is the live one. |

The 14 files: `chat-model-route.mjs`, `core.wasm`, `host-bundle.json`, `host.bundle.js`, `manifest.json`, `pkg-mvm/uor_r4_mvm_bg.wasm`, `pkg/uor_r4_integer.js`, `pkg/uor_r4_integer_bg.wasm`, `provenance.json`, `r4-agent-loop.mjs`, `standards-index.json`, `sw.js`, `uor-r4-runtime.mjs` and `uor/js/uor_model_worker.js`. The live page was published from commit `fcf23a04cbf970d6e4acc73b47461fb2cbd27f54`, so the 14 carry every Studio change merged since then, `claude-450`'s among them, and not this unit's alone. Two of the 14 changed with no change to their sources since that commit: `core.wasm` (1,033,712 bytes live, 1,031,805 here) and `pkg-mvm/uor_r4_mvm_bg.wasm` (1,342,080 live, 1,342,033 here). They were built on another machine this time. The Studio check above runs on them and passes; why the bytes differ was not looked into.

The same dry run at head `0e6a0299908e84e2873dd0a5d1d7b3c0622f56f5`, on the first build, exited 1 at the model-list line of `verify_foundry_studio.mjs` (item 18).

**The public address in a real browser, no mirror.** The first Wick build of the Studio, served from a laptop folder at `http://127.0.0.1:4452/`, in Chrome 156.0.8078.100 on macOS (the Claude desktop app's browser pane). No mirror was set by address, by global or in storage.

| Step | Seen |
|---|---|
| Open the model list | Three models, the reader among them |
| Choose the reader | No request to `huggingface.co` |
| Send the first message | Two requests to `huggingface.co` at the pinned commit: `tokenizer-seed-1.json` first, status 200, 283 ms; then `m2-question-reader.d11`, status 200, 4,294 ms |
| "My current job is azure orchard." | The no-question notice |
| "I currently live in violet hillside." | "Your job is azure orchard." |
| "What is my current job?" | "Your job is azure orchard." |

The three replies are the three of the model card's recorded example, and the last is the reference reply of that panel row. The second turn is a told statement, and its reply is an answer nobody asked for (item 14). This check left no saved report (item 6).

## Checks run at the head

The built Studio's code bytes are as in commit `9927986fc65498c058f909dc37e053d3b054ec3b`. Commit `c02a727c4bf9075d715bb5f322b0226185cec056` changes `verify_foundry_studio.mjs`, which is not part of the built Studio, and wording in three documents. Every other later commit of this branch changes documents only. The Wick lines below are the rebuild from the complete tree of `c02a727c4bf9075d715bb5f322b0226185cec056`.

- `node --test web/studio/foundry/studio/tools/reader_model_entry.test.mjs`: 15 of 15 on the laptop at `38a69a47c6dba66a6060fc3ba0bfd6fd81b987cd` and 15 of 15 on Wick. On the laptop, with the runtime's change set aside as a patch and then restored, 11 of 15.
- `node --test` on every test file of `web/studio/foundry/studio/tools` on Wick: 509 tests, 428 pass, 81 fail (item 8).
- `web/studio/build_foundry_studio.sh` and `cargo build --release --locked -p uor-r4-integer --features reader-serving --bin question-reader-d11` on Wick: both exit 0.
- `node web/studio/verify_reader_browser.mjs page`: exit 0, verdict `pass`. Report SHA-256 `a4ca5b73fcba2fb09a3f800db2d41c23444ca8f616eaea8f5e04a84b716d73a1`.
- `node web/studio/verify_reader_parity.mjs` with `--expect 4554ffd949cfa82a4026619701d3f64e36b615f0aca5d05b383408d7ffe2a1f6`: exit 0, verdict `equal`. Report SHA-256 `b39cd7626ab043a01b2437ad5e7f5f516bc8bc95f627cfe8399f9779990b7438`.
- `node web/studio/verify_reader_browser.mjs studio --rows 8`: exit 0, verdict `pass`. Report SHA-256 `a25aaf7ccb1c03866fcbd17c0ceb659e4b2a7a88aa431633c8432c855f5d826d`.
- `node web/studio/verify_reader_browser.mjs studio --rows 512`: exit 0, verdict `pass`. Report SHA-256 `43b1198fa2561cc26894b99efcfcabbbaaedbb6811e893f0b79d2fb192a70b65`.
- `node web/studio/verify_studio_worker.mjs`: exit 0, "ALL STUDIO WORKER CHECKS PASSED".
- `scripts/studio/build-and-publish.sh --no-build` as a dry run on the laptop: exit 0; inside it `verify_studio_worker.mjs`, `verify_foundry_studio.mjs` and `scripts/audit_zero_matmul_wasm.py` all pass (Measurements).
- `node web/studio/verify_foundry_studio.mjs web/studio/dist` in a scratch clone with the default-model line's expected name changed: exit 1 at that line (item 18).
- Anonymous download of the four public files, `shasum -a 256` and `shasum -c SHA256SUMS`: equal and OK.
- The four check reports are on Wick under `~/work/claude/c452` and are not in the repository. The first build's reports are kept beside them in `run1-partial-copy`; their SHA-256s differ from the ones above.
- The no-mirror browser check was made on the first build and not repeated on the rebuild. The rebuild's runtime file and bundle have the first build's bytes.

## Skills used

None beyond the loop's own steps. No model state, training or artifact byte changed, so the native-space cycle had nothing to apply to.

## Still open

- **Publish and live check.** After the merge: a dry run of `scripts/studio/build-and-publish.sh` from clean `main`, its staged tree compared with the live one, the push, and one panel conversation on the live page. Recorded on pull request 237 (item 1).
- **A consent question before the 122 MB download** (item 7). It would change how the Qwen3 packs load as well, so it is its own unit.
- **The public download with the service worker in control**, which the live check is the first to exercise (item 5).
- **A second fresh panel in other wording, changed facts, another lab's check and other browsers**: all as the model card's "What it does not do" lists them. None was moved by this unit.
- **Instruction count of the reply path** and **the registered M7 protocol**: as in the `claude-450` report.
- **CI.** No job builds the Studio or runs the web checks. A job that ran the publisher's dry run would have stopped on item 18 before any review. It would not have shown item 10: a CI checkout is a complete tree, and the dry run does not fail on a short index.
- **A build that stops on a missing standards source.** `build-standards-index.mjs` writes a short index with no error when one of its source files is absent (item 10).
- **Why `core.wasm` and the `pkg-mvm` bundle differ from the live bytes** with unchanged sources (Measurements).

## Plain summary

The model that answers told-fact questions is now public. Its file and its tokenizer are in a Hugging Face repository with a model card that says what was measured, on which file, and what the model does not do. A download with no login returns the recorded bytes. Two other addresses were tried and may read them: the project's public site, asked by header, and a local page in a browser.

The Studio's entry for this model now names those two public files by one fixed commit. In a real browser with no local copy set, the built Studio fetched the tokenizer and then the model from Hugging Face on the first message, and the three-turn test conversation ended in the expected answer. Its second turn was a statement, and the model answered it with a fact nobody had asked for; the model card says it does this on half of such turns. The earlier checks give the same reply ids as before on this build.

Two faults were found late, by rehearsing the publish step before the merge. The publish tool's dry run stopped at its own browser check, which still expected two models and got three. And comparing the files that rehearsal staged with the live page showed that the first build had been made from an incomplete copy of the project: one of its files, the index of the project's rules, held 16 sections where the live page has 38. The check now expects three models. The Studio was rebuilt from the complete project. Every check but one was run again on the rebuild, the publish tool's full dry run among them, with nothing pushed. The one not repeated is the real-browser check against the public address, which was made on the first build; its runtime file and WebAssembly bundle are byte-equal in the two builds, while `manifest.json`, `provenance.json`, `standards-index.json` and `sw.js` differ.

The public Studio page does not show the model yet. It is published from merged `main`, which is the step after this pull request. The M7 headline stays 0 and M2 is not closed.
