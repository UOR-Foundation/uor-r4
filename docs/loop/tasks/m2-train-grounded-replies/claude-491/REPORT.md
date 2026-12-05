# claude-491 report — the name-end probe on Stage 2's fresh trunk (negatives first) [claude]

The protocol `A1-FRESH-PROTOCOL.md` (commit `7534cdf4d`) and the scorer `fresh/` (commit `07b42226f`) were pushed before the one run, 11:52:28–11:52:36 UTC on 5 December 2026. Wick CPU only: 4 pinned cores, nice 10, 8.7 s wall, 80 MB resident. Binary sha256 `aad1bc046e957b309e0de43799540a4c558101fd0329bc2cdef4fd6b99a4713d`. Evidence in `fresh/evidence/`: per-election rows for all four models (`c491.jsonl`), the summaries (`c491.stderr`), timing, and the Stage 2 readings.

**Gating snapshot stage3 (s150): R1 PASS, R2 KILL, R3 PASS.** Note: R1, R2 and R3 here are three probe reads (names given, window max, averaged). They are not the blind-panel R1 of milestones, which is unchanged at 21/128.

## Negatives and limits
1. **R2 KILL: a max over the window still does not find the name on the fresh trunk.** It gets 18/24 gold, the winning alignment is the name end in only **4/24** (bar 13), and 6/12 order pairs. All 6 losses have the same cause: the exchanged entry's best pair is a passage frame inside the 12-frame window (t = `?` − 9) matched to that entry's writer frame (j = 0). This is the failure A1b found on the old checkpoint (t = `?` − 10/−11, j = 1), moved by one step.
2. **The model's own read is still at chance.** On the same 24 elections the native `kv_score` at the assistant end gets **11/24** on stage3, and 12/24 on stage1, stage2 and the old checkpoint. No reply changed, and R1 (the blind panel) is still 21/128.
3. **R3 is not a property of the fresh trunk alone.** The same averaged read on the old checkpoint gets **22/24**, 10/12 pairs, C2 6/24, which is also a PASS. On the Stage 2 trajectory it rises from unresolved at stage1 (20/24, 8/12 pairs) to PASS at stage2 and stage3 (24/24).
4. **R3's margins are thin.** The smallest stage3 heldout margin is 182,599,540 of a maximum score of 17,179,869,184, about 1 %. TRAIN is 22/23.
5. **"Positions not given" holds by rule, but leans on the template.** R3's key averages the 6 frames ending at the writer step. In "X carried the Y." that span contains the actor's name end (writer − 2). The query window (12 frames ending at `?`) contains the whole question. A template with a longer gap between the name and the value would put the name outside the key span. n = 24 elections, 3 heldout articles, 6 names, one template. The lexical, TEST and extra panels stayed sealed.
6. **C2 rules out the obvious shortcut, not every one.** Shuffled-name R3 gets 10/24 on stage3, near chance, so R3 reads the queried name and not the side or the template. It does not test rephrased questions.
7. **Disclosure:** ORDER.md gives the recon window as 11:48–12:00 UTC. The recon actually ended before 11:52, when the run started.

## Results, frame `n[..64]` (strict heldout, n = 24)
| Model | R1 given | R1 pairs | R2 window max | R2 name-end wins | R2 pairs | R3 averaged | R3 pairs | R3 C2 | Native read |
|---|---|---|---|---|---|---|---|---|---|
| old `672d5f37` (positive control) | 24 | 12 | 19 | 4 | 7 | 22 | 10 | 6 | 12 |
| stage1 s50 | 23 | 11 | 21 | 9 | 9 | 20 | 8 | 11 | 12 |
| stage2 s100 | 24 | 12 | 19 | 12 | 7 | 24 | 12 | 10 | 12 |
| **stage3 s150 (gating)** | **24** | **12** | **18** | **4** | **6** | **24** | **12** | **10** | **11** |
| Verdict on stage3 | **PASS** | | **KILL** | | | **PASS** | | | |

- R1 C2 on stage3 is 8/24 and R2 C2 is 11/24; exchanged counts are 0 (R1) and 0 (R3). R1's smallest stage3 margin is 1,321,531,916.
- D-q (R2 restricted to question frames, which supplies a position) gets 24/24 on every model.
- There were no zero quaternion blocks. The native entries were found for every case on every model.

**Instrument gate passed.** On the old checkpoint the binary matched Codex's S26 archive in 48/48 cases. It also reproduced every claude-490 per-election number to the integer: 47/47 A1 margins, and 47/47 A1b margins and winning (t, j). The inputs were `a1.jsonl` (sha256 `685d0ca0…`) and `a1b.jsonl` (`cb4e1633…`). If any of these had failed, there would be no result.

## D-full: all of `n` (diagnostic only, not gated)
| Model | R1 | R2 | R2 name-end | R2 pairs | R3 | R3 pairs | R3 C2 |
|---|---|---|---|---|---|---|---|
| old (dim 1024) | 24 | 18 | 13 | 6 | 21 | 9 | 12 |
| stage1 (dim 512) | 24 | 22 | 6 | 10 | 23 | 11 | 9 |
| stage2 | 24 | 23 | 9 | 11 | 23 | 11 | 6 |
| stage3 | 24 | 22 | 16 | 10 | 23 | 11 | 9 |

Post hoc and not credited: with all 512 coordinates on stage3, the window max would clear every R2 bar (22/24, 16/24 at the name end, 10/12 pairs). The first 64 coordinates were fixed in the protocol, so the gate stays KILL.

## What it means (reading fixed in the protocol)
R3 passes on the gating snapshot. Per the protocol, that makes an averaged read without positions the candidate read for a later trained unit, which needs Casey's agreement and a free GPU. Three things qualify that reading:
- The fresh trunk carries the name identity at the name end as strongly as the old checkpoint did (R1 at least 23/24 at every stage, 24/24 at stage2 and stage3).
- The averaged read already worked on the old checkpoint (22/24), so it is not something Stage 2 created.
- The model's own trained read sees none of it (11/24).

The open problem is unchanged from claude-490: the read Stage 2 is training does not use a signal that a parameter-free average already finds.

## Stage 2 (claude-488) reading
Before the run, the Stage 2 log read 4,941 tok/s at gstep 5466 (11:52:23 UTC), with nvidia-smi at 100 % / 141 W / 4,710 MiB. The first log line after the run read **4,920 tok/s** at gstep 5566 (12:02:11 UTC), with nvidia-smi at 100 % / 145 W / 4,710 MiB. That is a 0.4 % drop, the first change from 4,941 seen today. The run used 4 pinned cores at nice 10 for 8.7 s of the roughly 10-minute window that line covers. Even if Stage 2 had stopped completely for those 8.7 s, it would explain at most about 1.4 % of that window. If the figure is a stage-cumulative mean, as claude-490 read it, 4,941 to 4,920 implies the last 100 steps averaged about 4,730, roughly 4 % slower. I cannot tell from this log how much of the dip came from this run. No further CPU work is queued on Wick from this unit. Wick work dir: 68 MB.


## Disclosure
The scorer was committed 2.5 minutes after the protocol and the binary sha is not tied to a commit in this PR; the thresholds match the protocol, and the scorer was not run on the Stage 2 snapshots before 11:52 UTC as far as the run log shows. The protocol line "every file is sha-pinned in the binary" overstates: only the a1 and a1b jsonl hashes are printed, the content is asserted instead.
