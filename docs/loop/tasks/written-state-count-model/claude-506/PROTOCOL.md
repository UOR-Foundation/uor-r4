# claude-506 PROTOCOL — U1: count tables at equal tokens [claude]

Written and pushed before any DEV-tune number of this unit exists. It pins every path, hash and command U1 uses. U2 and U3 get their own amendments before their own numbers. Integer only; no softmax, no matrix product, no floats in anything committed. Masses tapes, slice token files and binaries stay on Wick, outside git.

## Instrument
- Scorer: `claude500-q0`, built from `docs/loop/tasks/written-state-count-model/claude-500/q0/` at commit `bfec2f58de3690d12576a3b7e5e780f446848144` (the head of `claude/bet3-qgate`, PR #4551, open). Source unchanged. Git blobs: `Cargo.toml` `bdb2c5856ae8f58913a56343d76d0897600c52ae`, `Cargo.lock` `fd6f75ba848f3966db28b51179f4c45e5272d00f`, `src/main.rs` `1b97d2c255c9a5f9f72843e275db68585a419306`.
- Build on Wick: `cargo build --release --locked -j4` (nice 10, cores 12-15). Binary sha256 `4906d28b5172c4a2371be6da00cd6bda1be6b22bbfde487fcc3b3a7b09875b6e`.
- **Deviation 1 (disclosed now):** claude-500 recorded binary `fa0f32b46e8b93175e69bdefe217b5259631c584f3d0f1a90aa30b2cf32d2ee4` for the same source. The rebuild's bytes differ (the build embeds its own paths and toolchain state). The source is the same, so this is not the ORDER's "scorer source differs" stop. Check before any U1 number (gate I1 below): the rebuilt binary re-tallies claude-500's saved masses `full-f0.u64` and `full-c0.u64` and must reproduce every number in claude-500's `tally-f0.json` and `tally-c0.json` (bits, bytes, targets, micro-BPB all and novel, bands, paired T2 differences, mask numbers). If it does not, U1 stops and I report.

## DEV-tune inputs (as claude-500)
`D=/mnt/plexpool/uor-r4-corpus/runs/20261120-pruned-r-fit-37/tune/c420`
| File | sha256 |
|---|---|
| `$D/dev-tune.tokens.u16` (10,810,087 tokens, 2,670 records, 10,807,417 targets) | `75c6d1ac479bf120bac3aa60ac160536e8146f8052aa49c002209500799b7d0a` |
| `$D/dev-tune.novel.u8` | `7df42437260bb767e2b1bdfd0cc55a242bd6e0b632a5bcd754852a7ab8aca6af` |
| `$D/id-bytes.u8` | `befb22f6908751ae522a80336afa584eb2c24e36a10b90ad3105e39271a48ac9` |
DEV-test and every sealed panel stay sealed; nothing here opens, reads or hashes them.

## Clean-record mask (bet 3's clean records)
The mask is claude-500's file, reused, not remade: `/mnt/plexpool/uor-r4-archive/c500/out/disjoint-mask.u8`, sha256 `6d922051703cf2ad69d90e96cbd32a189eaa4417ccb6d83b322fa3848ba8b42b` (2,670 bytes; byte 0 on 1,545 records). claude-500 made it with `claude500-q0 disjoint --dev $D/dev-tune.tokens.u16 --train <proto2-train> --train <told-fact-slice> --train <c420-train-rstar> --out-mask out/disjoint-mask.u8 --out out/disjoint.json` (its `disjoint.json` names the three streams in that order). `tally --mask` keeps the records whose mask byte is 0.

## The proto2 TRAIN stream
`P=/mnt/plexpool/uor-r4-corpus/runs/20261127-antigravity-gate0-d87-proto2/corpus/train.tokens.u16`, sha256 `ca3d57b6c5b8cc6292acef0fcc3348f28ebbd0b888229a6e7328926839aa9670`, 737,542,620 tokens, 516,861 records (as claude-500's `disjoint.json`). Its answer mask `train.mask.u8` sha256 `c90aaea431910dd82ccb277678b99fad3ef7ae78e1c8d6826aeabbc4c0f88292`.

## The slicer
`slice/` in this folder (standalone crate `claude506-slice`, deps `serde_json`, `sha2`). Built on Wick with `cargo build --release --offline`; binary sha256 `c7de9df7a19bc25c06b983e22e49b817be03cfb003411891582c5f9dfec6e232`. It rebuilds, without training, the stage plans of the `butterfly-v4` trainers (`build_carry_streams` in `end-to-end-integration/claude-448/butterfly-v4/src/main.rs`, blob `a3bee4dda5ef77f9de03b62c6c54360f73d5dc60`, and `claude-454/butterfly-v4/src/main.rs`, blob `8b95d6a589e018a8239f14dd2c528c358d4eb6f8`, both at `321edc8136a10d5f8c1b6186b50c87fe8593d7f9`):
- pretrain stage `i` reads the complete BOS-delimited dialogues of `[i*span, (i+1)*span)`, `span = pretrain/stages`, the last stage ending at `pretrain`; the SFT stage reads the complete dialogues of `[pretrain, pretrain+sft)`. The ranges are disjoint, so every record belongs to one stage and is counted once.
- It writes every planned dialogue once, in stream order, as a UORT file (the source's 64-byte header with the token count replaced). Record-aligned: every record starts with BOS 0.
- As a check against the run reports it also rebuilds each stage's shuffle (`splitmix64`, copied) and greedy lane packing and reports dialogues, steps and `tokens_seen = steps × batch × seq`.

### S735 — the unique proto2 TRAIN records `f0` read
Command: `claude506-slice --train $P --pretrain 685000000 --stages 5 --sft 50000000 --batch 170 --seq 512 --seed 20261128 --out S735.tokens.u16 --json S735.slice.json` (f0's run config: `20261129-claude-448-full-f0-fa-r2`, report `v4f_d1024_l6_h8sk16_band0_sorted_report.json`).
- File `/mnt/plexpool/uor-r4-archive/c506/out/S735.tokens.u16`: 515,324 records, 734,971,210 tokens (734,455,886 non-BOS), 1,469,942,484 B, sha256 `6e23ac9d5cfaf87a05381473de8adb9a62df3106314da6890c74037ddb08bdb1`.
- Record ranges in `$P` token positions: stage 1 `[0, 136,998,583)`; stage 2 `[137,004,671, 273,988,882)`; stage 3 `[274,001,797, 410,999,431)`; stage 4 `[411,000,314, 547,999,012)`; stage 5 `[548,001,862, 684,999,716)`; SFT `[685,000,469, 734,994,699)`.
- Check: every stage's dialogues (96,578 / 96,975 / 96,128 / 96,041 / 94,452 / SFT 35,150), steps and `tokens_seen` (136,652,800 ×4, 136,739,840, SFT 49,699,840) equal f0's report exactly.

### S250 — the unique proto2 TRAIN records of bet 3's `sk16` arm (`c0`'s recipe without the told-fact slice)
`origin/claude/bet3-q1-scaling` (head `52b69ede4000b2eff192931163f82ddee52f25af`) holds only claude-505's ORDER and no PROTOCOL, so the sk16 arm's record ranges are not pinned there. **S250 is derived from `c0`'s run config and the claude-454 trainer's no-mix path, and is to be reconciled with claude-505** when its PROTOCOL exists; a difference will be reported, not silently adopted.
Command: `claude506-slice --train $P --pretrain 200000000 --stages 2 --sft 50000000 --batch 170 --seq 512 --seed 20261128 --out S250.tokens.u16 --json S250.slice.json` (c0's run config: `20261130-claude-454-run2`, report `v4k_d1024_l6_h8sk16_lookback0_report.json`, with `sft_mix` removed).
- File `/mnt/plexpool/uor-r4-archive/c506/out/S250.tokens.u16`: 176,669 records, 249,987,889 tokens (249,811,220 non-BOS), 499,975,842 B, sha256 `afaf918132e6c93636b0014fadee6dd1125a9265959a86e811f0263cf54d9264`.
- Record ranges: stage 1 `[0, 99,996,981)`; stage 2 `[100,002,311, 199,998,356)`; SFT `[200,004,906, 249,999,769)`.
- Check: stages 1 and 2 (70,333 and 71,328 dialogues, 1,145 steps, `tokens_seen` 99,660,800 each) equal c0's report exactly. The no-mix SFT stage (35,008 dialogues, 571 steps) has no run to check against.
- **Deviation 2 (disclosed now):** `c0` itself did not read this SFT range. Its SFT stage mixed the TRAIN share `[200M, cut)` (cut ≈ 239.84M) with a 10,157,943-token told-fact slice (110,828 dialogues). S250 is the sk16 recipe the ORDER names, not c0's exact reads; c0 is compared against it as the ORDER asks.

### How the models' loss fell on these tokens (stated beside every number)
- Pretrain stages put loss on every non-BOS target; the SFT stage puts loss on answer tokens only (`train.mask.u8`), with EOS weighted 4× (`sft_eos_shift 2`). The tables count every token of every record, as the ORDER says.
- Lane tails: in each stage the last packed dialogues of each lane fall partly or wholly past the last trained step and were never read. The slices include them (they were planned, not trained). Planned targets past the last step: S735 345,571 / 331,205 / 344,622 / 345,691 / 257,820 / SFT 294,216 (0.26% of the slice); S250 335,985 / 335,038 / SFT 294,828 (0.39%). Disclosed, not removed.

## U1 commands (one run each, no rerun or parameter change whatever the result)
`B="nice -n 10 taskset -c 12-15 <scorer>"`, `TMPDIR=/mnt/plexpool/uor-r4-archive/c506/tmp`, outputs in `O=/mnt/plexpool/uor-r4-archive/c506/out`. Same flags as claude-500's stage 2 (`--pieces 64 --threads 4`); pieces only split the counting and do not change the counts (claude-500 gate (c)).

Gate I1 (before any U1 table): 
`$B tally $T --name f0 --masses /mnt/plexpool/uor-r4-archive/c500/out/full-f0.u64 --paired T2=/mnt/plexpool/uor-r4-archive/c500/out/kn2.u64 --paired unigram=/mnt/plexpool/uor-r4-archive/c500/out/kn0.u64 --paired untrained=/mnt/plexpool/uor-r4-archive/c500/out/full-u0.u64 --out $O/i1-tally-f0.json`, and the same for `c0`; with `T="--dev $D/dev-tune.tokens.u16 --classes $D/dev-tune.novel.u8 --id-bytes $D/id-bytes.u8 --mask <mask above>"`. Pass: each JSON equals claude-500's `tally-<m>.json` in every field except paths. Before that, the sha256 of `full-f0.u64` and `full-c0.u64` must equal `783049fd7d1718e946f3e320af252c4a4e9499eac980113061e38bf7caf73211` and `41862131fe83152ca4efbdd34f94ba3a2e486e4d49e5c73ab6d6752d41efa7a0` (claude-500 REPORT); a mismatch is the ORDER's stop.

Tables, for `S` in S250, S735 and `N` in 0, 1, 2, 3 (order 3 last within each slice):
`$B kn --train $O/$S.tokens.u16 --dev $D/dev-tune.tokens.u16 --classes $D/dev-tune.novel.u8 --id-bytes $D/id-bytes.u8 --highest $N --pieces 64 --threads 4 --out-masses $O/$S-kn$N.u64 --out $O/$S-kn$N.json`
- Order 3 runs under an address-space cap of 14 GB (`prlimit --as`) so it cannot push Wick's other work into swap. If it fails to fit, that is reported and only order 3 stops.

Tallies of each table, all records with the clean-record mask (the scorer writes both):
`$B tally $T --name $S-kn$N --masses $O/$S-kn$N.u64 --out $O/tally-$S-kn$N.json`

Paired model tallies:
`$B tally $T --name c0 --masses <c500>/full-c0.u64 --paired S250-kn1=$O/S250-kn1.u64 --paired S250-kn2=$O/S250-kn2.u64 --out $O/tally-c0-S250.json`
`$B tally $T --name f0 --masses <c500>/full-f0.u64 --paired S735-kn1=$O/S735-kn1.u64 --paired S735-kn2=$O/S735-kn2.u64 --out $O/tally-f0-S735.json`
A paired difference is this masses minus the paired masses, in micro-BPB, with the record-block bootstrap band (1,000 resamples, `splitmix64` seed 4390), as claude-500.

## Reported
- Negatives first. Slice facts above. Per slice and order: micro-BPB all and novel, bands, on all records and on the clean mask; tape path, size and sha256; wall time and peak memory.
- Paired c0 − S250 order 1 and order 2, f0 − S735 order 1 and order 2, with bands, on all and clean records.
- Each model's position between its slice's tables: `(order1 − model) / (order1 − order2)`, all targets, in parts per thousand (integer).
- The ORDER's data-source rule: if an S735 table differs from claude-500's published table of the same order (N=0 4,299,785; N=1 2,757,974; N=2 2,004,736 micro-BPB, all targets) by more than 100,000 micro-BPB (0.10 BPB), that is reported before any model comparison. claude-500 published no order-3 table, so order 3 has no such check.
- Evidence committed: the slice JSONs, the kn JSONs and the tally JSONs, under `evidence/`. No tapes, slices or binaries.
