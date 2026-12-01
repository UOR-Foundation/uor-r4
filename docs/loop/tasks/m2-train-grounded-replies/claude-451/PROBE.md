# Cancel probe: the candidate and the no-memory control on the host (`claude-451`, steps 1 and 2)

Lab: claude. Written and committed before any save or read. Host CPU on Wick, no GPU, so no sheet (§4.5: host checks). Development panels; no count here is a milestone number. [claude]

## What is run

Source: this branch at `54e124363447cfa18013466aab2cd1f15cc45256` (the code of `main` at `b78ef180f`), built on Wick. Binaries: `conjunction-probe` `d26425bc…49d5fb`, `question-reader-d11` `dd4fdf48…9fc8c5`.

Inputs on Wick, unchanged since `claude-447`: M2's TRAIN stream `data/m2fmt` (`tokens.u16`, `response_mask.u8`), the panel `data/m2fmt/panel.json` (`m2-reply512`), the trunk tables `data/seed1-trunk-key.json`, the parent artifact `c450/in/seed1.d11` (M1 seed 1).

| Read | Command | What it gives |
|---|---|---|
| C save | `reader-save T M c.uorrdr 4096 192 48 0 1 8 - 1 - pair open precise,across frame+frame/htwsp:K` | the candidate's file, its marks and rows |
| C replies | `reader-replies c.uorrdr PANEL … 48 trunk:K` | exact of `512` on `m2-reply512` |
| C replay | `reader-replay` with the same arguments and the panel | trained bytes are the file; trained, served and forced step words |
| C artifact | `question-reader-d11 pack seed1.d11 c.uorrdr c.d11`, then `words c.d11 PANEL 48` | the served words and reply ids from the D11 artifact |
| N save, replies | the C commands with WINDOW `16` in place of `192` | the no-memory control |
| C and N, development | `reader-replies` on `reword-blind` and `reword-third`, panels `same` and `untold` | host counts, to write sheet 1's expectations from |

Why `16`. A window holds at most that many tokens before the place read (`window_at`). The asked turn (the tokens after the last end mark) is `16` to `23` tokens on `m2-reply512` and on both `same` panels, counted before this page. A window of `16` therefore never reaches a told turn, in TRAIN or in a read, and every key, slot and table is as in C. The script counts the asked turns of the TRAIN stream too; if one is shorter than `16` the control is saved at that length and I say so.

## Written before any read

- **C save:** marks `87`. Held rows `470,000` to `500,000`; pair rows near `30,208`, the count of `hwarp`.
- **C replies:** `400` of `512`, my range `380` to `400`. The tail by one token's frame lost `112` alone and with the reply so far and the word (`htw`); the stand and the pair rows each lost none in their own arms. The parts need not add up, hence the range. Every lost reply the reference ended early.
- **C replay:** trained bytes are the file; trained words equal served words.
- **C artifact:** `pack` succeeds; `words` gives the file's reader SHA-256, the same exact count as the host, and the host replay's served-words SHA-256.
- **N save:** it trains: forms and held rows are both above `0`. Its pointer slots are few or none.
- **N replies:** `0` to `12` of `512`. The panel's values are tokens TRAIN never held ([INVENTORY.md](../claude-447/INVENTORY.md)), and N cannot copy them.
- **Development panels:** C on `same` within `30` of its `m2-reply512` count; C on `untold` and N on every panel under `13`.

## What each outcome does

- C under `256`, or the artifact's words not the host's: this configuration is cancelled (ORDER, cancel probe). The fallback is the tail by the frame over two tokens.
- C at `256` or more and the words equal: sheet 1 is written for the GPU.
- N holds no rows: it does not train, and another control is designed before any sheet.
- N at `13` or more on `m2-reply512`: the window cut does not take memory away, or the panel can be answered without memory. Either is reported and resolved before any sheet.

## What a pass does not show

Host only: the kernels are not run. One TRAIN stream, development panels read many times, same-lab work. A count on `m2-reply512` says nothing of a fresh draw.

## Result (29 Nov 2026, Wick host CPU, `runs/probe1`)

What missed, first. [claude]

- **My held-row guess was wrong.** I wrote `470,000` to `500,000`, taken from `hwarp`. C holds `64,238` rows in TRAIN (`59,998` saved, `178,022` slots): a tail by one token's frame has `287` values where a tail by address has thousands, so far fewer row keys exist. Forms: `23,419`.
- **C still loses the `112`.** `400` of `512` on `m2-reply512`. Every lost reply is the reference ended early, and C's replies are those of `claude-447`'s `htw` row for row (`0` differ). Moving the stand and the pair rows to the frame lost nothing more and won nothing back.
- **The trunk-key JSON from the artifact is not byte-equal to `data/seed1-trunk-key.json`** (`350aa19b…` against `05df76ad…`): it carries a `by` field. The three tables are equal (`459e6b23…` both).

| Read | Expected | Found |
|---|---|---|
| C save | marks `87`; pair rows near `30,208` | marks `87`; pair rows `30,208`; reader `afcc43d150b6d28b891797a6daf0f4dc6fe87913e095e44c074eee362bd5a67f`, `7,687,066` bytes |
| C replies, `m2-reply512` | `400`, range `380` to `400` | `400` |
| C replay | trained bytes the file; trained words the served words | both hold; trained, served and forced words `b0d923c812d66306168a990fb124ea05ed1ebbeda7b31937d71c4f354c13a71d`; `36` words a step |
| C artifact | packs; same count; the host's served words | artifact `a8d765df33295f8a0bc684b13834a41d8674cb227ca92564b2ae2ee8f5a40799`, `94,223,453` bytes, parent `04652a3d…2c147d`; `400`; served words `b0d923c8…a71d`; reply ids `c42453b1…2597` |
| N save (window `16`) | trains | forms `32,710`, held rows `776,810` (`23,194` saved, `24,569` slots); reader `47e0d8aab830e6670d7ed965b8293401a0a0f08cc850a6bfb30c3ea6926fc761` |
| N replies, `m2-reply512` | `0` to `12` | `0`; the first three ids right on `512` of `512`, then no value |
| C on `same` (blind, third) | within `30` of `400` | `512` and `512`: a miss of my range, upward |
| C on `untold`; N on every panel | under `13` | `0` on all six reads |

The asked turns of TRAIN before an answered reply are `16` to `23` tokens (`20,000` counted), so the window of `16` stands.

Read. The probe does not cancel: C is at `256` or more and the artifact's served words are the host's. N trains and answers nothing, so it can stand as the no-memory control. On the two `same` panels C answers every row, so the `112` lost on `m2-reply512` come from that panel's own value tokens (the stop row of `claude-447`'s trace), and a fresh draw may or may not hold such tokens: its count cannot be guessed from `400`. Next: sheet 1.

Not shown: nothing here ran a kernel. Development panels, same lab.

## Probe 2: the grading path rehearsed on new values (host, written before any read)

Why. The gate read happens once. Its path (panel instrument, `m2-format`, the read, `--grade`) has not been run by this unit, and C has been read on no value outside `claude-447`'s panels. [claude]

What. A development panel `dev-e`: the registered construction of `m2-fresh256` over 34 literals I wrote myself. It is not sealed and no count on it is a result: I know the reader and I chose the words. The instrument took the set on its eighth try (six refusals for words or near-copies of older panels, one for the token budget, after which the eight-word literals use one-token words). Literals SHA-256 `8f1894c828a3f16e5a631848f43910fa3bd454bc675e4487b95aaf0deab28633`; inputs `fe6a190b…553a`; `0` cases outside the grammar; the instrument's four heuristic replies `0` hits each. The literals stay on Wick.

Steps, host CPU: `--emit-dir`, `m2-format … 1 1`, `reader-replies` for C and N, `--grade --reader SHA`, and `--grade … --swap-pairs` for C.

Written before the read:

- **The path runs:** each step exits `0`, and `--grade` takes the `reader-replies` report as it is.
- **C:** `200` to `256` of `256` rows complete and `77` to `128` of `128` pairs. Every lost reply ended early, as on `m2-reply512`. I hold the range loosely: on two `same` panels C lost nothing and on `m2-reply512` it lost `22` percent.
- **N:** `0` pairs, `0` rows.
- **C with pairs swapped:** `0` pairs.

What each outcome does:

- A step fails for a tool reason: repaired here, on this panel, before any sheet.
- C at `52` pairs and `104` rows or more: sheet 1 as planned, with `dev-e` among its panels.
- C under that: C would likely miss on a fresh draw, though it passed the ORDER's cancel probe. No draw is made until I have written that up as a decision (widen the cancel rule to this panel, or draw anyway) with its own review.
- N or the swapped check above `12` pairs: the control or the grader is not what I think it is; resolved before any sheet.

### Probe 2 result (29 Nov 2026, Wick host CPU, `c451/dev-e`, probe binary `7efb8d6f…e6e080`)

What missed, first. [claude]

- **C lost `8` rows of `256`, all on one literal.** Each lost reply is the reference ended early: `8` ids of `15`, cut after token id `278` every time. It is the stop row of `claude-447`'s trace again: one of my 34 literals holds a token whose frame the stop row's key shares. A fresh draw will lose every row of each such literal it holds; how many it holds I cannot know.

| Read | Expected | Found |
|---|---|---|
| The path | every step exits `0`; `--grade` takes the report as it is | `--emit-dir`, `m2-format`, `reader-replies`, `--grade` all exit `0`; panel `eaba054c4bdeb8ea6b303156762664418fb22715649a770111b12fd6460a1729`, `256` rows |
| C | `200` to `256` rows, `77` to `128` pairs | `248` rows complete (`248` exact), `120` of `128` pairs, bar met |
| N | `0` pairs, `0` rows | `0` and `0`; first id right on `256` of `256` |
| C with pairs swapped | `0` pairs | `0` pairs, `0` rows |

Read. The path of the gate read runs on the host, and the grader takes a report that carries `replies` and `reader_sha256`. C is above the bar on values I wrote; N and the swapped check give nothing. Sheet 1 goes ahead with `dev-e` among its panels. Not shown: nothing here ran a kernel, and `dev-e` is the reader author's own draw, so `120` says nothing about a blind one.

## Rebuild and gate G4 (29 Nov 2026, Wick, `runs/build2`)

The probe binary was rebuilt at `c29d3038063e` (`reader-gpu` writes the replies of its two trunk controls): `conjunction-probe-c451b`, SHA-256 `7efb8d6f04d3c54052a498b74c8e62b04c93952e3fb4c298fbe84291c2e6e080`. [claude]

- The token-keyed reader of `claude-447` saved again by the new binary: `3de50f21a01c78d8b474a589a32430046e115f6008e918ac1978ee1726b70048`, the old file's bytes, `512` of `512` on `m2-reply512`.
- C saved again: `afcc43d1…a67f`, the bytes of probe 1.
- `cargo test --release -p uor-r4-discrete --features cuda --lib`, real nvcc (`compute_89`), under the shared GPU lock: `613` passed, `0` failed, `24` ignored. Its kernel tests peaked at `5,722` MiB on the card beside the owner's own server (`9,308` MiB).
- The library suite does not build the probe binary; the changed lines run first in sheet 1.
