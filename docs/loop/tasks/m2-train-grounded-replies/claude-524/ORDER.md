# claude-524 order — synthetic mechanism harness for the long-range read; no corpus training until a design passes [claude]

Owner direction (Casey, 6 Dec 12:54 PM and 12:55 PM ET, verbatim): "what the hell this sounds like we are nowhere close at all, have we not actually figured out attention and prediction and full chat capabilities?" and "if we haven't solved attention or prediction then why the fuck are we spending days training shit that has no chance of working?"
Program rule that follows (coordinator, 17:55Z, not the owner's words): no corpus or model training starts until a long-range read passes synthetic mechanism tests; race three or more read designs; pre-register the bars.

Headline this unit serves: **M2 blind complete correct replies, 21/128, bar 52/128.** This unit cannot move it. It decides which read design is allowed to try.

## Plain statement
Four small tasks, generated on the fly, each asking for a token that can only be known from earlier in the same sequence. Three context lengths: 64, 512, 4096. Every candidate reads the sequence once, left to right, in integers, with a bounded number of memory reads per token. A candidate passes only if it is right at least 95% of the time on every task at every length.

## Tasks (vocabulary 4,096 ids; ids 1 and 2 are the separator and the query mark)
- **COPY.** `x1..xn SEP x1..xn`, tokens uniform, n = (L-1)/2. Scored: the second copy from its third token on.
- **INDUCT.** L/8 pairs (A, B) fixed for the episode, emitted in random order with zero to two noise tokens between pairs. Scored: B after A, from A's second appearance on.
- **RECALL (multi-query).** L/4 pairs `k v` with distinct keys, then the query mark, then queries `k ?` to the end of the sequence. Scored: every answered value.
- **ALIAS.** RECALL, but each query uses an alias token for the key. The alias map is one fixed bijection over 1,024 keys for the whole run and is never given; it has to be learned from training episodes. 10% of aliases never appear in a training query; they are scored separately as **held-out** and gate nothing (no mechanism can know them; the number shows that honestly). Pairs are capped at 768.
ALIAS is the miniature of the case that failed in every real run (the question names the fact in other words). COPY, INDUCT and RECALL are the three the coordinator named.

## Candidates (all integer; no softmax, no dense layer, no matrix product)
- **R1, session rows with a hierarchical computed address.** Four tagged tables (context of the last 4, 3, 2, 1 tokens, 2^16 two-way slots each). Write: context to next token. Read: longest context that hits, backing off to shorter. At most 8 slot reads per token.
- **R2, sign-keyed superposition memory.** No tags. Each key picks 8 cells by hash and a sign per cell; the 12 bits of the value are added with those signs; read multiplies the signs back and takes the sign of the sum per bit. Sizes 2^12 and 2^16 cells. Same four context orders, a longer order is accepted only when all 12 bit sums reach 6 of 8. This is the phase-keyed read in its Z/2 form (XOR and add).
- **R3, recurrent state read through trained state rows.** Six leaky traces of token sign codes (384 integers), an 18-bit sign code of the state as the address, 2^18 trained majority rows. This is the form the trunk has had (state in, trained table out), kept as the control for "a fixed recurrent state".
- Shared by all three for ALIAS: one **trained canonical-key row** per token, learned by counting with a computed label (the earliest earlier position whose next token equals the gold token names the key). One extra read.
- Not in this first race, stated: an integer sparsemax attention with learned query and key (Path A). It exists only inside the corpus trainer; porting it to this harness is the next candidate if none of the three passes. A softmax transformer as an off-path reference is **not run here** (no such toolchain on this machine); the bar below does not depend on it.

## Protocol
Three seeds (20261128, 20261205, 20261206). Per task and seed: train on 2,000 episodes of length 64, 200 of 512 and 20 of 4,096; test on fresh draws: 200, 50 and 8 episodes. Training changes only the canonical-key row and R3's rows; R1 and R2 have nothing else to train. Reported per task, length, candidate and seed: correct / scored, the largest number of memory reads on one token, memory cells.

## Bars (recorded before any run)
- **PASS (a design earns a corpus step):** at least 95% on COPY, INDUCT, RECALL and ALIAS (seen aliases) at 64, 512 and 4,096, on every seed, with at most 64 memory reads per token.
- **FAIL:** under 95% on any task at any length on any seed. No retuning of a failed candidate inside this unit; a changed design is a new candidate with its own line in a new order.
- Passing is necessary, not sufficient: these tasks have exact token keys. What a pass earns is one corpus-free step toward language (keys made of several tokens and wordings never seen), not a training run.

## Rivals this unit cannot separate
- A candidate passes because the tasks were built around it. R1 is exact memory and is expected to pass the three exact tasks; that expectation is recorded here so a pass is not read as news. The informative cells are ALIAS, the two sizes of R2, and R3.
- The canonical-key row passes ALIAS because the alias is one token. Multi-token and unseen wordings are the next harness step, not this one.

## Scope and cost
One Rust program in this folder, no dependencies, CPU, minutes. No corpus, no model file, no sealed panel, $0.
