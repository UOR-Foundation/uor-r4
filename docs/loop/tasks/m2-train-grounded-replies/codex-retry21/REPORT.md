# [codex] Retrying only unresolved reads recovers 32 exact stops on fresh conversations

On Wick, selective retry recovered **32 of 64 stop replies through EOS**, up from zero with blanket retry. No continuation was exact with either rule. The 64 matched pairs used new job and home values across the same four wording families. All 128 conversations reached the question with genuine first-turn assistant history. Each prompt ran both retry rules under all three post-period states. D11, form promotion, source entry, combined copy, remaining-state lookup, EOS and generation limit stayed fixed. [Capture](capture/README.md) · [Paired grades](evidence/comparison.json)

| State at the copied period | Exact stops, blanket → selective | Exact continuations, blanket → selective |
|---|---:|---:|
| Correct state for the request | 0/64 → 32/64 | 0/64 → 0/64 |
| Swapped state | 0/64 → 0/64 | 0/64 → 0/64 |
| No state supplied, original promoted forms | 0/64 → 0/64 | 0/64 → 0/64 |

## The first missed read in the historical 32

All 32 historical stops had the same first failure, at **offset 1**, immediately after “ Your”. Form 123's own row tried its highest-ranked pointer, slot 0 (support 1,626), encoded as `[2,0,2,0,1085]`. Its anchor was the final colon (ID 28) of the prompt. It looked for an earlier colon followed by “What” (ID 1085), to read the token two positions beyond that earlier colon. All 32 histories had three earlier colons in range and zero matching pairs. The pointer had no source. Form 9 won, emitted the correct “ job” (1541), and had a distinct zero-reach pointer to its actual source in the current question. The failure occurred in a losing form, and the old pass-wide flag kept it.

There were **seven** misses on each of these exact replies. At offset 2 the same relative pointer missed in forms 1223, 33 and 9; a direct pointer supplied the actual “ is” (435). At offset 3 a different pointer missed in all three forms; the selected native read and the active job copy agreed on the exact original value-entry address and token. For “garnet tollhouse”, the three emitted source addresses at offsets 1, 2 and 3 were 82, 76 and 11. The complete first pass spelled the correct job sentence and emitted native EOS. Blanket retry then discarded it. [32 pointer searches reconstructed from the actual token histories](evidence/historical-pointers.json) · [All 224 events and their successful source reads](evidence/historical-miss-events.json)

Selective retry resolves a failed pointer at its own step only when a distinct qualified read in the winning row attests the emitted ID **and its exact source address**, with either a direct anchor in the current turn or the expected address of the existing combined copy. One unresolved miss still triggers the ordinary empty-read retry. The historical 32 shaped this definition; the fresh outcomes below are the test. A source witness certifies what a read returned, without certifying that its meaning answers the question. The finite controls include a repeated token at the wrong address and a later successful read following an unresolved one. Both still retry. [Native rule and controls](../../../../labs/question-causal-state/unresolved-retry/README.md)

## Where the first wrong token moved on the fresh pairs

| Wording and intent, correct post-period state | Blanket retry | Selective retry |
|---|---|---|
| w0/w1 stop, 32 | Offset 2. Expected “ is”; emitted “ alone” or “ and”. | **All 32 exact through EOS.** |
| w0/w1 continue, 32 | Offset 2. Expected “ is”; emitted “ in” or “ and”. | All copied the job through its period. At offsets 9–13, expected “ You” (617); 28 emitted newline, two “ G”, and two “ What”. |
| w2/w3 stop, 32 | At the post-period boundary, expected EOS. | Same first wrong token and full reply in all 32. |
| w2/w3 continue, 32 | At that boundary, expected “ You”. | Same first wrong token and full reply in all 32. |

In each state, selective retry kept 64 first passes for w0/w1 and retried the 64 w2/w3 cases. The latter still failed form 123's offset-1 pointer and lacked a qualifying source witness. Both policies generated identical first passes and identical retry passes wherever both retried. No retained retry turned an inexact first pass into an exact reply on this fresh panel; on this panel alone, unconditional first-pass retention would tie the selective rule's exact count. The unresolved and mixed-miss controls additionally verify that the rule can and does preserve genuine retries. Exact stop/continue **pairs** remained 0/64. [Per-case disposition](evidence/disposition.json) · [First differing tokens and offsets](evidence/first-errors.json) · [Whole replies](evidence/selective-grades.json)

## The remaining continuation failure

With “home remains”, all 64 returned continuations first diverged at the copied period's next token. All 64 used the native suffix ladder. With the original promoted forms and no supplied state, 32/64 instead emitted the correct opening “ You live in”. For **all 32**, form 123's `Next` entry then copied “ hurt” (896) from the **earlier assistant reply**, at the first token of the requested home value. For job “pewter stockade” and home “azure dovecote”, the supplied-home arm first failed at offset 10 with newline. The unsupplied arm made it to offset 13 before copying “ hurt”. This gives a direct next comparison: keep selective retry and the working opening, and compare its inherited cursor with entry at the current user's home fact. This result uses a supplied post-period state and source; autonomous intent selection and broad conversation performance remain open. [Continuation token, native entry and source attribution for each prompt](evidence/continuation.json)

All model executions and builds ran on Wick. All 46 native reader tests passed. The blanket replay matched the prior executable under all three states, and a clean build reproduced both fresh outputs byte for byte. A separate audit checked the input histories, event provenance, first-error offsets, whole replies, match across policies and exactness through EOS. [Independent FIT](FIT.md) · [Frozen writer and clean replay](evidence/writer-fresh.sha256) · [Reproduction and custody](REPLAY.md)
