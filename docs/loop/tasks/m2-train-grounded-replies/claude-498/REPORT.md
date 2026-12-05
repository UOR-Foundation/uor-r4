# claude-498 report — bet 1 step 0 (negatives first) [claude]

Headline: blind R1 stays **21/128** vs bar 52/128. This unit did not move it.

**Verdict: KILL**, by the rule frozen in ORDER.md. One run, Wick CPU, 11.2 s, panel sha `8ce15f33…a92c4a39f` pushed before scoring (d4dc2887). Evidence: `s0/evidence/` (c6889bd4).

## Negatives
1. **The hand read never reaches the values on fresh wording.** Gold is first in **0/24** elections (bar n_gf >= 12). In all 24, real margin equals control margin exactly, so neither the gold nor the exchanged value is in the top two. Removing both changes nothing; the read ranks name pieces ("lla") and clause words (" had", " who") from the longer "who had walked in early from the garden" gap.
2. **The gate cannot be scored as a separator because there is no real match to separate.** It fired on 1/24 real (bar >= 22) and 1/24 controls (the same prompt, margin 6,800, copying " had"). Min real margin 52, max control margin 6,800; real > control in 0/24 pairs. (d) = 0/0 gold-first, 0/24 over all elections.
3. **On TRAIN the margin does differ** (control 23..5045, real 23..7297, n=23; T = 5045), so the control works where the old template is used. The failure is the read on new wording, the leakage the red team named, in a stronger form than expected.
4. Ordinary text: gate fired 0/4 (report only).

## Meaning
Per ORDER.md this KILL **ends hand-built reads and heads on this checkpoint**; no second variant and no next probe before the Stage 2 gate (bet 2) is read. The hand read had only ever worked on the template it was tuned on. What would test the head fairly is a read the model learns itself (bet 2) or trained binding (bet 3), not another hand read.

## Instrument gates
Model and tokenizer shas, fresh words unused, head parity 48/48 all passed. Model c488/run-A300 `stage3.uorbfy04`. GPU was shared (Stage 2, ils10d, prod_sa); none touched. A first Stage 2 capture took a step-log line; the tok/s line was recorded right after (both committed): 3,790 tok/s at gstep 8810.
