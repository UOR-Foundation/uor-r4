# REPORT: end-to-end-integration, claude-482 (claude-468 `s5000` with its trained read kept, `--resume-kv`, trained on for 1,000 steps on claude-481's v4 data at a quarter of claude-468's peak rate; dev curve, `probe480` and M1 only, no blind panel): **C-0 at every snapshot. The "Noted." acknowledgement is gone from the read-less trunk at every snapshot (64/84 → 0/84), but the read loses the home slot (home key higher on 405/512 → 333, 227, 216), and P and Q are both kept only at `s1000`, where spent-panel pairs fall to 210/512. `s200` keeps claude-468's 105/128 dev pairs and reaches 287/512 spent-panel pairs (claude-468: 226), but with P and Q at 0 and home at 65%**

Lab: claude. Date: 2026-12-04 (UTC). Order: [ORDER.md](ORDER.md). Sheet: [gate0r/SHEET.md](gate0r/SHEET.md) (FIT in two rounds before the run). Evidence: [evidence/run1/](evidence/run1/), [evidence/probe1/](evidence/probe1/), [evidence/m1-laptop/m1.json](evidence/m1-laptop/m1.json).

## What did not work, first

1. **No snapshot holds the owner's combined reading. C-0 at `s200`, `s500` and `s1000` (sheet §4 rule 3).** The failing parts, each against claude-468 `s5000`:

   | C-1 part (floor) | claude-468 `s5000` | `s200` | `s500` | `s1000` |
   |---|---|---|---|---|
   | shortcut gone and controls 0 | no (64/84) | **yes** (0/84) | **yes** (0/84) | **yes** (0/84) |
   | job rows, job key higher (≥ 384/512) | 432 | 459 | 501 | 500 |
   | home rows, home key higher (≥ 384/512) | 405 | **333 ✗** | **227 ✗** | **216 ✗** |
   | headline synonym rows (≥ 111/148) | 138 | 134 | 142 | 142 |
   | P > 0 and Q > 0 | 6 / 5 | **0 / 0 ✗** | 2 / **0 ✗** | 7 / 4 |
   | spent-panel pairs (> 226/512) | 226 | 287 | 242 | **210 ✗** |
   | reading | — | C-0 (home, P/Q) | C-0 (home, Q) | C-0 (home, pairs) |

   - [claude] The strong grade (job ≥ 432, home ≥ 405, synonyms ≥ 138, pairs ≥ 260) holds at no snapshot either; home is the part that fails everywhere.
2. **The read tips toward the job slot, as it did in claude-481 (rival R2 holds; R2 is not falsified).** Raw `q·c`, first entry of each fact: job rows 432 → 459 → 501 → 500, home rows 405 → 333 → 227 → 216. With unit-RMS keys home is lower still (claude-468 385; `s200` 162, `s500` 153, `s1000` 123). The synonym rows rise to 142/148 because the read prefers the job key on almost every job question, not because it separates job from home.
3. **The trunk's habit changed form; it did not go away.** With the copy gate ablated, every snapshot answers all 84 imperatives and all 172 questions with neither an acknowledgement nor the asked value. The most common ablated replies are invented one-word answers ("unblock." 160/256 at `s200`; "unfold." 96/256 at `s1000`), the same kind claude-481's ablated trunk gave ("subgroid.", "beambroid."). claude-468's trunk gave "Got it." and "Okay, I will remember that." `TRUNK_ACK_SHORTCUT_GONE` counts acknowledgements only, so it is true; the trunk still answers without the read, with a guessed word in place of an acknowledgement. Controls stay at 0: no ablated file and not `nokv` completes a told fact.
4. **P and Q dip before they return.** `s200` 0/64 and 0/64, `s500` 2 and 0, `s1000` 7 and 4 (claude-468: 6 and 5). R3 (steady decay without passages) is falsified at `s1000`. The dip at `s200` fits R4 (the restart: Adam's moments at zero and the rate stepping up from claude-468's last 256 to 512). This run cannot separate those two causes.
5. **Predictions that failed:** job rows at `s500` and `s1000` (501, 500) and home rows at all three snapshots fell outside the predicted 330–460; `s200`'s spent-panel pairs (287) fell above the predicted 170–260. Every dev-panel prediction held.

## What changed

- [claude] `--resume-kv` in `gate0b-train` ([`gate0b.rs`](../claude-457/butterfly-v4/src/gate0b.rs) on `main`: the helper `prepare_train_base` and 3 tests). With it, nothing in the base's read is added or reset; the base must already be a one-head advancing `kv-ptr-adv`, must re-serialize to its own bytes, and refuses `--o-gain-init`. Before step 1 the GPU's copy is read back, as a snapshot is, and must equal the base file byte for byte. Without the flag the trainer builds the same model as before (a test pins it).
- [claude] The same path as a patch on claude-468's source tree, [`build/resume-kv-on-8ec7cf27.patch`](build/resume-kv-on-8ec7cf27.patch), used for the run: `main`'s `butterfly-v4` does not currently build (codex's PR #4139 removed `validate_prefix` from `discrete_d11.rs` while the `serving-wasm` build still calls it).
- [claude] [`gate0r/run-dev.sh`](gate0r/run-dev.sh): claude-481's script with the base, the resume flag, the rate, the steps, the snapshots, per-snapshot ablation and a pre-training instrument replay. [`probe/run.sh`](probe/run.sh): claude-481's with the snapshot names changed.
- [claude] No operator, data file, panel or recipe changed except the rate and the length. No panel was drawn.

## Measurements

Training: 1,000 steps in 1,480 s on Wick's 4090, from claude-468 `s5000` `2770e0d0…b4b66d`, on claude-481's v4 data `0be42882…ba72`. Rate 512 at step 1, 256 at step 1,000 (`--lr-q8 2048`; claude-468's peak was 2,048). Loss (Q15) 197,064 at step 1, 38,916 at step 1,000. Snapshots: `s200` `71f869ba…`, `s500` `363c2561…`, `s1000` `88f6870c…`.

`m2-fresh256` (dev panel) and the held-out sets, through the GPU replay and the client:

| Measure | `s200` | `s500` | `s1000` | each ablated | `nokv` | claude-468 `s5000` | claude-481 `s5000` |
|---|---|---|---|---|---|---|---|
| pairs /128 | **105** | 97 | 100 | 0 | 0 | 105 | 32 |
| complete /256 | 233 | 225 | 228 | 0 | 0 | 233 | 132 |
| `role_swapped` complete | 23 | 31 | 28 | 0 | 0 | 22 | 92 |
| `no_memory` complete | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| acknowledgements /256 | 0 | 0 | 0 | — | — | 0 | 0 |
| imperatives the ablated file acknowledges /84 | 0 | 0 | 0 | (this row) | — | 64 | 0 |
| P / Q exact /64 | 0 / 0 | 2 / 0 | 7 / 4 | 0 / 0 | 0 / 0 | 6 / 5 | 0 / 0 |

- [claude] Imperatives asked value / other slot: `s200` 82 / 2, `s500` 73 / 11, `s1000` 76 / 8. Questions: 151 / 21, 152 / 20, 152 / 20.
- [claude] Per-wording counts are in [evidence/run1/wording.json](evidence/run1/wording.json); the per-snapshot flags are in [evidence/run1/verdict.json](evidence/run1/verdict.json). Best snapshot (most dev pairs, tie to the later): `s200`.

Probe on the four spent panels (claude-469, 473, 476, 478; 1,024 rows), raw `q·c` (unit-RMS in brackets):

| File | Job rows, job higher /512 | Home rows, home higher /512 | Headline synonym rows /148 | "Line of work" /64 |
|---|---|---|---|---|
| claude-468 `s5000` | 432 (436) | 405 (385) | 138 (136) | 44 |
| claude-482 `s200` | 459 (504) | 333 (162) | 134 (144) | 43 |
| claude-482 `s500` | 501 (504) | 227 (153) | 142 (144) | 63 |
| claude-482 `s1000` | 500 (503) | 216 (123) | 142 (144) | 63 |
| claude-481 `s5000` (claude-481's report) | 364 | 332 | 115 | — |
| claude-477 `s5000` | 139 (210) | 499 (483) | 3 (2) | 0 |

Replies on the four spent panels, all 512 pairs: pairs / complete / `role_swapped`, raw keys (unit-RMS replay in brackets). These are **development counts on spent panels, not a blind read** (sheet §4 rule 4).

| File | Raw | Unit-RMS |
|---|---|---|
| claude-482 `s200` | **287** / 771 / 225 | 164 / 669 / 335 |
| claude-482 `s500` | 242 / 749 / 272 | 144 / 651 / 353 |
| claude-482 `s1000` | 210 / 715 / 294 | 99 / 597 / 351 |
| claude-468 `s5000` (claude-480) | 226 / — / — | — |
| claude-481 `s5000` (claude-481) | 192 / 658 / 278 | — |

- [claude] Spent-panel pairs fall as training goes on (287 → 242 → 210) while the job/home balance tips further toward job. The dev panel does not show the fall as clearly (105 → 97 → 100).

**Speed (M1, laptop CPU):** 1,498 tok/s decode for `s200` and 1,516 tok/s for `s1000` (`fresh256-replay`). The laptop had about 7.7 GB of swap in use during the run.

## Checks run at the head

- **[claude] Instrument rules (sheet §4 rule 1), all held before any count was read as a model result:**
  - Every input was on its pin (`inputs.sha256`), and the data passed claude-481's v4 check.
  - The new binary (`56575a69…`, claude-468's tree plus the patch) replayed claude-468 `s5000` to claude-468's recorded digests on P (`5d889eb9…`), Q (`223ef89d…`) and `m2-fresh256` (`82387a4c…`).
  - The train report has `resume_kv.gpu_parity_0_diff` true with the base `2770e0d0…`, the route, the advancing copy, 1,000 steps, rate `2048` and both snapshots; each file is the file it names.
  - 0 GPU token, read and gate diffs; the client equals the replay on every scored row; every ablated gate is 0.
  - **M1:** the laptop's non-CUDA replay digest equals Wick's GPU digest for `s200` (`c58a4d95…`, 233 and 105) and for `s1000` (`4ac10fd4…`, 228 and 100). The laptop's `uor-chat` replies equal Wick's client byte for byte on all 256 rows of each. `s1000` was checked because it is the only snapshot with P and Q both above 0 (sheet §4 rule 4). `run1/verdict.json` was written on Wick before the laptop check, so its `m1_digest` still reads "pending (laptop)"; `m1-laptop/m1.json` holds the result.
  - **Probe instrument:** the claude-477 re-run equals claude-480's `s477.json` and rows byte for byte. The wording join reproduces probe480's own job and home counts (the script exits 9 otherwise; it exited 0).
- **[claude] Tests:** the 8 `gate0b` tests pass on the laptop (with `crates/uor-r4-integer` from before PR #4139, since `main`'s does not build), including the 3 new ones. Negative gate: with the resume branch disabled, both resume tests fail.
- **[claude] Wick GPU:** checked free before the launch; no other process touched.

## Skills used

- [claude] `native-space-cycle`: state, operators and file format are claude-468's, unchanged. The resumed base is the trained state itself, carried byte for byte onto the GPU. The GPU replay, the laptop CPU replay and the ordinary client agree bit for bit.
- [claude] L-007: the instrument rules, including both M1 checks and the probe's byte-identity and join cross-checks, were checked before any count was read.
- [claude] L-010: `no_memory`, every ablated file and `nokv` answer no told fact.
- [claude] Pre-registration: C-1, its strong and weak grades, the best-snapshot rule and the M1 rule were fixed in the SHEET (FIT round 2) before training.

## Still open

- **[claude] The next step is the owner's.** The owner said dev and probe only; no blind panel was drawn, no variant was run, nothing was retrained.
- [claude]'s reading, offered for the owner's decision, not acted on:
  - **v4 pulls the read toward the job slot whether it starts from `f0` (claude-481) or from claude-468 (here).** Even a short, low-rate pass moves home from 405 to 333 in 200 steps. That points at the data, not at the starting point or the rate: v4 has no form that rewards preferring the home key when home is asked, strongly enough to hold it.
  - **Removing the acknowledgement turns did not teach the trunk to stay silent without the read; it taught it to guess a word.** On a blind panel, a read that picks the wrong slot now yields a wrong value rather than "Noted.". Neither is an answer.
  - **`s200` is the nearest to the owner's goal on the dev panel** (105/128, no acknowledgements, 287 spent-panel pairs), but it fails P/Q and keeps home at 65%. It was not chosen by any rule set before the run as a blind-read candidate.
- [claude] Follow-up outside this unit: `main`'s `butterfly-v4` does not build after PR #4139. That belongs to the lab that owns `discrete_d11.rs`.

## Plain summary

We took the checkpoint that held both facts best (claude-468) and trained it a little more, gently, on the newer data that has no "Noted." replies. The "Noted." habit disappeared at once. But the model then started favouring "job" over "home" when looking up a fact, the same drift the newer data caused before, and on the old test panels the share of home questions where its lookup picked the home fact dropped from 79% to between 42% and 65%. The early snapshot (after 200 steps) scored as well as claude-468 on the practice panel and better on the old panels, but it lost the passage questions (P and Q went to 0). No snapshot met all the goals together, so the result is C-0, and the next step is the owner's.
