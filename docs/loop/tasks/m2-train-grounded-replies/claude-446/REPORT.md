# REPORT: m2-train-grounded-replies, claude-446 (closed at step 1: D87 cannot teach the statement read by copies)

Lab: claude. ORDER `5b50680c30648af7ec04fdbf3a1fbf3a099af528`. Closed on the owner's "Yes, do that"
(24 Nov 2026), after "Start it here", "Yes, look" and "Try another source". [claude]

## What did not work, first

- **The unit did not get past its inventory.** Steps 2 to 5 of the ORDER were not begun: no
  native-space items, no source for a learned read, no development read, no gate read.
- **The source it named cannot teach the read.** The ORDER set out to learn where a told value
  begins, and which question a told turn answers, from D87 replies that copy from an earlier
  user turn. D87 is assistant-task data. Of sixty such replies read in its first 268 million
  tokens, and sixty more read across all 2.09 billion (those after a first-person token), none
  asks about something a person told of themselves, and none asks for a job or a home.
- **The premise was mine and wrong.** I recommended D87 as the teacher before looking at what it
  holds. One count on the first day would have shown it.
- **The ORDER's cancel test tested nothing.** It passed, as any corpus of this size would.
- **G1 to G4 were not reached.** No gate of the ORDER was run, so none passed or failed.
- **A look, not a measure.** Each sample was sixty replies sorted by one reader. About one in
  twenty is not excluded. The corpus text stays on wick, so the rows give my sorting only.

## What changed

- `kin-probe copies`, an inventory command that writes no table
  (`crates/uor-r4-discrete/src/bin/kin-probe.rs`).
- Notebook rows 96, 97 and 98 of `docs/research/notebook/m2-grounded-reply.md`.
- This folder's ORDER and REPORT. No reader, table, kernel or rule changed.

## Measurements

| Count (copied runs of three tokens or more) | Slice, 268,433,031 tokens | Whole stream, 2,091,560,001 tokens |
|---|---|---|
| Records | 67,341 | 519,580 |
| Replies | 80,533 | 619,646 |
| Replies that copy from an earlier user turn | 8,231 | 62,010 |
| Of those, after a first-person token | not counted | 7,220 |
| Of sixty read, told of oneself and then asked | 0 | 0 |

Host counts on wick's CPU (4 s and 31 s). Reports: wick `runs/c446/inv1`, `inv2`, `inv3`.

## What the numbers say

A negative for one configuration: D87, read by copies. It closes no mechanism (§4.1). A learned
read needs turns in which a fact is told and later asked for, and this corpus does not hold them
in any number the samples could find.

## Checks run at the head

- `kin-probe` builds on the laptop and on wick; the command gives the hand-worked counts on a
  toy stream of 59 tokens. No test was added for it.
- The discrete suite was not run: no library source changed.

## Skills used

`native-space-cycle` was read before the ORDER. It made step 1 an inventory, which is where the
unit stopped.

## Still open

- Whether dialogues written for the purpose would teach the read. That is new training data and
  the owner's to release (D28, D41).
- The read in other wording stays as rows 85 to 95 left it: 448, 265 and 341 of 512 on three
  hands' panels. It is not part of M2's done-when.
- Next, by the owner's word: M2's unified-model item, the reader keyed by the trunk, as
  claude-447.

## Plain summary

I set out to teach the reader to read free-worded statements from the corpus instead of by
hand-written rules. The corpus turned out not to contain people stating a fact and later being
asked for it, so there was nothing to learn from. The unit is closed at its first step. No
milestone number changed.
