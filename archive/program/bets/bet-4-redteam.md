# Red team: bet 4, slot addressing (Skeptic)

Read: bet card, POSTMORTEM-M2, bet-1-redteam, PORTFOLIO, CHARTER 3/4, D94 row, headers of mechanisms/address-cells and route-read. Unverified: codex-4414..4420 and claude-493 reports, generators, BRIEF.

## 1. Why not a variant
Not shown. address-cells.md (nearest-address placement, ACTIVE) and route-read.md (address-routed dot-product read) already exist; claude-493 has segment keys; D94 closed a write-time structure (the 512-byte writer) by freeze, not by a measurement. Bet 4 is typed write plus nearest-key read, a combination of those. The first ORDER must name the diff; the card does not. It is also the fourth framing of one blocker, name-to-fact binding.

## 2. Step 0 numbers
- Chance is unstated (1/k for k slots); 90/70 are not on a common scale. State k.
- n=100: 90/100 has a 95% interval of about 82-94%; a 70% point has about 60-79%. Gate on the lower bound (>= 80% for PASS), not the point.
- 70-90% called KILL is a dead zone with a decision attached; CHARTER 4.3 asks for 2 seeds before a decisive call. Joint rate for the three conditions is undefined.
- A synthetic PASS predicts almost nothing about text: the generator supplies actor and role, so an exact lookup should reach about 100%. It tests only whether integer gradients can train a key and selector. Say so in the PASS wording.
- Missing baseline: hash of (name, role) to slot. If it also scores >= 90%, nothing was learned.

## 3. Writer-event key: hidden help (main hole)
Who supplies actor/role at write time? In step 0 the generator; in a real conversation the model must infer them, which is binding moved earlier, not removed. The question side must map "where does Bob live" to (Bob, home): "find the name in the question", which the card says it sidesteps. Nearest-key on fresh identities either reduces to token-hash equality (trivial pass) or does not generalize. Step 0 cannot tell which.

## 4. Direction lock, D28, D85
Compliant on paper: bounded integer dot or distance (D94 admits in-context associative reads), integer sparsemax or top-k, count table lawful. Gaps: tie-break, slot allocation and eviction must be deterministic and bit-identical across GPU/CPU/M1 (D85), unspecified. A generator-computed key is a scorer-side position, i.e. the D92/D93 reader line; the owner's ruling covers keys made inside the model. "One KILL ends it" must read "closes the configuration" (CHARTER 4.1).

## 5. Selection and leakage
Fresh template and identities from the same generator that trains the model share structure; use a second generator, written by someone else and sealed before training. Define the exchanged-answer control (it can flip by swapping slot content, not selection). Add a no-actor-field ablation. Log reads in the panel ledger. The card's step 1 bar (20/24) and PORTFOLIO bet 4 (52/128 PASS, <30/128 KILL) disagree; reconcile, and CHARTER 4.5 needs a FIT sheet before any claim on the registered bar.

## 6. Change and verdict
Single change: keys come from model state, not fields. Writer key from the writer-position state, question key from the question-position state, same trainer; PASS = lower 95% bound >= 80%, 2 seeds, held-out generator.

**Verdict: START WITH CHANGES.**
