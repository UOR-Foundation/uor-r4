# claude-494 H0 report — a confident copy vote picks the coarse cell (negatives first) [claude]

The protocol `H0-PROTOCOL.md` (commit `922761e99`) and the scorer `h0/` (commit `0fbc7b9e8`) were pushed before the one run, 12:37:46–12:37:58 UTC on 5 December 2026. Wick CPU only: 4 pinned cores, nice 10, 11.7 s wall, 76 MB resident. Binary sha256 `1140f53b3fa5f6715b9f1b3917076ba703cad3d586cfef6430736eb943c87340`. The model is Stage 2 `stage3.uorbfy04` (`c35f974e…`). No file under `crates/` was edited, and none had to be: the rule runs in the harness's head recompute, which is tied to production by head parity. Evidence in `h0/evidence/`: one row per scored prompt (`h0.jsonl`) with the rule, rule-off and no-source-control fields, the four ordinary rows, the summary on the last line, stderr, timing and the Stage 2 readings.

**Verdict: KILL.** (d) is **0/21** (KILL ≤ 6), and the no-source control fires **24/24** (PASS needs ≤ 2).

## Negatives
1. **The rule fixes the coarse cell, but no answer comes out: (c) 20/21, (d) 0/21.**
   - The rule fired in 20 of the 21 elections. Each time it put the head in the gold token's cell (14/15 strict, 6/6 rephrased); with the rule off, (c) was 0/21.
   - Inside the right cell the greedy token is still wrong every time. It is a common capitalised word from the same cell: " quit" for " barrel", " Billy" for " baseball", " Gra" for " bridge", " Maybe" for " bucket", " Bear" for " castle".
   - **Where the 21 losses go:**
     - **fine head, 16:** the gold slot holds the full fine copy vote, 32,768, and still loses. The fine mix uses the same gate g, 4,022–4,349 of 32,768 (about 13 %), so the fine head's prior wins inside the cell exactly as the coarse prior won across cells.
     - **value path, 4:** all four have a non-empty advancing-copy cursor. Production then votes the cursor's entries, not the picks, so the gold slot gets 0 copy vote.
     - **gate, 1:** the one election with support 2 (p₁ 18,176 < tau 29,491); the rule did not fire and the mixed coarse cell was wrong.
     - **cell table, 0:** the copied token's cell was the gold cell every time the rule fired.
2. **The rule fires when there is no source: 24/24.**
   - With both value entries removed from the memory, the k\* = 8 read still puts all its weight on one entry in every case (p₁ = 32,768).
   - So the rule forces the cell of whatever ranks first: " carried" 7 times, " the" 4, and word pieces ("vel", "ia", "ian", "ser", "l").
   - It changes the greedy token in 17/24. The forced output is " Blue" 7 times and " " 6, against " I" or " The" with the rule off. It is never gold.
   - The cause: at k\* = 8 the sparsemax weight is close to a one-hot argmax, so p₁ says nothing about whether the match is real.
3. **Ordinary text: the rule fires on all 4 of S44's held-out sentences** (diagnostic, not a gate).
   - It copies an earlier word of the sentence: " ancient", " distant", "id", "ove".
   - It breaks one native prediction that was correct ("…the distant vall" + "ey" becomes "eb").
   - It changes "ow" to "ather" where both were wrong, and leaves "or" correct.
   - It replaces the wrong " and" with the copied " ancient"; the truth is " bridge".
   - Net, the rule is worse than the native head on ordinary text.
4. **Limits.**
   - The set is the 21 gold-first elections from claude-493; the 35 elections where the read missed gold are outside it by construction.
   - kappa = 0 and tau were fixed in advance, with no tuning.
   - There is one template family, and the S25 identities were seen in earlier research. The S21 TEST and blind M2 panels were not opened.

## Instrument gates (all passed before any count)
- The model and tokenizer shas matched, and the model has a KV read with a copy gate.
- The S58 seal matched, 24 strict + 32 rephrased.
- **Head parity 80/80** with the rule off, against `ButterflyV4Prepared::step_greedy` and `ButterflyV4Model::step` (greedy token and coarse cell).
- **claude-493 D-old-k\* reproduced:** gold first in 15 strict + 6 rephrased = 21, full weight on gold in 20, and with the rule off (c) = (d) = 0/21.

## What it means
- **The copy is gated twice, and H0 opened only the first gate.**
  - The same g of about 13 % mixes the copy vote into the coarse cells and into the fine slots. Forcing the cell removes the first competition; the second, inside the cell, is lost the same way (16/21).
  - Where the cursor is active, the copy votes do not follow the read at all (4/21).
  - So "the coarse cell is the only head failure" is false. The ORDER's KILL reading applies: the fine head and the value path also bind.
- **Confidence p₁ under a sharpened scale cannot gate a hard override.** It fires 24/24 without a source and 4/4 on ordinary text.
  - Any H1 gate has to read a signal that tells a real match from a forced one, such as the raw score margin before scaling, or the key and query agreement.
  - The no-source control and ordinary text must stay gates.
- **Pivot (L-008; not run here).** The copy must win at both levels and be gated by a real-match signal. Concretely, for a trained unit:
  - one gate driving both the coarse and the fine mix (or a direct copy-token logit that bypasses both priors);
  - a confidence from the unscaled score margin;
  - the cursor's votes reconciled with the read's picks.
  - These are design inputs for Stage 2 or a head unit, not something a CPU read can test. H1 does not start on this result.

## Stage 2 (claude-488) reading
- **Before the run:** the log read 4,753 tok/s at gstep 5766 (line from 12:29:01 UTC, read at 12:37:41). nvidia-smi showed 100 % / 166 W / 5,617 MiB, with `c7_gpu_e8_master` (pid 3142490, 902 MiB) on the card. No probe was running.
- **After the run:** the first log line read **4,590 tok/s** at gstep 5866 (12:45:41 UTC), 100 % / 148 W / 4,710 MiB, with only Stage 2 on the card at that moment.
  - If the logged figure is a stage-cumulative mean, the last 100 steps ran at about 3,250, roughly 32 % below the previous figure.
  - This run used 4 cores at nice 10 for 12 s of that 16-minute window. The Antigravity GPU job (bench note 12:36 UTC) was on the card for at least part of it.

Wick work dir: 65 MB.
