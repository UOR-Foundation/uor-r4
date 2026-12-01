# The three V4 training stages reproduced at original source coordinates

## What did not work

[codex] The previous longer-context artifact still cannot answer the V4 comparison. It saw 100,051,587 V3 parent/adaptation labels, while V4 saw 231,237,104 supervised predictions. The old fit driver binds the V3 exposure, shard names and asset ceiling. A plain split at every training window also changes the comparison: it discards authentic context from a continuing dialogue, and a split that supervises the overlap twice invents votes. [Prior comparison](../codex-4381/REPORT.md) · [V4 serving result](../../end-to-end-integration/codex-4386/REPORT.md)

## What changed

[codex] Reconstructed the pinned training schedule behind the served D512/L10 checkpoint into 576 ordered lanes. An observer extracted from the original trainer authenticated the full TRAIN token and mask files. It reproduced the packed windows and unique prefixes independently of the compact source tape. A second observer at the trainer's dialogue assignment checked the original source positions across all 176,509 consumed spans, including each lane's last lookahead. All 2,304 token/mask digest comparisons and all three ordered coordinate digests agreed. [Tape format](tape/README.md) · [Original trainer observer](oracle/README.md) · [Coordinate comparison](oracle/coordinate-comparison.txt)

[codex] The vocabulary permutation sees a different exposure from the optimizer. Of the nominal first 250,000,000 IDs, 176,672 were BOS and 249,823,328 contributed to the training histogram. Reapplying the original ordering matched all 4,096 slots in the served checkpoint. [Frequency and checkpoint check](frequency/README.md)

## Measurements

[codex] Counts below are supervised next-token opportunities. The SFT loss emphasized 37,092 EOS targets fourfold. Each contributes one vote in the unweighted comparator. Counting the emphasis gives 32,325,634 nominal SFT units. The count input preserves the distinction so a separately registered weighted comparator can test it. [Stage receipts](evidence/exposure.json)

| TRAIN stage | Dialogues selected | Optimizer steps | Input positions | Supervised targets | EOS targets |
|---|---:|---:|---:|---:|---:|
| Pretrain 1 | 70,333 | 1,013 | 99,581,952 | 99,511,869 | 74,862 |
| Pretrain 2 | 71,328 | 1,013 | 99,581,952 | 99,510,877 | 75,701 |
| Answer-only SFT | 35,008 | 505 | 49,643,520 | 32,214,358 | 37,092 |

[codex] Wrote and read back **1,920 fitter inputs** on Wick ZFS. Each is at most 131,072 four-byte rows. A continuation shard borrows up to 64 preceding rows with their masks cleared. Across nine suffix lengths the inputs contain **2,060,713,272 eligible votes**, including 222,163,222 at depth 64. Shard bytes total 995,576,064. Source-file authentication, shard emission and initial readback took 3.44 seconds with 2,176,324 KiB peak RSS in the observed run. An independent second read checked the SHA-256 of each file. [Shards](shards/src/main.rs) · [Readback](evidence/readback.txt)

[codex] Per-order opportunities tighten the worst-case intermediate bound to **90,813,727,084 bytes** for one level, or **272,441,181,252 bytes** if three levels coexist. The observed ZFS output mount had 43,044,847,484,928 bytes available. Its capacity must be rechecked at fit time. With 1920 shards, fan-in 128 gives 15 first-pass groups. The target for deployed assets is 20,661,285 bytes. After the shared tokenizer and count manifest, that leaves 20,395,534 bytes for UORESC01. A separate TRAIN census found 4,068 distinct eligible order-1 contexts and enough distinct higher-order keys to determine the fixed fitter’s exact tier lengths. Its layout predicts a 20,395,526-byte table, eight bytes below the target. Replacing the last retained order-4 row (18 bytes) with the next ranked order-8 row (26 bytes) reaches the budget using genuine rows. Row identities, winning tokens and actual serialized bytes require the fit. [Context supply](evidence/context-support.json) [Capacity derivation](CAPACITY.md)

## Checks run at the head

[codex] Wick ran the frozen trainer extraction twice and reproduced the original oracle checksum. The finite tape checks exercise document cuts, target masks, final lookahead and full-file source identity. A separate finite shard test compared every exact suffix/candidate vote for all nine orders under four shard widths, with BOS resets, masked rows and the 64-token continuation boundary. The verifier rejected a swapped lane-mask digest and an added depth-64 vote. [Negative controls](evidence/rejections.txt) On real TRAIN, every lane and stage reconciled with the independently reconstructed per-depth masses. [Census verifier](verify.jq) · [Original hashes](oracle/oracle.json)

## Skills used

[codex] The native-space-cycle skill defined the scope boundary. This host work reconstructs data supplied to the integer operator. No model fit, scoring or forward pass was required.

## Still open

[codex] The next unit needs V4-specific intake checks, a finite reordered-shard comparison on the physical fitter, global vote conservation, a frozen TRAIN-only retention rule and an exact-byte or explicitly under-budget artifact. Compare it with frozen V4 through the ordinary client on identical prompts and a common cap. The historical 222-chat panel is already known. Generalization, paired source switching, reasoning and durable recall require separate evidence.

## Plain summary

[codex] The count baseline can now receive the same supervised examples, in the same context, as the geometric model. This closes an input mismatch. The score that decides whether persistent geometric state helps at this size is still open.

[codex] The private reconstruction packet is 2,255,811 bytes. A forced download of its immutable Hub revision matched the uploaded archive byte for byte and every extracted member passed its SHA-256 check. [Restore the inputs](RESTORE.md)
