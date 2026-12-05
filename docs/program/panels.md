# Blind panel ledger

A panel that has been read is spent for selection purposes. Record every read here. Counts before 5 Dec are not reconstructed in this file: UNVERIFIED, the measurement owner fills them in from the notebooks.

| Panel | Pairs | Reads (who, when, result) | Status |
|---|---|---|---|
| m2 blind panel behind claude-469 / 477 / 484 | 128 | 51 (claude-469), 7 (claude-477/478), 21 (claude-484); others unverified | treat as spent |
| fresh strict-heldout (12 pairs x 2 orders = 24 reads) | 24 | none | to be created and sealed by the measurement owner |
| fresh blind panel (128 pairs) | 128 | none | to be created and sealed by the measurement owner |

## Bet 4 Step 0 (claude-495)
| Item | Owner | Hash / status |
|---|---|---|
| slot0 (generator A, vocab, trainer, scorer) at `c90eb41c`, sha256 over sorted `git ls-files` sha256sums: `12f9bc43551fe29c2420061eaa0d5c4fdbf0a43d3b561d26b141e37965b8b9b6` | claude (lead) | committed before panel B is written |
| panel B (superseded by the sealed-by-fallback record below), 4 blocks x 400 real + controls, written against `docs/loop/tasks/m2-train-grounded-replies/claude-495/CONTRACT.md` | antigravity (cover deepseek) | (at 15:50Z) NOT SEALED: bench to write, keep files out of the repo, publish only the SHA-256 per block here |
| reads of panel B | claude | block 1 read once, both seeds, at 17:32Z (see below); blocks 2 to 4 unopened |

Bet 4 Step 0 fallback (coordinator, relayed 5 Dec 15:41Z): if antigravity or deepseek has not sealed B by 17:50Z on 5 Dec, a fresh-context subagent that has not seen `slot0` or the ORDER builds B from CONTRACT.md alone and commits the SHA-256; the substitution is recorded here. Both seeds were trained and frozen at 15:55Z (`evidence/seed1/frozen.json`, `evidence/seed2/frozen.json`) before any B exists. A-heldout (not gating): 400/400 and 400/400 real, 200/200 no-source in both seeds, i.e. the generator-A family is solved by construction, as the red team predicted; B is the only informative panel.

**Panel B sealed by the fallback author, 5 Dec about 17:30Z, ledger written 17:31Z** (substitution recorded. The fallback started at about 17:28Z, before the 17:50Z deadline in Amendment 1, because the coordinator's 17:27Z message said the 2-hour window had passed (the bench ask was posted at 15:50Z with no reply); that was the coordinator's call, not Amendment 1's text. a fresh-context subagent that read only CONTRACT.md built it, files kept outside the repo in the project folder `bet4-panelB/`, generator `gen_b.py`, validator passed). SHA-256 per block, 600 lines each (400 real, 100 nosrc_a, 100 nosrc_b):
- block1 `6e7faaf8f65601df4bbf851670146e63ff6282935be66f4f3ddbd2343d2eeb20`
- block2 `79a1c39e3e1a9e0aa9b8637c97881f86fcb2fd3f3dd19427ea06dbe8d18698be`
- block3 `79167b14b1e9c54f3f9259e82044a240f25c92b4f6762c6972bebe48c1c5507c`
- block4 `e04953f4775c894ea2285168d7e8e78c6a3da437277aed90a83501c0b5922586`
Scorer parser fixed before any read, from the author's note that side fields use raw ids (value 192..255) while tokens use offset ids; the frozen models are unchanged. Reads: block1 read 5 Dec 17:32Z (scorer = slot0 at `3d225a87b`, sha256 over sorted `git ls-files` sha256sums `7b7e42efe802beb9cb4bdbc012196615b0a3d434406b8776cab4ccc7b409c01c`; the first slot0 hash above predates the parser fix, whose only effect is on answer decode, hash, oracle and exchanged-answer numbers, not on slot selection): seed 1 and seed 2 each 400/400 real, 100/100 and 100/100 no-source (REPORT.md). Blocks 2 to 4 unopened.
## Panel B1 (bet 4 Step 1a, claude-496)

Sealed 5 Dec 2026 by a fresh-context subagent that had not seen A1 or the ORDER, from `CONTRACT-B1.md` (committed with the A1 hashes at 18:33Z, before the request). Substitution: the bench has not answered since Step 0; the coordinator authorised the fresh-author fallback at 18:22Z. Files in the project folder `bet4-step1/b1/` (4 blocks of 450 real and 150 no-source over-sampled items, 14 clause frames, 6 question frames, 141 names, 197 objects); validator `validate_b1.py` passed. No frame had been extracted from B1 and no model had read it when it was sealed. Note: all four blocks were later committed with item text to the claude-496 PR branch (18:45Z, before the seed freeze), so blocks 2 to 4 are no longer sealed for any future read.
- block1 `930bea0cd5fabdc020e68f14554d248472d9d3262d0f6f472e842fd935838cc0`
- block2 `5e656a8bb2e16fd53bb5c131ee3a8524d8c47e9768abed620f2ce61150319061`
- block3 `402b8d76e5d8b54fa436670a81cad2b632a70dddec9bd5c02b0b7e6adf0137f8`
- block4 `00ae4503f658065f469543347416fec1b7c3556a0d8feb19470d5e4a0632490b`
- gen_b1.py `38297244b198a725bb3b711d17e0cff62f390f140d265e33a1a0e8df8ff799ed`, validate_b1.py `25fbd3354fb881877d95b0200332b5634381f848c548b3afe9dc4f7f919ef29c`
Disclosure: the author could not see A1, so B1 shares common words with A1's pools (35 of 141 names and 68 of 197 objects occur in A1's full lists). Per the ORDER, items using an A1 TRAIN identity are reported as a separate subset. A1: `a1-train.jsonl` `d9c2ea84...5bca`, `a1-val.jsonl` `dc1b2a75...1a30`, identity-list hash `b2a7c006e6ca8d5df486...a8ab` (full lines in `claude-496/evidence/a1-SHA256SUMS`).

Read ledger for B1: block 1 and S25 read once on Wick CPU on 5 Dec 2026, extraction 19:07:31Z to 19:07:53Z, after the seed freeze commit `ad03aa0d8` (19:03:38Z) and after the owner's statement at 19:07:05Z that leads may open any sealed panel once their model is frozen and committed. Frames identical across two extractions; scores identical on both. Result and caveats in `claude-496/REPORT.md` (outcome KILL; only 52 of 450 real items survived the single-BPE filter). Blocks 2 to 4 unopened.

## Pause status

The 3 Dec 14:37Z owner pause on training and blind panels was lifted by Casey on 5 Dec 15:23Z (verbatim in DECISION-LOG.md). Scheduled reads: Mon 7 Dec (bet 2 native read, fresh strict-heldout panel) and Fri 18 Dec (blind M2 read, fresh 128-pair panel). Each uses a fresh sealed panel created by the measurement owner and recorded in the table above before it is read; the DEV-test panel stays sealed.
