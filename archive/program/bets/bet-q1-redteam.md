# Red team: Q1 size-scaling pre-registration (claude-505) [claude]

Fresh-context reviewer, 5 Dec 2026. Read: the claude-505 ORDER draft, the claude-500 REPORT and PROTOCOL, `bet-q-redteam.md`, and the PKM size code in `crates/uor-r4-native-vector/src/butterfly_rotor_v4.rs` (lines 282, 394, 423, 3493-3495). Nothing was built or run.

**Verdict: START WITH CHANGES.** The lead applied all ten; the ORDER as committed carries them.

Arm sizes (values = heads x sk^2 x head_dim, keys counted, trunk taken as `f0` minus its PKM):

| arm | PKM params | total | log2(total / f0) | log2(PKM / sk16) |
|---|---|---|---|---|
| sk16 | 1,671,168 | 10,863,104 | 0 | 0 |
| sk32 | 6,488,064 | 15,680,000 | 0.53 | 1.96 |
| sk64 | 25,559,040 | 34,750,976 | 1.68 | 3.93 |

Required changes:
1. **X-axis and thresholds.** The draft's arithmetic was right (1.152 / 6.52 = 0.177; 0.579 / 6.52 = 0.089) but on the wrong axis: the table grows 15.3x while the total grows 3.2x, so a total-parameter slope overstates what more table buys by about 2.3x. Use log2(PKM parameters); SCALES at or below -0.125 BPB per table doubling, DOES NOT SCALE above -0.063 (a 990.8M table at 1B is 9.21 doublings). Observable: an sk16 to sk64 drop of at least 0.49 BPB, or under 0.25.
2. **Interval.** Three seeds resampled within arm gives 10 multisets and an interval about 0.65x the honest width. Use the OLS t-interval (7 df) and require all three per-seed slopes on the same side. Seeds are shared across arms, so they are paired.
3. **Power gate.** Half-width is about 0.49 of the seed SD; the threshold gap is 0.062. If the sk16 seed SD exceeds 0.06 BPB, report 'underpowered' and stop.
4. **Instrument check.** A common shift cancels between arms, and dropping 10.16M told-fact tokens may fairly improve DEV-tune. One seed is c0's 20261128; stop only if the mean is worse than 2.684.
5. **Under-training.** Score each run at the end of TRAIN stage 1 as well; if the final slope is more negative than the stage-1 slope by more than its interval, or sk64's TRAIN-slice loss is not below sk16's, the branch is 'otherwise (under-trained)'. Report slot usage.
6. **SCALES action.** `pkm_sub_keys` is capped at 64, so sk64 (34.75M total) is the ceiling without a crate change. The follow-up is one costed bet that lifts the cap; the slope is not evidence for trunk growth.
7. **L-008.** 'Otherwise' is the likeliest outcome and carried no action. It now says: size is not funded next; recorded as unresolved.
8. **Spend.** sk64 scores 4x the keys, so the sk16 rate under-projects. Project from a 2M-token timing of each arm; hard stop at 150 USD actual; run seed by seed across arms; a crashed run is rerun once with the same seed.
9. **Score scale.** A per-model k can differ between arms and add a discrete jump: report the k = 0 BPB for every run.
10. **Confounds.** Top-K and the 64-wide key are fixed, so the read fraction falls 16x and the learning rate per slot is untuned.

UNVERIFIED by the red team: that the trunk count does not depend on sub-keys (taken by subtraction); that the trainer exposes `pkm_sub_keys` without a code edit; that stage-1 snapshots are saved; the seed-to-seed SD and the top-K value; that per-seed data order is identical across arms. The ORDER makes PROTOCOL settle each of these before any run.
