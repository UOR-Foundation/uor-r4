---
license: mit
language:
  - en
tags:
  - uor-r4
  - geometric
  - integer-serving
  - m2
  - pre-alpha
library_name: uor-r4
---

# UOR-R4 M2 question reader, carried in the M1 seed-1 artifact

A research artifact of the [UOR-R4](https://github.com/R4-Laboratories/uor-r4) project, which builds a non-transformer language model from geometry and exact memory and serves it as an integer file. This file answers one narrow kind of question: tell it two facts in a fixed wording, ask about one, and it replies with the fact it was told.

It is pre-alpha and narrow. Read "What it does not do" before using it.

## What it is

- One `UORLUT01` file, schema `uor-r4.lut-discrete-question-reader/1`.
- Its first 256 bytes are the 8-byte magic, an 8-byte length and a 240-byte JSON header. After them come the saved question reader (`UORRDR04`, 35,574,650 bytes) and then the M1 seed-1 artifact, unchanged (86,536,132 bytes).
- The header names the reader and the M1 artifact by SHA-256. The engine checks both when it loads the file.
- The reader is exact memory: a reply is read from saved rows. Its author read the reply path's source and found no floating-point type; that is a reading, not a measurement.
- The M1 trunk takes no part in the read. The two share a file and a vocabulary, so this is **not yet one unified model**.

## Files

| File | Bytes | SHA-256 |
|---|---:|---|
| `m2-question-reader.d11` | 122,111,038 | `604fcd03da9aa400a28756037e11fc5dce7bc95400ccac5c68a733c8d1a7e4dd` |
| `tokenizer-seed-1.json` | 265,393 | `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377` |

`SHA256SUMS` lists both and this card. The tokenizer has the SHA-256 that [`caseyallard/uor-r4-m1-model`](https://huggingface.co/caseyallard/uor-r4-m1-model) lists for its `tokenizer-seed-1.json`.

| Part inside the artifact | SHA-256 |
|---|---|
| Question reader `UORRDR04` | `44574adb84fd0c4cd30e8c182cf0f835b5d0348618b6b248b23c2c5742972c3c` |
| M1 seed-1 artifact | `04652a3de8e966a23539b04fbd77c7d9872d9f13a541fcb224d48e766e2c147d` |

## How the reader was made

- **Data:** 20,000 synthetic conversations, seed 1, drawn by the project's `conjunction-probe m2-format` from one published wording family: four statement openings, twelve questions and two reply openings. SHA-256 of the training tokens: `bfbf581256a1ef332c005134cfaeefc3bcd0d9653281fa248cab84c0bc0bfc24`.
- **Values:** drawn from 2,534 whole-word tokens that no development case uses.
- **Training:** a count pass of about two seconds on a CPU, with read choices `pair open precise,across`. The project's records say CUDA kernels on an RTX 4090 then wrote the same reader bytes, twice.
- **Not trained on the project's corpus.** Nothing here is evidence about a larger model.

## What was measured

Each row says which file was measured. Only the first, second and last rows are this reader.

| Measure | Result | What was measured, and how |
|---|---|---|
| `m2-reply512`, replies equal to the reference token for token | 512 of 512 | This artifact, on a CPU; and this reader file with every reply written by a CUDA kernel. A development panel in the wording the reader was trained on, so the count was expected and says little by itself. |
| `m2-fresh256`, new values in the same wording, pairs both complete and distinct | 128 of 128 | The reader file this artifact holds byte for byte, in one pre-registered read with its replies computed on a CPU, before the artifact existed. The artifact itself was not read on this panel, and the panel is spent. The project's milestone registry does not count this read, because the replies were computed on a CPU. |
| `m2-fresh256b`, a second draw with new values in the same wording | 124 of 128 pairs | **Not the reader in this file.** A sibling reader file (SHA-256 beginning `9db7e834`), written from the same training tokens by a later training rule, with every reply written by a CUDA kernel. A second sibling, from another seed, gave 126. The replies were graded on a laptop CPU by comparing the kernel's ids with the sealed labels; the lab counts that as GPU scoring, and the project owner can reverse that reading. The panel's values were drawn by an agent of the same lab. This is the count the registry records, as 96 percent, rounded down. |
| The same reply ids from four hosts on `m2-reply512` | 512 of 512 rows, 6,664 ids | This artifact. Command line on x86_64 Linux, the `wasm32` engine under Node, the Studio worker under Node, and headless Chrome 157. SHA-256 of the id stream: `4554ffd949cfa82a4026619701d3f64e36b615f0aca5d05b383408d7ffe2a1f6`. |

## What it does not do

- **It is not a chat model.** It was trained and scored on conversations of two told statements and one question. Outside that shape its replies are not measured.
- **It answers when nobody asked.** In a live chat, the second told statement got an answer nobody asked for on 512 of 1,024 told turns. The other 512 got a notice that no question was recognised.
- **It does not hold a conversation.** With its own earlier replies kept in the history it replied with the reference on 36 of 512. The Studio therefore writes every earlier reply as empty before it asks. In that mode the same question asked a second time got the reference on 254 of 512.
- **Other wording is not shown.** Every measurement of this reader uses the wording family it was trained on. A later reader from the same line of work, a different file that also reads a side table this artifact does not hold, was read on a panel in other wording and missed the project's bar of 52 of 128 pairs: 0 pairs, and 34 with a later side table.
- **Changed facts are not shown.** No panel tells a fact and then tells a new value for it.
- **The training data generator and the later panels come from one lab.** The lab that trained the reader also wrote its data generator and drew the second fresh panel. Training values were drawn from tokens that no development case uses. They were not checked against the fresh panels: a training token can be a word of a fresh value, and a whole fresh value appearing in training was estimated at about 5 in 10,000 a value a seed, not measured.
- **No control at the level of the reader.** The controls are four fixed heuristic replies, each 0 of 128 pairs. A reader trained on a single case was planned as a control and could not be trained.
- **The checks are one lab's.** The decision that selected this model and the serving checks were reviewed by fresh readers of the same lab, not by another lab.
- **One browser, one machine.** The browser result is headless Chrome 157 on Linux x86_64.
- **The reply path has no instruction count.** The project's WebAssembly instruction audit passes on the bundle and does not name the reply export. The reply path's source was read by its author for dense multiplication; that is a reading, not a measurement.
- **The four-host result is for one engine build.** Its WebAssembly bundle has SHA-256 `9b49f92cf8cb4a30535c2261fc5615d74da5c76d6401910786c7e5add9d309e0`. A Studio built from later sources is another bundle and is not covered until it is checked again.

## An example, as recorded

The first conversation of a recorded Studio run in headless Chrome. The run's report is kept by the project and is not in the repository. The second reply is one of the answers nobody asked for.

```text
You:    My current job is azure orchard.
Reader: (No question recognised in this turn. It stays in the chat as context for a later question.)
You:    I currently live in violet hillside.
Reader: Your job is azure orchard.
You:    What is my current job?
Reader: Your job is azure orchard.
```

## How to use it

- **In the browser:** open the [Studio](https://r4-laboratories.github.io/uor-r4/studio/) and choose "UOR-R4 M2 question reader (native)". The Studio fetches the two files from this repository when the reader is first used, checks both hashes and replies on your machine.
- **From the command line**, with the project's `question-reader-d11` built from the repository. The panel is a JSON list of rows, each with `id`, `prompt` and `reference` token ids; 48 is the reply limit.

```sh
question-reader-d11 words m2-question-reader.d11 panel.json 48
```

## Where the records are

All in the repository at commit `7f7e686205ae7642f4c3be097d213fa60a73adf1`:

- The decision that selected this model, with what it does not claim: [`claude-443/DECISION.md`](https://github.com/R4-Laboratories/uor-r4/blob/7f7e686205ae7642f4c3be097d213fa60a73adf1/docs/loop/tasks/m2-train-grounded-replies/claude-443/DECISION.md).
- The serving checks and their limits: [`claude-450/REPORT.md`](https://github.com/R4-Laboratories/uor-r4/blob/7f7e686205ae7642f4c3be097d213fa60a73adf1/docs/loop/tasks/m7-parity-library-cli-browser/claude-450/REPORT.md).
- The milestone registry: [`docs/harness/milestones.json`](https://github.com/R4-Laboratories/uor-r4/blob/7f7e686205ae7642f4c3be097d213fa60a73adf1/docs/harness/milestones.json).

## Status

Released on 30 November 2026 (UTC) on the project owner's word. A research artifact, MIT licensed. It is not a product release, and the project's M2 milestone is not closed.
