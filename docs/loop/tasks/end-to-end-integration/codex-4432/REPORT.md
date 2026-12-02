# [codex] The learned register often overwrote the actor it needed

## What did not work, first

The learned latch put both correct value addresses strictly first in the entire native memory in **9/128** new contexts. Capturing one token late produced **10/128**. Disabling the learned protection veto produced **18/128**. No wording gave the learned arm a single actor pair that passed all four order/assignment conditions. The registered transferable capture criterion failed. Neither this model nor its gates qualify for promotion.

## What changed

Following [S.28](https://github.com/UOR-Foundation/uor-r4/pull/4419), we trained integer capture, protection and emission gates on 12 actor pairs, selected gain on four DEV pairs, then locked the artifact before scoring eight new pairs. The 256 questions fully cross order, assignment, actor and four wordings. Every pair has equal name length in native BPE tokens and identical final pieces. Actors and one-token values are disjoint across splits. Only token IDs enter the ordinary latch. Pending keys are sealed before the value arrives. Actor coordinates modify scores before the original full-memory top-k, sparse read, copy gate and output heads, including during genuine autoregressive generation.

| Native execution | Both sources first /128 | Target has sparse mass /256 | Correct first token /256 | Correct answer allowing punctuation + EOS /256 | Natural EOS /256 |
|---|---:|---:|---:|---:|---:|
| Original, no latch | 0 | 8 | 0 | 0 | 234 |
| Learned latch | 9 | 101 | 82 | 79 | 252 |
| One-token-late latch | 10 | 115 | 102 | 100 | 253 |
| Exchanged training labels | 0 | 32 | 26 | 26 | 233 |
| Current observation, no register | 3 | 125 | 100 | 99 | 256 |
| Protection disabled | 18 | 114 | 98 | 94 | 253 |
| Oracle mention times, learned writer | 108 | 237 | 226 | 219 | 256 |
| Oracle mention and writer times | 112 | 241 | 230 | 222 | 256 |

All eight arms scored **0/256** on the stricter sequence consisting of exactly the value token and EOS. For example, the learned arm produced `nuts.` with a native period token before EOS. Some first-token successes repeated the value. Each arm self-fed its own outputs to natural EOS, unexpected BOS or the eight-token cap.

## Measurements

In the longer fact form, “That morning, [actor] carefully carried the [value],” the gate captured the intended actor on **208/256 source opportunities**. It captured again one token later on **all 208**, replacing the actor-end observation with the state after “carefully.” It missed the other 48. No intended actor stamp survived to either value in that wording. Across all forms, only **116/512** value entries received the intended actor state, and **71/256** final queries retained their intended state. These are repeated prompt-level opportunities. [Gate-error counts](evidence/gate-errors.json)

With oracle mention times alone the learned emitter and binding coordinates recovered **108/128**, including 219 punctuated self-fed answers. Adding writer timing gained four reciprocal contexts. The analyst supplied three mention times to the oracle. The language-only path still needs to learn when a capture episode ends and protect that observation against the next lexical cue. This experiment isolates a failure of that temporal decision on the new population. [Full measurements](evidence/results.json)

## Checks run at the head

Independent scoring reconstructed the native score, sparse weights, effective copy slots, and output grades from all 3,072 saved rows. A fresh archive download matched every receipt. [Replay and immutable raw evidence](REPLAY.md)

## Skills used

[codex] Used the native state contract, shared integer training/serving operators and closed-loop parity check. The checkpoint was frozen and prior research TEST panels stayed sealed.

## Still open

The longer source phrasing activates the capture decision on adjacent tokens. A candidate fix must learn which recent observation to preserve across that transition. These exposed outcomes must remain outside future fitting and model selection.

## Plain summary

R4 could answer many new names correctly when told when to remember them. In its own causal execution, it often noticed the name and then replaced it one word later. An independent text-only run reproduced all 256 learned traces, including generated tokens and stops. Across the 128 possible paired changes in each control, changing a future value or the question preserved every earlier write examined.
