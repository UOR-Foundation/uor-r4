# [codex] S24 · The reader learns which value belongs to Adela or Alaric, but the value still receives no opening vote

## What did not work, first

On two actor pairs unseen during fitting, the correct-label model preferred the requested value on 8/16 questions. Neither it nor the exchanged-label model answered both source-choice questions correctly in any of the eight shared contexts. Across all 216 crossover replies the requested value had zero sparse weight in the opening read and never ranked first across visible memory. All replies ended naturally. With Adela carrying the arrow and Alaric the balloon, the fitted reader gave the two requested sources positive margins of 37,442 and 12,968. The generated replies were “ Ada carried.” and “ Aist theser.”. [Full replies and token IDs](evidence/crossover.jsonl)

## What changed

[codex] replayed the original S21b experiment and measured correct-label and exchanged-label native query and key gradients **at the same weights and on the same question** before each update. In all 12 observations, both labelings selected the same competing source occurrence outside the two values. The frozen first question's rival was token 439 at step 4 under both labelings. The requested and exchanged values were at steps 10 and 17. Pushing down the same competing source gives the two updates a shared direction. Their cosines were positive throughout, 0.6634–0.7232 for WQ and 0.7216–0.7736 for WK. These are four historical questions on each of three trajectories, including repeated starting states. The exact integer dot products and squared norms are retained. [S20 source credit](../ncq-001s/S20-REPORT.md) · [S21b raw results](../ncq-001s/s21b/evidence/one-article.jsonl) · [Matched gradients and scores](evidence/observations.jsonl)

For two questions on the same passage, let $m_A$ and $m_B$ each be the requested value's native score minus its partner's. The discriminative component is $I=(m_A+m_B)/2$. The common preference for the value assigned to A is $B=(m_A-m_B)/2$. The worse signed margin equals $I-|B|$, so both questions require $I>|B|$. At S21b's final correct-label step, the original fact order had $2I=16{,}427$ and $2B=98{,}375$. Source preference overwhelmed the actor contrast. With fact order reversed those figures were 11,307 and −3,071 and both questions preferred the correct values. This explains how the historical 3/4 passage-rank-one result coexisted with failure across both orders. The exchanged fit gave 2/4 and also failed.

S24 trained against the worst of eight signed margins covering both value assignments, both fact orders and both questions. Its hinge target was 1,024 native score units. Each iteration proposed a weakest-row update and an update summing the eight signed adjoints. For each direction it tried three fixed learning rates with cloned integer weights and optimizer moments. Acceptance required strict lexicographic improvement of the ascending margin vector after full native forward replay. All model inputs were ordinary token IDs. The fitter supplied source addresses only to the training adjoints. [Registration](ORDER.md) · [Native contract](NATIVE.md) · [Implementation](s24/src/fit.rs)

## Measurements

| Supervision | Eight trained questions preferring their true value | Worst margin in supervised direction | Accepted updates | Reciprocal TRAIN contexts /4 | Reciprocal exposed DEV contexts /8 |
|---|---:|---:|---:|---:|---:|
| Frozen | 4/8 | −40,732 (true direction) | 0 | 0 | 0 |
| Correct | 8/8 | +6,726 | 5 | 4 | 0 |
| Exchanged | 0/8 | +2,115 (opposite direction) | 6 | 0 true, 4 opposite | 0 true, 0 opposite |

The fitted weights had opposite effects when the labels were reversed. This passes the registered one-article source-binding criterion. Two of the three actor pairs served as transfer checks only after both endpoints were locked. Every margin and all six candidate margin vectors at each iteration are retained. [Raw fit](evidence/observations.jsonl) · [Independent reconstruction](evidence/summary.json)

The fixed-weight crossover separated familiar names from familiar values. It used all nine combinations of three actor pairs and three value pairs. Each combination appeared in eight permutations. Six combinations were new recombinations of exposed material. The correct-label fit retained the relation for the trained actors across all three value pairs. With the other names it made one reciprocal pair in 24 contexts and passed zero complete eight-question cells. The result narrows the transfer failure to a dependence on which actors were named under this template. [Crossover registration](CROSSOVER.md) · [Crossover summary](evidence/crossover-summary.json)

| Model | Positive true margins, Adela/Alaric | Positive true margins, other names | Requested value token appeared anywhere in reply | All replies with natural EOS |
|---|---:|---:|---:|---:|
| Frozen | 13/24 | 24/48 | 3/72 | 72/72 |
| Correct labels | 24/24 | 25/48 | 4/72 | 72/72 |
| Exchanged labels | 0/24 | 24/48 | 3/72 | 72/72 |

A value-token mention measures presence only. The corpus comprises one wording, three specific actor pairs and three value pairs. Every reported crossover comparison reuses these actors and values.

## Checks run at the head

The [fit verifier](verify.jq) reconstructed all 12 S21b grades, both parameter hashes at every step, all hinge losses, the gradient norm identities, both optimizer chains and every S24 candidate choice and tie. Seven intentionally corrupted inputs were rejected. The [crossover verifier](verify-crossover.jq) checked arm and prompt coverage, decoded-token membership flags, prompt hashes and the 72 diagonal comparisons against the independent fit receipts. Each fitted artifact passed a serialize/reload comparison on 260 prompt steps, with matching outputs, carry, shift history, read state and KV memory. The bytes of the source checkpoint and tokenizer matched their original hashes after fitting. The user-authorized Apple M1 CPU development fit took 27.53 seconds. The original S21 TEST received no forwards. [Exact artifacts and commands](REPRODUCE.md)

## Skills used

[codex] used the native-space replay contract to bind each update to the scoped integer WQ/WK optimizer and the same prepared model that the client serves. Each candidate was accepted using real recurrent replay. Each saved artifact was checked against its in-memory trained state.

## Still open

The trained actor pair transferred across values. The reader still needs to carry the identity of a newly named actor from the source to its value, recover that actor when asked, and win votes against the other visible tokens at the point of emission. The present result establishes separate limits on actor transfer and opening sparse support. Later-token support and correct full answers require their own evidence.

## Plain summary

Changing the learning signal made the two questions choose the values assigned to the two trained names, including after the values exchanged hands. That behavior followed the names to new values. It failed on the other names, and even a correct preference between two facts could lose to the rest of memory before the model said anything.
