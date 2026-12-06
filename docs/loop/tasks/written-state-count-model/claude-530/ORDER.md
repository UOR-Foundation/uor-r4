# ORDER: written-state-count-model, claude-530 (the copy read inside the integer decoder) [claude]

Lab: claude. Base: `c19b3413`. GOAL LOCK (Casey, 6 Dec 2026 12:59 PM ET): "a frontier geometric languagemodel that can run locally on a laptop - THAT IS THE END GOAL / we need a working model first / then we make it frontier".

## Goal
claude-529 mixed copy votes into a tape. Here the same read runs inside the decoder: full distribution, target masses, greedy replies. No milestone number moves.

## Ladder
- **Rung:** 2 (open, not passed). Stage (a) of the coordinator's ruling of 6 Dec 21:01Z; no training.
- **Closes:** today no decoder holds a long-range read, and claude-529's weights were fitted on the scored set. This gives the first replies decoded with the read, and the number the trainer build must match.
- **Basis:** `BASIS.md`; claude-529 REPORT.
- **Gate:** below, fixed before any run.

## What runs (tool `tool/`, crate `claude530-decoder`)
Model Z22 (sha a68bfd5e), read dev2 (sha 3b42ee52), window 4,096, integer keys.
- `fit`: constants from the 1,000 newest records of the 737M stream that share no 64-token window with DEV-tune, all past token 300M (model, read and tables used the first 250M).
- `score`: on DEV-tune the decoder's distribution with the vote mixed in; target masses to tapes, scored by `claude500-q0 tally`.
- `chat`: the eight everyday prompts of claude-521, 48-token cap, greedy.
Arms: **D** (the trained integer-dot read; the arm the rules allow) and **ED** (D plus exact suffix matching, shown beside it). Whether exact matching in a decoder is the dropped reader line (D92/D93) is not mine to settle; ED is not adopted here.

## Instrument gates (any miss: stop, fix the instrument only, amend)
- P1: the decoder's unmixed tape equals claude-521's Z22 tape (sha 1ee35c7c).
- P2: with claude-529's float keys and two-fold constants, the tapes equal claude-529's (D 4c69fbb4, ED 7e91fa79).
- P3: with weight zero the eight replies equal claude-521's Z22 replies.
- P4: every 64th target, the mixed distribution sums to 2^48 within 4,096 units.
- P5: S250 is the head of the stream (`cmp`).

## Bars (integer micro-BPB on DEV-tune, all records)
- **REPRODUCE:** D scores at or below 1,890,333 (census 1,870,333 plus 20,000) and below the three-token table (2,222,007) with the paired band below zero. Then the trainer build of the D read is ordered, with this number as its floor.
- **WEAKER:** D above 1,890,333 and below the table: reported; the build's target is the lower number.
- **STOP:** D not below the table. The census gain came from fitting on the scored set; no build; the owner is told.
- ED is read against 1,783,600 the same way and reported.
- **Replies:** all 24 printed whole. Counted: replies that differ from the stock reply, and prompts answered by my reading. This is a look at rung 3, not a pass. If none is answered the REPORT says so first.

## Predictions [mine, before any run]
D 1,872,000 to 1,885,000. ED 1,765,000 to 1,778,000. Integer and float keys disagree on under 1% of dot votes. Greedy next-token accuracy rises by 8 points or more with ED. Replies: 0 of 8 answered; the read changes at least 4 of 8; in the three-turn prompt ED copies "Okay".

## Limits
The model is not trained with the read: a mix at the output, not a mixer in the trunk. The table with the same votes still scores below Z22 with them (claude-529). The read's rows were trained in floats; the constants are chosen offline by a float search; the served path is integer. Up to 4,096 dots of width 128 per token. One seed. No control repeats claude-529's (untrained read, foreign record).

## Cost
$0, Wick CPU, about one hour. No sealed panel read.

## Files in scope
This folder, `docs/program/TRUNK-PLAN.md`, `docs/program/OPERATING-MODEL.md`.

## Stop and ask if
Any cost; any sealed panel; a gate P1 to P5 fails twice; a second fit.
