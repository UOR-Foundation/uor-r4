# Window order and the ending of a single instruction

Codex, 25 November 2026. References #2853, #2030 and the [ORDER](../../loop/tasks/m2-train-grounded-replies/codex-4269/ORDER.md). Diagnose whether word order identifies the controlling request and whether a prompt-local ending read selects an additional sentence. The outcome is conditional on the existing grounded writer. No M2 status change.

## Base artifact

Restore the sealed parent, native 376-row joint reader, preceding admission baseline and tokenizer from [the predecessor](../../loop/tasks/m2-train-grounded-replies/codex-4267/RESTORE.md).

## Data split

Use a separately worded TRAIN split (eight wording families, eight fact pairs, two declaration orders, both roles and lengths) and then a fresh split (four whole families, eight new values, both declaration orders). Planned 1,024 TRAIN and 512 fresh conversations, half positive. Legacy 16 passing and 16 stop sentinels are separate. Check actual token multisets, positional counterbalancing, source addresses, distinct families/values and absence of duplicate prior prompts. Preserve negative bare/single-role rows as controls. No held data in fit or artifact selection. A trainer may compress duplicate projected TRAIN prompts only by preserving their multiplicities. Frozen bank points are selected by a bounded integer contrast across native windows on the RTX 4090, with whole-family exclusion for TRAIN diagnostics. Compare serialized native words and device decisions with the Rust reader.

## Steps

**Entry treatment.** Fit paired width-one roots at a fixed displacement of four positions with at most 32 evenly spaced candidate starts. Use the identical admission and first-role prototypes when preserving versus canonically permuting the two windows. Canonicalize both query and prototype once by signed lexicographic order. Include an actual test-time reversed-query finite witness. An admission tie defers; a role tie retains the original instruction key. Report admissions (explicit TAKE/DEFER versus tie), winner/score flips both ways, and actual first original copy separately. The ordinary signed parent supplies the comparison for an exact deferral.

**Ending treatment.** Fit width-three prototypes from original-address TRAIN releases for home-first and job-first stop/continue. At the third actual copy release use the observed first source action to pick its bank. Score the same fixed prototypes over all starts, the rightmost k or leftmost k, k=min(8,floor(N/2)). All counts include a missed release; additionally report the subset with all three correct original address chains. No paired difference, ending label, prompt metadata, target slot or response in serving. Compare native (prior admission and opening) across all/left/right. Separately compare ordered and permuted over all starts, and ordered/left and ordered/right to locate effects with the new entry path. Keep the signed previous ordinary and parent as references. All seven new combinations have the same words except the configuration selectors. If both bounded and unrestricted find tied or wrong winners, report that outcome.

## Bar

A paired flip succeeds only when *both* members make opposite, correct decisions. Publish each denominator, including abstentions, missing suffixes, failure to reach, wrong original sources with equal visible token, and any difference between visible EOS and original-address exact EOS. Break out literal ID and offset for the first error plus example prefix, per-family results, work, latency and bytes. A directional mechanism gain requires more two-sided successes than its matched control and an exact-pair gain without lost signed retention. Scope vs role and location vs action semantics are separate findings. No tuning after fresh exposure. Precise census and conditional results are appropriate even if a diagnostic fails; no promotion without a later independent transfer and established M2 bar.

## Stop rule

Require distinguishing and tie finite fixtures, device-vs-ordinary parity, source/output immutability, signed baseline and trace-on/off identity. A defective instrument is repaired and rechecked on fresh or still-sealed inputs as applicable. Preserve prior attempts and negative artifacts. Ordinary protocol 2, 48 tokens, real client greeting. Wick's shared lock and compute occupancy check guard each CUDA launch.

## Cost

Zero rental dollars; planned under 30 minutes of GPU, two hours of preparation/serving, four to eight ordinary workers and 16 GiB host working memory; provision up to 35 GiB ZFS incl. raw captures and builds with 128 MiB reserve. Source/checksums alone on laptop. The old external-volume model ledger is unmounted; record actual work from Wick timing, storage and GPU receipts. Review and renew the estimate if necessary. No other lab's processes or data in scope.

## Minimum test power

The registered fresh panel has 512 prompts, including 64 two-sided quoted comparisons, 64 negated comparisons, 128 first-role comparisons and 128 ending comparisons. All use the same eight fact pairs across four held wording families. Counts are paired descriptive results for those families. The 16+16 historical checks are distinct.

TEST FITNESS: FIT under the [independent TRAIN review](../../loop/tasks/m2-train-grounded-replies/codex-4269/audit/FIT.md) and [held review](../../loop/tasks/m2-train-grounded-replies/codex-4269/audit/HELD.md). The original registered treatments and decision criteria are in commit e3301cf4c. The section headings and links index the reviews for the harness.
