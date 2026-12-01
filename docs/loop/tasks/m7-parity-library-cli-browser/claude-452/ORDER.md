# Order: release the answering reader's artifact and list it in the public Studio (`claude-452`)

Lab: claude. Item: [m7-parity-library-cli-browser](../../../../roadmap/items/m7-parity-library-cli-browser.md). References #94 and #31.

- **Prior unit:** `claude-450` (pull request 231, merged at `7f7e686205ae7642f4c3be097d213fa60a73adf1`) served the question reader in the Studio from a local mirror and left step 9 of its ORDER, the release, to the owner's words.
- **Owner release, in the [claude] chat on 30 November 2026, 00:15 UTC.** [claude] asked: "Do I have your words to host the reader's carrier publicly and publish the Studio with it — yes, release it, or not yet?" The owner's answer: "Yes, release it".
- **Milestone:** the M7 headline stays `0`. This unit is the owner-directed release step and moves no headline.
- **Charter:** §3.11 to §3.13. No model file is committed. `dev-test.*` is not opened.

## What is true today

- The artifact (`604fcd03da9aa400a28756037e11fc5dce7bc95400ccac5c68a733c8d1a7e4dd`, 122,111,038 bytes) is on Wick only. The Studio entry's `artifact_url` and `tokenizer_url` are `null`, so the public Studio cannot list it.
- The public Studio was last published on 28 November from `fcf23a04c` and lists two Qwen3 packs.
- The Pages deploy job is off. The Studio is published by `scripts/studio/build-and-publish.sh`.

## Scope

- `web/studio/foundry/studio/shell/uor-r4-runtime.mjs` and `web/studio/foundry/studio/tools/reader_model_entry.test.mjs`
- `web/README.md`, `docs/products/releases-and-artifacts.md`
- `docs/loop/tasks/m7-parity-library-cli-browser/claude-452/**`
- `docs/research/notebook/m4-serving.md`

## Plan

1. **Model card.** Written from committed records only, kept in this folder, read by a fresh reviewer before anything is uploaded.
2. **Upload.** The artifact, its tokenizer, the card and `SHA256SUMS` go to a new public Hugging Face model repository, `caseyallard/uor-r4-m2-question-reader`, MIT like the project's other research artifacts.
3. **Check the public bytes.** An anonymous download returns the recorded byte counts and SHA-256, with a cross-origin header a browser accepts.
4. **Studio entry.** The two addresses are pinned by repository revision. The entry stays non-primary: nothing downloads until the reader is chosen. Its test changes with it.
5. **Checks.** Studio Node tests; build on Wick; the parity and browser legs of `claude-450` still give the same ids; a real browser loads the reader from the public address with no mirror and answers.
6. **Deliver.** Fresh-context exact-head review, merge queue, verify on fresh `main`.
7. **Publish.** From clean `main`: a dry run of the publisher, its staged tree compared with the live one, then the push. The live page is checked and the rollback command recorded.

## Done-Check

- The public files have the recorded hashes.
- The Studio tests pass; the reply ids are unchanged.
- The live Studio lists the reader and answers a panel conversation with the reference reply.
- `REPORT.md` puts what did not work first; one notebook row; `uor-harness loop pr-check` passes.

## Cancel Probe & Stop List

- **Cancel probe:** stop if the public bytes differ from the record, or if a browser cannot read them from another origin.
- **Stop list:** no training; no artifact byte changed; nothing uploaded but the four files named above; no other model released; the two Qwen3 entries unchanged; `deploy.yml` unchanged; no API key read or printed.
