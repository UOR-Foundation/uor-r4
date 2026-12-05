# claude-499 protocol — U0 instrument and U1 ceiling probe [claude]

Written and pushed before the scorer, the TRAIN generator or any fit exists, and before any panel row is read. It fixes everything listed below. Where it differs from `ORDER.md` (with Amendment 1), the ORDER wins and the difference is a protocol error. This task runs U0 and U1 only. U2 and U3 are not run in this task, whatever U1 shows.

## Pins
- Tokenizer: `c453/chat/tokenizer.json`, sha256 `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377`.
- Gating snapshot: Stage 2 `stage5`, sha256 `3b69df8221950168ad1823219f19d15d6d6cb0388a3044c47d593627534e397b` (20,605,530 B).
- Instrument snapshot for gates (a) and (b): `stage3`, sha256 `c35f974e302c6fdd48e6b50aa72bb23814a589ae32fb1d11df55b835a18dba1a`. These are claude-491's numbers.
- The read: the single `KvRead` after the last trunk layer (`ButterflyV4Prepared::step_greedy` → `kv_forward` → `sess.kv_last`), head 0, `q_out[..64]` and `c_out[..64]`.
- Panels (sealed; the lead never reads the rows): the rebuilt `strict-fresh-20261205b/strict-fresh-24.jsonl` and `rephrased-fresh-32.jsonl` on Wick, outside git. The first build (`3362ab80…`, `fb43cf7d…`) was withdrawn unread because its values were not single BPE tokens. Rules for the rebuilt panels:
  - Their sha256 must match `docs/program/panels.md`.
  - `validate.py --tokenizer --repo` must pass with 0 FAIL and 0 UNVERIFIED before anything below runs.
  - The binary uses only these row fields: `prompt`, `gold`, `exchanged`, `article`, `side`, `reverse`, `swap`. The prompt is encoded as claude-491 does: `literal_roles_v2`, `encode_assistant_prefix`, a single user message.
  - Each fact's value step is the unique occurrence of the single token of `" " + value` in the prompt. A value that is not unique, or not a single token, aborts the run.
  - Order pairs are keyed by (article, side, swap) over the two `reverse` values.

## Positions (the native read, no position given to the read)
- Query frame: `n` (the read's own RMS-normalised trunk frame, `KvStepCache.n`, all 512 coordinates) at the last prompt token, the assistant end.
- Key frame for a fact: the value token's entry at `value_step` stores the key `c_out` of step `value_step − 1`. The key frame is therefore `n` at step `value_step − 1`. This is the ORDER's "writer − 1" when the writer is the entry's own step. In claude-491's notation it is its `writer`. Instrument item (d) checks this identity exactly.
- Election: gold side = the asked actor's fact. Gold iff `score(gold) > score(exchanged)`; a tie is not gold (Amendment 1.3). Also reported, not gating: whether gold ranks first among all visible entries under the native read.

## U0 instrument gate (abort with no result if any item fails)
- (a) On claude-491's 48 S25 cases on `stage3`, the native `kv_score` margins of the 24 strict-heldout elections (articles 1, 4, 5) equal the `d3_native_margin` values in claude-491's `c491.jsonl` stage3 rows, to the integer, and the tally is 11/24.
- (b) claude-491's R3 averaged read, copied byte-for-byte from `claude-491/fresh/src/main.rs` (`score`, `r3_key`, `phi`, `span_mean`) and run on this binary's frames, gives 24/24 and 12/12 order pairs on `stage3`.
- (c) Head parity on `stage5`: on 20 prompts (S25 TRAIN articles 0, 2, 3, the first 20 cases in claude-491's `build` order), the token returned by `ButterflyV4Prepared::step_greedy` equals `ButterflyV4Model::step(..).greedy_token` at every position.
- (d) Key identity on `stage5`, every TRAIN-val prompt: for both fact entries, `mem.keys[e]` equals `c_out[..64]` of step `value_step − 1`, and so `kv_score(q_last, mem.keys[e])` equals the score rebuilt from the frame at `value_step − 1`.

## TRAIN generator (`claude-499` binary, subcommand `gen`; deterministic, seed 498)
- Names: words in `/usr/share/dict/words` on Wick matching `^[A-Z][a-z]{3,9}$`.
  - Each must encode (leading space) to at least 2 tokens.
  - Grouped by final token id; within a group, sorted, shuffled with seed 498, and paired consecutively. Each name is used once.
  - The first 320 pairs in seeded order whose prompts pass every template's span checks are kept.
- Values: dict words matching `^[a-z]{3,10}$` that encode (leading space) to exactly 1 token. 640 are taken in seeded order, 2 per pair, all distinct and not equal to any name (case-insensitive).
- Clarification 1 (before any TRAIN file exists; the first generator build stopped at 294 of 320 pairs because, with every dictionary proper noun excluded from the values, only 589 values survived). Names are paired and shuffled first; the first 400 pairs in seeded order are the candidates; values are then drawn, and a value may not equal any candidate name (case-insensitive), so it equals no TRAIN name. Everything else is unchanged.
- Clarification 2 (before any TRAIN file exists; with clarification 1 the build still had only 620 of the 640 values). The word list for names and values is the union of Wick's three system lists, `cat /usr/share/dict/american-english /usr/share/dict/british-english /usr/share/dict/cracklib-small | LC_ALL=C sort -u` (120,036 lines, sha256 `58000a60630b2d1a333ba76469d6655b63d281e0a9d9cc184bf3a821e7cc69e2`), and values match `^[a-z]{2,12}$`. Every exclusion and check is unchanged.
- Exclusion (case-insensitive whole words). No name or value may appear in any of:
  - (i) any file under `docs/loop/tasks/m2-train-grounded-replies/` or `docs/labs/m2-fresh-heldout-panel/` in the repo, which covers every roster, panel builder and dialog generator there;
  - (ii) the training dialogs v1–v4 on Wick (`c468/dialogs-v1.json`, `c468/dialogs-v2.json`, `c477/data/dialogs-v2-noack.json`, `c470/data/dialogs-v3.json`, `c471/data/dialogs-v3.json`, `c481/data/dialogs-v4.json`);
  - (iii) the two sealed panels. The panels are read only inside the binary, and only their word sets are used.
- Template words (amended before any code exists, because function words such as "the", "what" and "did" are bound to be shared):
  - The T1–T3 verbs (stowed/stow, hauled, fetched) must not appear in the panels. The binary prints a count, which must be 0.
  - The other T1–T3 clause and question words are counted against the panels and reported, but not gated.
  - Template identity is gated by a yes/no check. For every panel row, each TRAIN template Tt is rendered with the row's actors and values in all (side, reverse, swap) arrangements and compared to the row's `prompt`. Requirements:
    - REPHRASED-FRESH-32: no row may equal any Tt.
    - STRICT-FRESH-24: rows equal to T0 are counted and reported. The ORDER says the strict panel uses the S25 form, so T0 matches are expected.
  - T0 keeps S25's verb "carried/carry" by definition.
- Templates (fact; question). The passage is the two facts, ordered by `reverse`. The prompt is `passage + " " + question`, encoded with `DialogueProtocol::literal_roles_v2` as a single user turn with the assistant prefix, as in claude-491.
  - T0: `{A} carried the {V}.` ; `What did {A} carry?`
  - T1: `{A}, after a long quiet morning, stowed the {V}.` ; `Which item did {A} stow?`
  - T2: `{A} later that same week hauled the {V}.` ; `What object was hauled by {A}?`
  - T3: `{A}, without telling anyone at all, fetched the {V}.` ; `So what was it that {A} fetched?`
- Conditions: side ∈ {0, 1} × reverse × swap, giving 8 prompts per pair per template. In all: 320 × 4 × 8 = 10,240 prompts.
- Split by identity pair: seeded pair index mod 5 = 4 goes to TRAIN-val (64 pairs), and the rest to TRAIN (256 pairs). Names and values are disjoint across the split by construction.
- Checks the binary prints (counts only, never text):
  - overlap of names, values and template words with each exclusion source; every count must be 0;
  - TRAIN/TRAIN-val name and value overlap, which must be 0;
  - the BPE-piece (subtoken) overlap between TRAIN names and panel names, reported and not gated (Amendment 1.5).
- A fresh-context checker, given the panel file and this section only, returns yes/no on whether any TRAIN template equals the panel's templates.

## U1 ceiling probe (offline float, diagnostic only; D37)
Inputs per prompt: `q` = query frame and `k_g`, `k_o` = key frames (all 512 coordinates), converted to f64 and multiplied by 2^-15. Fits use TRAIN prompts only (all four templates). TRAIN-val, strict-fresh-24 and rephrased-fresh-32 are scored with the fitted maps frozen. There is no logistic fit and no sigmoid.

- **Full-rank bilinear map.** `s(q, k) = qᵀ M k`, with M of size 512 × 512.
  - Objective: minimise `Σ_i (q_iᵀ M d_i − 1)² + λ ‖M‖²_F`, with `d_i = k_g,i − k_o,i`.
  - λ = 10^-3 × mean_i K_ii.
  - It is solved exactly in the dual: `(K + λI) α = 1` with `K_ij = (q_i·q_j)(d_i·d_j)`, by conjugate gradient until the relative residual is ≤ 10^-10 or 5,000 iterations, whichever comes first. The final residual is reported.
  - Election score: `Σ_i α_i (q_i·q)(d_i·d)`.
- **Butterfly-class map, the same class as Wq/Wk.**
  - `q̃ = (B_q q)[..64]` and `k̃ = (B_k k)[..64]`, with `s = q̃·k̃`.
  - Each `B = R_out · diag(g) · R_in`, where R is the 9-stage lifting butterfly of `ButterflyLinear` in float: per pair, `a ← a + αb; b ← b + βa; a ← a + αb` with `β = −2α/(1+α²)`.
  - Parameters: every α and g of B_q and B_k.
  - Initialised from the snapshot's own Wq and Wk: α = shear/2^15, g = diag_q12/2^12.
  - Same objective without the λ term, over the same N TRAIN elections, divided by N.
  - Optimiser: Adam, lr 10^-3, β1 = 0.9, β2 = 0.999, ε = 10^-8, 2,000 full-batch steps, exact hand-written float gradients. No other schedule and no early stopping.
  - Sanity (reported, not gated): at initialisation, the float `q̃·k̃` sign agrees with the integer native margin's sign on TRAIN-val.
- **Reported for each of native (no fit), bilinear and butterfly:**
  - TRAIN fit, TRAIN-val (overall and by template), strict-fresh-24 and rephrased-fresh-32;
  - for strict-fresh: per article (floor 6/8 each, Amendment 1.5) and order pairs right in both orders (of 12);
  - for rephrased-fresh: per article (floor 5/8 each, of 4).
- **Gate (ORDER, Amendment 1.1):** butterfly-class map strict-fresh-24 < 17/24 means the bet closes on information at the native positions. The bilinear map is reported as the upper bound. ≥ 17/24 opens U2, which is not run in this task.

## Output format
- `u0.json`: each gate item with pass/fail and its counts.
- `u1.json`: the counts above, the CG residual, the Adam loss at steps 0, 500, 1000, 1500 and 2000, and the input sha256 of every file used (snapshot, tokenizer, panels, TRAIN).
- `u1-elections.jsonl`: one row per scored election (set, template or panel article id, side, reverse, swap, and the three margins). It contains no text.
- `train-gen.json`: counts only.

TRAIN prompts are written outside git (Wick). Only their sha256 is committed.

## Running
- Wick CPU only, `taskset` 4 cores, `nice 10`, no GPU.
- The Stage 2 tok/s line is read before and after each run.
- Each run is detached with a completion watcher.
- One run per unit, U0 then U1. The binary is not edited after it prints a count. Its sha256 is recorded before the run.
