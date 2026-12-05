# Trunk-side pivot for bet 4 (proposal from the bet 4 lead, 5 Dec 2026) [claude]

Status: a proposal to the coordinator. Nothing here is decided or started. M2 blind is 21/128, bar 52/128.

## What four units established
| unit | question | result |
|---|---|---|
| claude-496 | mean-frame ternary keys on the frozen trunk | KILL, 7/52 held out |
| claude-501 | write gate at the name-end, keyed from its state | KILL at the training gate; the gate shut |
| claude-502 | pair read over every position, no gate | KILL at the training gate; 22 to 24% of TRAIN reads (11 to 13% of validation reads) land off any name-end |
| claude-503 | label-given probes for the name-end | NOT SEPARABLE; precision under 51%, a third of name interiors flagged |

Two things held every time positions were **given**: the name-end state keys the right slot for unseen names (92 to 98% on each unit's own validation data) and a small pointer finds the value from there (94.5 to 97%). One thing failed every time positions were **not** given: finding the name-end. The probe adds that this is probably not only a ternary-reader problem: with labels given, linear and nearest-neighbour integer probes did not find it either. Why is not established; one hypothesis is that a causal state at the last BPE of a multi-BPE name cannot tell the name is over, but a lookahead probe did not fix it.

None of this has held-out support. All of it is on generators A2 and A3; H2 block 1 and strict panel c are sealed and unspent.

## What should stop
- Any further read that needs the name-end as a position (gates, pair reads, masks) on this snapshot.
- Unit 2 as it was described (train a marking signal **at** the name-end). Four causal probes with the labels given did not find a transferable marking at that position, and if the boundary is not decidable there for a multi-BPE name (a hypothesis), a trained signal would be learned per name token, which is what the token-identity baseline already does (59.7% recall, 0 on unseen final tokens).

## Options (recommendation first)
1. **Punctuation-anchored slots (recommended).** Move both ends of the read to positions that are found by token id and are causal: write one slot per clause **at its closing DOT** (the state there has seen the whole name and the value), and read **at the question mark** (the state there has seen the whole asked name). Localisation is then free; the burden moves to whether the trunk carries the actor's identity forward a few tokens to those two positions.
   - Unit A, cheap, existing A3 frames, minutes of CPU, label-given: among a passage's DOT frames, is the asked actor's clause the nearest to the question-mark frame under an integer distance (ternary masks as in claude-502, plus a non-ternary integer probe so a failure is not blamed on the masks), on unseen names and held-out clause wordings? And does a pointer from the DOT back over its clause find the value? Kill rule in the same shape as claude-503. The earlier finding that identity is not at the answer position predicts this may fail on the frozen trunk; that is the point of measuring it first.
   - If A passes: Unit B is the claude-502 pair read with candidates restricted to DOTs and the question mark, read on sealed H2 and panel c. No trunk training.
   - If A fails: Unit C trains the trunk on a pod with a local geometric objective that pulls the question-mark state toward the DOT state of the asked actor's clause and away from the other clauses' (rank-margin on integer L1, no softmax, no next-token credit through the read), then B. This is the "training signal into the trunk" the coordinator asked for, aimed at positions the model can actually find.
   - Cost: A is one short CPU unit. C is a pod run and should be sized and announced before it starts.
2. **One-step-late write.** Write the slot at the first token **after** the name, where the boundary is decided. The lookahead probe is the nearest evidence and it is not encouraging: precision 46.8% and held-out recall of 69 to 71%. I do not recommend it.
3. **Close slot addressing on this trunk** and put bet 4's time into the trunk itself (bet 3's line or Path A). This is the owner's call under CHARTER 4.1. I would take it if Unit A fails and Unit C's pod cost is judged not worth it.

## What I would not do
Use token matching outside the model to find the name (the question's name tokens looked up in the passage). It would localise well, but it is the reader line the owner dropped (D92/D93), not a read built inside the model.

## Kill shape for whatever is chosen
Pre-registered ORDER, fresh-context red team before any run, one run, an 80% training-side gate before any sealed read, H2 lower bound of 80% on both seeds and 17/24 on strict panel c for a PASS, no third variant.
