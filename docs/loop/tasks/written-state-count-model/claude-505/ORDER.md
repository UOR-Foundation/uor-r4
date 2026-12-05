# claude-505 order — Q1: does V4 language quality move with routed-table size at a fixed trunk? [claude]

Bet card: `docs/program/bets/bet-q-quality-gate.md` (stage Q1). Parent result: claude-500 REPORT (Q0). Written before any code or run. Headline served: the project goal (language quality of the trained geometric line at laptop cost), not M2. This unit does not move the M2 number.

## Plain statement first
Q0 put the best trained V4 (`f0`: dim 1024, 6 layers, PKM 8 heads x 16 sub-keys, 10,863,104 parameters, 735M tokens) at 2.376 micro-BPB on DEV-tune: 1.659 x R* and 0.37 BPB behind the two-token (order-2) count table. The Q0 ORDER said that branch records "behind at this size" and does not by itself open Q1. Q1 is opened here as its own decision by the lead, at the coordinator's direction (5 Dec 19:40Z, "quality gate and the table-size scaling probe"), because the Q0 number leaves one question that decides where the programme spends compute: **is the gap a size problem or not?** Q0 already holds one slope: `c0` (250M tokens) to `f0` (735M tokens) is -0.208 BPB for 1.56 doublings of data, about -0.134 BPB per doubling. That comparison is confounded (different stages and SFT mix) and is not a gate. At that slope data alone needs about 7 more doublings to reach R*. Q1 measures the other axis: parameters in the routed table at a fixed trunk and a fixed token budget.

**This is one measurement, not a search.** Three sizes, three seeds, one decision table. Whatever the outcome there is no fourth size, no second token budget and no trainer change inside this unit. A follow-up is a new bet through the portfolio.

## Design
- **Arms (size only):** the `f0` shape with the PKM sub-key count as the only changed field: `sk16` (256 slots per head, the `f0` shape), `sk32` (1,024 slots per head), `sk64` (4,096 slots per head). Trunk (dim 1024, 6 layers, ReGLU 4 branches, 8 heads), head (64 x 64), loss (`HuiBelkinRescaledSquare`, k 64), vocabulary table and tokenizer are those of `f0`. If the trainer cannot build `sk64` in the pod's memory, the third arm is the largest sub-key count that fits and PROTOCOL records it before any run; fewer than three sizes is "no result".
- **Sizes (red team, from `butterfly_rotor_v4.rs:282`, UNVERIFIED until PROTOCOL prints them):** PKM parameters 1,671,168 / 6,488,064 / 25,559,040; totals 10,863,104 / 15,680,000 / 34,750,976. The table grows 15.3x while the total grows 3.2x. `pkm_sub_keys` is capped at 64 in the crate, so `sk64` is the largest table without a crate change.
- **Seeds:** three per arm, the same three seeds in every arm (paired), one of them `c0`'s 20261128, fixed in PROTOCOL before any run. Nine runs, run seed by seed across arms. A crashed run is rerun once with the same seed.
- **Data and budget:** the same D87 `proto2` TRAIN stream and stage recipe that produced `c0`'s first 250M tokens (the two TRAIN stages plus the 50M SFT stage drawn from TRAIN only; no told-fact slice). Every arm reads the same tokens in the same order per seed. The recipe, learning-rate schedule and every other trainer setting are `c0`'s, unchanged, and pinned by config hash in PROTOCOL. No per-arm tuning.
- **Scoring:** the claude-500 `q0` scorer, unchanged binary source, DEV-tune only, same pre-gate (floor under 1 per mille, exact unit sum), same rule for the score scale k (TRAIN-only slice, fixed before any DEV-tune number, per model); the k = 0 BPB is reported for every run beside the picked k, so a scale jump between arms is visible. A model that fails the pre-gate is "no result" for that run. DEV-test and every sealed panel stay sealed.
- **Also reported per arm:** parameter count, training tokens per second, decode tokens per second through `step_greedy` on the same machine (the headline metric of the project is tokens per second; a size that buys BPB by losing the laptop is stated as such), peak memory.

## Instrument check before the arms count
The `sk16` arm at 250M tokens is a re-run of `c0`'s recipe without the told-fact slice. The arms are compared with each other, so a common shift cancels, and dropping the told-fact tokens may fairly improve DEV-tune. Stop as an instrument failure only if the `sk16` three-seed mean is worse than 2.684 BPB all (0.10 behind `c0`); a better mean is reported and the unit continues.

**Power gate.** If the seed standard deviation of the `sk16` arm exceeds 0.06 BPB, the design cannot separate the two thresholds: report 'underpowered' and stop without reading a branch.

**Under-training check (no extra training).** Each run is also scored at the end of TRAIN stage 1 (if the trainer saves that snapshot; PROTOCOL says so before any run, and if it does not, this check is replaced by the TRAIN-slice loss alone). If the final slope is more negative than the stage-1 slope by more than its interval, or `sk64`'s TRAIN-slice loss is not below `sk16`'s, the branch is 'otherwise (under-trained)'. Slot usage per arm (fraction of slots ever selected) is reported.

## Decision rule (recorded now)
Let `s` be the least-squares slope of DEV-tune micro-BPB (all targets) against log2(PKM parameter count) over the nine runs, with a 95% t-interval from the OLS residual (7 degrees of freedom). The x-axis is the table, not the total, because only the table grows (red team: a total-parameter slope would overstate what more table buys by about 2.3x). A branch also needs all three per-seed slopes on the same side of its threshold. The reference points at this budget are `c0` 2.584, T2 2.005 and R* 1.432; a 1B-parameter model with this trunk has a 990.8M table, 9.21 doublings above `sk16`'s.
- **SCALES:** the whole interval of `s` is at or below -0.125 BPB per table doubling (the slope that reaches R* by a 1B-parameter model at this token budget; in observable terms an `sk16` to `sk64` drop of at least 0.49 BPB). Record: table size is a live route; the next bet is one costed bet that lifts the sub-key cap. The slope is not evidence for trunk growth.
- **DOES NOT SCALE:** the whole interval of `s` is above -0.063 BPB per table doubling (the slope that would only reach the two-token table T2 by 1B parameters; an `sk16` to `sk64` drop under 0.25 BPB). Record: at this data and recipe the routed table is not the limiter; more table does not buy the gap. This is not a mechanism closure (CHARTER 4.1); it is the input to a pivot note on credit and architecture.
- **Otherwise:** record the slope, its interval, and the table size it projects for T2 and for R*; no claim either way, table size is not funded next, and the question is recorded as unresolved. No re-run at another budget inside this bet.
- Monotonicity is reported separately: if the arm means are not ordered `sk16 >= sk32 >= sk64` in BPB, say so first; a slope fitted through a non-monotone triple is reported but the branch is "otherwise".
- The same table is reported for novel targets; the branch is read on all targets only.

## Confounds stated beside every number
250M tokens is a third of `f0`'s budget, so a larger table may be under-trained at this budget (a flat slope here does not say a flat slope at 735M; the report says this in the first paragraph of a DOES NOT SCALE result). Training framing is `protocol-v2-answer`, DEV-tune is plain text (as in Q0). R* and T2 count 2.09B tokens. The read's top-K and the 64-wide key are fixed across arms, so the fraction of the table read per step falls 16x from `sk16` to `sk64` and the learning rate per slot is untuned.

## Compute and spend
Rented pod `vast-64285608` under D94 as amended 5 Dec (pods allowed for exploration with notice) and the lease and reaper rules; Wick's GPU only if free of Shannon jobs and Stage work. PROTOCOL records a 2M-token timing of each arm (the larger tables score more keys, so `sk16`'s rate under-projects) and the projected total cost before any full run. If the projection exceeds 150 USD, stop and report the projection to the coordinator instead of running; 150 USD actual spend is a hard stop in any case. A completion watcher is armed for every run. Scoring is CPU on Wick.

## Reported either way, negatives first
The instrument check; per run BPB all and novel with the Q0 record bootstrap band; per arm mean and seed spread; the slope and interval; projections; throughput and memory per arm; pre-gate table; anything not run or UNVERIFIED.

## Constraints
No softmax, matmul or dense MLP in anything committed. No change under `crates/` (the sub-key count must be a config field the trainer exposes, and the same data order per seed across arms must hold; if either is not so, stop and report rather than edit the trainer). No committed binaries, checkpoints or masses files. No API keys read or printed. One push per finished unit.

## Red team
`docs/program/bets/bet-q1-redteam.md`: START WITH CHANGES. All ten changes are applied above (table x-axis and thresholds -0.125 / -0.063, t-interval plus per-seed agreement, power gate, one-sided instrument check, under-training check, cap-aware SCALES action, 'otherwise' carries no funding, per-arm timing and hard spend stop, k = 0 reported, read-fraction confound).

## Erratum (5 Dec 23:10Z, wording only)
T2 was called a bigram table in the first version of this ORDER. It is the order-2 table (two tokens of context, a trigram in the usual naming); the one-token table scores 2.758 and both Q0 models beat it. Thresholds, arms and every number are unchanged.
