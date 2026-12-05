# claude-500 protocol — Q0: V4 masses through the D87 instrument on DEV-tune [claude]

Written and committed before any DEV-tune number exists. Where it differs from `ORDER.md`, the ORDER wins and the difference is a protocol error, except for the two deviations named under "Deviations" below, which are logged as my own decision review. Wick CPU only (`taskset` 4 cores, `nice 10`, `TMPDIR` on `/mnt/plexpool`). No GPU, no pod. DEV-test is not opened, read or hashed. No API key is read.

## U0 pins

### Models scored
| Name | What | File on Wick | sha256 | Bytes | Shape |
|---|---|---|---|---|---|
| `f0` | the best saved V4 trained on D87: claude-448's arm with the lowest `E1_all` of the five finished arms (`2,017,882`) | `/mnt/plexpool/uor-r4-corpus/runs/20261129-claude-448-full-f0-fa-r2/artifacts/v4f_d1024_l6_h8sk16_band0_sorted.uorbfy04` | `8b67ccef1008d447fc2080780ddda3fe965aacb7a9b0104d3fdc1f50d322a90f` | 21,734,468 | see below |
| `c0` | Butterfly V4 `c0`, claude-454's control | `/mnt/plexpool/uor-r4-corpus/runs/20261130-claude-454-run2/artifacts/v4k_d1024_l6_h8sk16_lookback0.uorbfy04` | `2167738513deb29b499f84ea00197b7c5153a1d6efa09e69c2594f48540a6b5a` | 21,734,468 | see below |
| `u0` | an untrained V4 of the same shape | built in memory: `ButterflyV4Model::new(f0.cfg)`, then `set_vocab_perm(f0.vocab_perm)` (the sorted table is a frequency table, not a trained weight) | sha256 of its `to_bytes()` is recorded in the run JSON | | same as `f0` |

- Both trained files, from their own report JSONs: `UORBFY04`, `dim 1024`, `layers 6`, ReGLU 4 branches, PKM 8 heads × 16 sub-keys, `param_count 10,863,104`, loss `HuiBelkinRescaledSquare { pos_weight_k: 64 }`, the hierarchical head 64 coarse cells × 64 fine slots = 4,096 ids, vocab table `sorted`, seed `20261128`. Neither has a KV read; `c0` has the look-back off.
- `f0` read 685M unique tokens of the D87 `proto2` TRAIN in 5 stages, then a 50M-token SFT stage drawn from the same TRAIN. `c0` read 200M unique tokens of the same TRAIN in 2 stages, then a 50M SFT stage: 39,839,875 TRAIN tokens and 10,157,943 tokens of the told-fact slice (`b6a2fbce…`).
- Not scored: claude-488's Stage 2 model (`D 512`, 10 layers, attention). Its run is still training on Wick's GPU, so no frozen file exists.

### Tokenizer
- The D87 reference tokenizer is `c420/tokenizer.json`, sha256 `d36d3e8700a123e620012df77de195f244fbdb4d05d9e1aa7e77fa9407590f89`, 109,457 B, named by DEV-tune's `dev-tune.json`.
- The models' training corpus (`proto2/corpus/train.json`) names `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377`, 265,393 B (`c453/chat/tokenizer.json`).
- The two files differ in bytes only by six top-level metadata keys (`schema`, `mode`, `stack_sha256`, `vocab_size`, `unk_id`, `label_note`). The vocabulary (4,096 entries), the 3,837 merges, the pre-tokenizer and the added tokens (0 BOS, 1 EOS, 2 UNK) are equal key for key. The models therefore use the reference tokenization, and the U0 stop condition does not fire.
- The two share `id-bytes.u8` (`befb22f6…`), so bytes per target are the reference's.

### Reference and inputs
- DEV-tune: `/mnt/plexpool/uor-r4-corpus/runs/20261120-pruned-r-fit-37/tune/c420/`: `dev-tune.tokens.u16` (`75c6d1ac…`, 10,810,087 tokens, 2,670 records, 10,807,417 non-BOS targets, 21,928,475 target bytes), `dev-tune.novel.u8` (`7df42437…`, class 1 = novel: 7,566,174 targets, 15,995,822 bytes), `id-bytes.u8` (`befb22f6…`).
- `R*` (DEV-tune): order 10, all `1,432,318` micro-BPB (`bits_q12` 128,649,439,118), novel `1,747,150` (`bits_q12` 114,471,363,642), masses sha `ae8518d5…` (claude-422 `run1/sweep-10.json`).
- Reference TRAIN: `/home/callard/uor-codex/20261118-diagnostics/inputs/c420/train.tokens.u16`, `c6cba29e…`, 2,091,560,001 tokens, 519,580 records.

## U1 normaliser and the score scale

- At each scored position the binary feeds the context token through `ButterflyV4Prepared::step_greedy` (the served path), then reads the session's `h_coarse` and `h_fine` and the pointer's copy votes (`last_copy_votes`; none for these files).
- It computes all 64 coarse scores and all 64 × 64 fine scores with the model's own head rows and the served head dot (`head_dot_shift(dim)`, round-half-up, `clamp_act`), mixes copy votes where they exist, multiplies every score by the fixed scale below, and maps the coarse scores and each fine block through `scores_64_to_q24_probs(scores, cfg.loss_kind)`.
- Token mass for token id `t` at slot `s = vocab_perm[t]`: `p_c[s / 64] × p_f[s / 64][s % 64]`, an exact integer in Q48 units. Every position's 4,096 masses sum to `2^24 × 2^24 = 2^48` exactly; the binary checks that sum at every position.
- No `kv_sparsemax`, no softmax, no exponential, no float, no matrix product.
- **Score scale.** One integer shift `k` per model, applied to every coarse and fine score after mixing: `k ≥ 0` gives `score << k`, `k < 0` gives `score >> -k` (arithmetic), in `i64`, then clamped to `i32`. Candidates `k ∈ {-2, -1, 0, 1, 2}`. `k = 0` is the trained scale: for Hui-Belkin the map is the exact Bayes posterior of the training loss.
- **How `k` is fixed, before any DEV-tune number.** The TRAIN slice is the last 64 records of the reference TRAIN stream (`c420/train.tokens.u16`). Each candidate `k` scores every non-BOS target of the slice; the binary picks the `k` with the smallest total `bits_q12`; a tie goes to the smaller `|k|`, then to `k = 0`. The five totals and the pick are committed (`evidence/scale-<model>.json`) before the DEV-tune run starts. `u0` gets its own pick by the same rule. The count controls have no scale.
- The use of a normalised likelihood for measurement only is logged as my decision review in the REPORT, as the ORDER says, not as a Casey card.

## U2 gates

### Pre-gate (per model, on all DEV-tune targets; fails mean "no result" for that model, never "behind R*")
- **Floor fraction < 1‰**: fewer than 10,808 of 10,807,417 targets at the floor (1‰ is 10,807.4). A target is at the floor when its Q48 mass equals the smallest of the 4,096 masses at its position, which is what "mass equals the floor" means for this map. Reported beside it, not gating: the share of targets whose Hui-Belkin posterior numerator is 0 at the coarse level, at the fine level, and at both (the target then rests only on the map's `+4` floor), and the count of targets with mass exactly 1.
- **Exact unit**: every position's 4,096 masses sum to exactly `2^48`.

### Instrument gate (any failure: no result)
- The slice is the first 2,000 non-BOS targets of DEV-tune in stream order.
- (a) The masses file of the slice is bit-identical across two runs and across 1 and 4 threads (sha256 compared).
- (b) At every position of the slice, the hierarchical argmax of the masses (the coarse cell with the largest mass among cells holding an admissible id, then the largest admissible fine mass in it, first index on ties, as the server breaks ties) equals the token `step_greedy` returns. Reported, not gating: how often the joint argmax over all 4,096 masses equals it. Added check (b'): at `k = 0`, my target mass equals `ButterflyV4Prepared::target_q48_mass_with_votes` at every position of the slice, so the head I recompute is the served head.
- (c) The P0 scorer reproduces published DEV-tune numbers from reference masses. See Deviation 1.
- (d) Every target mass is finite (a `u64`) and at least 1.

### Deviation 1 (gate (c)), my decision review
The ORDER names R*'s order-10 number. R*'s DEV-tune masses tape (`ae8518d5…`) is not kept on Wick, and remaking it needs the GPU counter, which Q0 excludes. Instead, on CPU, the repo's host count oracle (`ngram_count_oracle::oracle_adjusted`) counts the reference TRAIN for orders 0 to 2, `KnTables` scores DEV-tune at `N = 1` and `N = 2`, and the scorer must reproduce claude-422's `sweep-1.json` and `sweep-2.json` exactly: the masses sha256 (`acd374cb…`, `4593dd93…`) and the all and novel `bits_q12`, bytes, targets and `bpb_micro` (N = 1: 2,757,974 / 2,859,024; N = 2: 2,004,736 / 2,194,312). That tests the same tally and the same masses-to-bits path end to end on independent counts. The tally code is copied from `docs/labs/kn-reference/instrument/src/main.rs` (`Tally`, `tally`) and takes `uor_r4_integer::lawful_likelihood::bits_q12`. The order-10 number enters only as the published constant. The REPORT marks the order-10 reproduction UNVERIFIED.

### Clarification 1 (gate (b) ties; written before any code ran)
The map sends several scores to one probability: Hui-Belkin divides a positive score by about `k = 64`, and every score at or below 0 gets the same value. Its rounding remainder then goes to the first index with the largest probability. So the first index of the largest mass can be a cell whose posterior numerator only ties the served one. At every slice position the binary checks that the strict hierarchical mass argmax equals `step_greedy`, and sorts each mismatch into one of two kinds:
- a tie: the served id's Hui-Belkin numerator (`p_q15`) equals the largest admissible numerator at both levels;
- a disagreement: anything else.
Gate (b) passes when there are no disagreements. Ties are counted and reported.

### Clarification 2 (how the CPU counts are made; written before any code ran)
`oracle_adjusted` keeps every gram of an order in one ordered map. For order 2 over 2.09B tokens, that would not fit in Wick's free memory beside the GPU run. So the binary counts in pieces:
- It calls the oracle's own `oracle_partition` on ranges of the partition digit.
- It applies the oracle's adjusted-count rule, as written in `oracle_adjusted`, to the same range.
- It pushes the pieces in ascending order into the counter's own `NgramAssembler::new_adjusted`.
- It keeps the query's grams with kn-reference's `KnQuery` filter, as kn-reference does with the device's partitions.
- Order 0 has a single context, so it is one piece.
Gate (c) is the check on this.

### Deviation 2 (the T2 and unigram controls), my decision review
- `T2` is the order-2 Kneser–Ney table of the reference TRAIN (`N = 2`, two tokens of context), P0's own order-2 reference, scored through the same masses-to-bits path.
- The unigram control is the KN table at `N = 0` if `KnTables` accepts it; otherwise `N = 1` is reported as the shortest count table and named as such.

## Disjointness (U0, before any DEV-tune number)
- Training streams checked: the whole `proto2/corpus/train.tokens.u16` (`ca3d57b6…`, 737,542,620 tokens; a superset of what `f0` and `c0` read from TRAIN) and the told-fact slice (`b6a2fbce…`, `c456/recall-10m/train/tokens.u16`, `c0` only).
- Record hash: the sha256 of every DEV-tune record's token run strictly between BOS and EOS, against the same for every record of each stream. Any exact match is reported.
- Window check (the `proto2` records carry chat framing, so a whole-record hash alone can miss shared text): every DEV-tune record is cut into non-overlapping 64-token windows of its interior. A window is found when the same 64 tokens occur contiguously in a training stream (rolling hash, every hit verified token by token).
- Rule: a model is excluded if any DEV-tune record matches exactly, or has at least half of its windows found. Reported either way: exact matches, records with at least one window found, and windows found out of all windows.

### Amendment 1: the window rule (my decision review, after the disjointness counts and before any DEV-tune score)
The disjointness run (`evidence/disjoint.json`, binary `fa0f32b4…`) found these counts:

| Stream | Exact record matches | DEV windows found (of 167,509) | DEV records with any window found | DEV records with at least half their windows found |
|---|---|---|---|---|
| `proto2` TRAIN | 0 | 12,331 | 978 | 68 |
| told-fact slice | 0 | 0 | 0 | 0 |
| R*'s own TRAIN (`c420/train.tokens.u16`, added to the run for comparison) | 0 | 14,084 | 1,125 | 119 |

- Every DEV record with a window in `proto2` also has one in R*'s TRAIN (`evidence/disjoint-mask.u8`, `6d922051…`; mask byte 5 on 978 records, 4 on 147, 0 on 1,545).
- So the shared 64-token runs are near-duplicate documents across the D87 split, and they reach the reference more than the models. They do not reach the models alone.
- The ORDER's rule is the record hash, and it finds 0 for every stream. The window rule was my own addition, and it would exclude the reference by the same measure. By this page's first line, the ORDER wins.
- So `f0` and `c0` are not excluded.
- Every number in U3 is also reported on the 1,545 DEV records that no stream holds a window of (`tally --mask`), as a sensitivity check. The decision table is read on all records, as the ORDER says.

## U3 scoring
- Every non-BOS target of DEV-tune, each record from a fresh session starting at its BOS, for `f0`, `c0` (if not excluded), `u0`, `T2` and the unigram control.
- Reported per model: micro-BPB all and novel, each with a 95% interval from a complete-record block bootstrap (2,670 records, 1,000 resamples, `splitmix64` seed 4390 as in antigravity-5, percentiles at the 25th and 975th sorted resample); floor fraction and the other floor counts; mass concentration (mean top-1 mass share in parts per million, and the share of targets that are the top-1 id); masses file size and sha256 (files stay on Wick, outside git); ratio to R* all and novel, in parts per million.
- Data-size confound, stated beside every number: R* counts all 2,091,560,001 reference TRAIN tokens at order 10; `f0` read 735M tokens and `c0` 250M, with 10,863,104 parameters each; the models trained on `protocol-v2-answer` framed records while DEV-tune records are plain `BOS … EOS` text.

## Decision table (from the ORDER, applied as written)
- Both all and novel `≤ 0.8 × R*`: open a single-shot DEV-test pre-registration with a non-author FIT (not in this unit).
- All `≥ 1.0 × R*`: the trained geometric line is behind the count reference at this size. Not a mechanism closure.
- Anything else: record the ratios; Q1 is pre-registered next.
- Only when the pre-gate passed: if `u0` scores better than a trained model, or a trained model is worse than the unigram control, that is reported first and the stage stops as an instrument or training failure.
- The branch is read on `f0`, the best D87 model. `c0` is reported beside it.

## Running
- One binary, its sha256 recorded before each run. Each detached run has a completion watcher. Q1 is not started.
