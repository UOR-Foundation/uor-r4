# claude-508 order — computed-address context rows in the V4 trunk [claude]

Parent: claude-506 REPORT (PR #4556). Written before any code or run. Assigned by coordinator relays (5 Dec 22:56Z, 23:03Z; 6 Dec 02:28Z), not by Casey's own words. Headline served: the project goal (language quality of the trained geometric line at laptop cost). It does not move the M2 number (21/128, bar 52/128) and opens no sealed panel. Numbers are micro-BPB on DEV-tune (10,807,417 targets) from bet 3's `claude500-q0` scorer; "order N" is a count table with N tokens of context.

## Plain statement
claude-506 found that at equal tokens the trained V4 behaves like a learned two-token table: `c0` (250M tokens) is 0.192 BPB behind the two-token table counted on its own tokens, `f0` (735M) is 0.006 behind its own, and neither has any of the third token's value (0.170 at 250M). A zero-layer model is within 0.035 of the one-token table, so the embedding, head and loss are not where the bits are lost. This unit tests one change: **give the trunk rows addressed by the exact identity of the last 2, 3 and 4 tokens, with the address computed, not learned.** One arm, one size, three seeds, one decision table. There is no second size, no second budget and no retune inside this unit.

## Mechanism (fixed here)
- A table of 3 blocks (context lengths n = 2, 3, 4) of 2^18 rows, 30 numbers per row, Q15 `i16`, initialised to zero: 23,592,960 added parameters. Total 34,456,064, which is under bet 3's `sk64` arm (34,750,976). Everything else is the `sk16` shape (dim 1024, 6 layers, PKM 8 x 16, 64 x 64 head, `HuiBelkinRescaledSquare` k 64).
- At the position whose input token is x_t, for each n the window is (x_{t-n+1}, …, x_t). It is read only if it lies inside the current record: no BOS in it except in its oldest slot (the count tables' admission rule). Its exact code is the sum of x_i · 4096^i (at most 48 bits). Two row numbers per n are `splitmix64(code XOR seed(n, p)) >> 46` for p = 0, 1, with six fixed published seeds. So up to six row reads per token; the two probes per length make two distinct windows share both rows only rarely.
- The rows read are added to the layer-1 input beside the token embedding: coordinate d receives sign(n, p, d) · row[d mod 30], with the signs one fixed bit of `splitmix64` of (n, p, d). One add per coordinate and row; no product of learned quantities, no softmax, no matrix product, no dense layer, no floats. The row gradient is the existing layer-1 input gradient folded back through the same signs. Rows train with the trainer's existing integer AdamW and the unchanged loss.
- One function in `uor-r4-native-vector` computes the row numbers from a token history; the trainer, the evaluators, the scorer and the serving session all call it (the look-back read's pattern, `butterfly_lookback.rs`). The table is an optional section of `UORBFY04`, absent by default: existing artifacts stay byte-identical and every existing test stays green.
- Direction lock: a table addressed by exact token identity is the address-cell / exact-memory family (coordinator reading, DECISION-LOG 5 Dec 22:56Z).

## Checks before any pod (each is a stop if it fails)
1. With the table present and all zero, model outputs and gradients of every other parameter equal the `sk16` model's exactly (unit test).
2. The row function gives the same rows in training order, in evaluation and in a serving session fed the same tokens (unit test), including across a BOS.
3. CPU reference and CUDA kernels agree on the loss and on the context-row gradient for a small batch, by the trainer's existing parity path, on Wick's GPU when it is free of other sessions' timed work or else as the first minutes of the pod.
4. A 200-step throwaway shows a falling loss, non-zero rows and no kernel error.
5. Fresh-context code review of the crate and kernel diff.

## Runs
- **Arm X:** the mechanism above, bet 3's claude-505 `sk16` recipe unchanged (`c0`'s command without the three `--sft-mix` flags; ranges, schedule and vocabulary table as in claude-505's PROTOCOL), 250M tokens, seeds 20261128, 20261205, 20261206. Three runs, one per seed, each run once; a crashed run is rerun once with the same seed.
- **Controls, not rerun here:** bet 3's `sk16` and `sk64` runs at the same three seeds (their masses tapes, scored by the same scorer). The S250 count tables of claude-506 (order 1: 2,997,865; order 2: 2,392,245; order 3: 2,222,007).
- **Side arm S, reported only, one seed (20261128):** the same table and budget, but each row number comes from 18 sign bits of the layer-1 rotor state after the previous position (fixed coordinates per n and p, no gradient to the address) instead of from token identity. It answers the coordinator's question whether a learned geometric code can match the exact address. It enters no decision. It is built only after arm X's runs are launched; if it is not built and checked inside this unit it is recorded as "not run".
- Scoring as claude-505: unchanged scorer source plus the row function, DEV-tune only, the same pre-gate (floor under 1 per mille, exact unit sum) and the same rule for the score scale k; a run that fails the pre-gate is "no result" and the unit reads "no result".
- Compute: Vast pods, one seed per pod where pods are free. `c0`'s run took 13,793 s; I expect about 4 to 5 hours per run and **$10 to $25 in total** for arm X and S, under the $50 that needs no wait; the measured rate is reported after the throwaway, and I stop and ask if the projection passes $50. Completion watchers destroy the pods. Scoring on Wick CPU.

## Decision rule (recorded now)
Per seed, D2 = X − (S250 order 2) and D3 = X − (S250 order 3), paired record bootstrap bands from the scorer, all targets.
- **(1) Beats the two-token table:** the whole band of D2 is below zero on all three seeds.
- **(2) Beats the learned-key table of the same size:** the worst seed of X is better than the best seed of bet 3's `sk64` (all targets). If bet 3's `sk64` tapes do not exist when X is read, (2) is "not available" and is read when they do; nothing is rerun.
- **PASS** = (1) and (2). Record: computed addresses carry context the layers did not learn at this budget; the next step is one costed unit on the 735M budget and on serving cost.
- **(1) only:** record that the arm beats the two-token table but is not separated from more learned-key table; no follow-up is funded from this unit.
- **(1) fails on any seed:** the arm is closed at this size and budget. No second size, no second address.
- **The real target, reported beside every branch (coordinator, 6 Dec 02:28Z):** the share of the third token's value captured, c = (2,392,245 − X) / 170,238 per seed and as the three-seed mean, with D3 and its band. c ≤ 0 means none; c ≥ 1 means the arm matches or beats the three-token table. The same on novel targets (order 2: 2,606,061; order 3: 2,465,344).

## Rivals, stated now
- **Memorising the training text.** Read beside the headline: novel targets, bet 3's clean records, and D2 on the targets whose two-token context never occurs in S250 (claude-506's bin).
- **It is a count-like table inside the model.** A pass shows the trained line can absorb what counting gives through its own head and loss; it does not show the layers improved. The zero-layer `z0` and the `sk16` control bound what the rows add.
- **Parameters, not addresses.** That is what (2) is for.
- **Speed.** Reported per run: training tokens per second, decode tokens per second through `step_greedy` on Wick, parameter count, bytes read per token. A pass that loses the laptop is stated as such.
- **The hashed table is small against the contexts.** S250 has 1,753,287 distinct two-token contexts and 2^18 rows per length; the fraction of DEV-tune positions whose two rows are both shared with a more frequent training window is reported per length. It is not tuned.

## Constraints and conduct
Integer only in everything committed. No API key read or printed. No binaries, tapes, token or model files in git. DEV-test and every sealed panel stay sealed. One fresh-context red-team pass on this ORDER before any code is merged or run; PROTOCOL with exact commands, seeds, config hash and the six seeds of the row function before any training; REPORT negatives first; own fresh-context review; merge queue. Every deviation disclosed.

## Stop-and-ask (to the coordinator)
A check above fails and the fix would change the mechanism; projected spend passes $50; bet 3's recipe or ranges change before X runs; the `sk16` control differs from `c0` by more than claude-505's instrument check allows; a result needs a measurement this ORDER does not name.
