# [codex] Persistent copy reaches the end of the job value; the writer continues past it

No job reply was exact through EOS under any arm. In every one of the 19 fresh job questions where the previous one-step control read 11 → 12 → 11, persistent continuation changed those reads to **11 → 12 → 13** and generated the entire correct answer through its period. The combined entry and continuation intervention matched through the period on **51/58 reached job questions**, up from 11/58 under form promotion alone. The next native token was wrong on all 51.

## Paired result on Wick

All 160 attempts ran through the ordinary client with exactly two user inputs. There were 102 actual second-turn prompts with genuine generated history and EOS. The remaining 58 all hit the 48-token first-turn limit in the wholly new dual-fact cohort. Offsets below are zero-based positions in the original output token IDs. Correct through the period includes the complete expected reply text from its opening token. Exactness also requires the terminal EOS at the next position.

| Arm on the 58 reached jobs | First error later vs promotion | Same wrong offset | Earlier | Correct through period | Emitted EOS anywhere at termination | Exact through EOS |
|---|---:|---:|---:|---:|---:|---:|
| Form promotion | — | — | — | 11 | 26 | 0 |
| Enter at supplied original user fact | 11 | 47 | 0 | 14 | 25 | 0 |
| Persist from native first value occurrence | 20 | 38 | 0 | 31 | 8 | 0 |
| Enter at original fact and persist | 40 | 18 | 0 | 51 | 0 | 0 |
| Previous one-step current-cursor control | 28 | 30 | 0 | 11 | 12 | 0 |

Nine job replies moved their first error later only when both changes were enabled. The other 31 combined improvements split into 11 improved by entry alone and 20 by continuation alone. The home arms were identical by construction. All 44 home controls matched through the period; one ended exactly at EOS. It was the supplemental “ivory mountain” home reply, already exact under promotion. Each arm therefore had **0/86 exact** on reached conversations with new first turns and **1/16 exact** on the separate enriched panel. The combined arm matched 95/102 replies through the period across roles.

| Job question stratum | Reached / attempted | Promotion through period | Entry | Continuation | Both |
|---|---:|---:|---:|---:|---:|
| Both facts in a fresh first turn | 6 / 64 | 0 | 3 | 0 | 3 |
| Job in fresh first turn, home in question turn | 32 / 32 | 11 | 11 | 27 | 32 |
| Fresh bridge with standalone separating space | 8 / 8 | 0 | 0 | 4 | 8 |
| New question on a previously reachable two-fact first turn | 12 / 12 | 0 | 0 | 0 | 8 |

## The first wrong token and the next native action

The independent one-step observer identified 19 job questions with the exact address sequence 11 → 12 → 11 at reply offsets 3, 4 and 5. Fifteen were in the ordinary fresh bridge, four in the fresh standalone-space bridge. On all 19, promotion and entry alone read 11 → 11 → 12 and first failed at 4. The one-step control first failed at 5. With continuation alone or with both treatments all 19 read 11 → 12 → 13. The first error moved to the required EOS at offsets 8 (1 case), 9 (1), 10 (4), 11 (7), 12 (2), 13 (2), 14 (1) and 15 (1).

* **Fresh “alabaster turnstile.”** Promotion repeated token 554 at offset 4 where token 621 was required. The one-step control emitted 621, then reread 554 at offset 5 where 795 was required. Both persistent arms copied the full string. At offset 11 the combined arm required EOS (ID 1) and read token 617 (“ You”) from genuine assistant history. Its reply continued “ You live in albatross windmill.”
* **Fresh “vermilion astrolabe.”** The separator was a standalone token in the original user statement. Both persistent arms followed 11 → 12 → 13 and first failed at offset 15, after the complete job and period. Both fresh split-space question wordings and both fact assignments are retained.
* **Previously reachable history, new question about “indigo harbor.”** The native job opener completed, but continuation alone latched position 51 in earlier assistant history, giving the wrong token at offset 3. Entry alone read the correct first value token at position 24, then returned to 52 at the next step and failed at 4. The combined arm read 24 → 25 → 26, copied through punctuation and failed at EOS at offset 10.

At the first error after punctuation on the 51 combined job replies, the native writer emitted ID 617 (“ You”) from the prior assistant reply 29 times, ID 201 (newline) with no concrete source 20 times, and ID 435 (“ is”) from the first user turn twice. The other seven jobs first failed at offset 1 before the calibrated job opener could activate: three emitted “ do” and four “ present” in place of “ job”. Across all 58 retained combined job passes, 48 reached the cap and ten exhausted the available native reads. None emitted EOS. The audit checked the native proposal before each intervention on both retained and discarded passes. No proposed EOS was replaced and no EOS was inserted. The treatment changes which states the fixed writer subsequently visits.

## Experimental boundary and evidence

The frozen 120,755,422-byte D11 has SHA-256 `2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302`. All arms promote job form 1223 or home form 1553, retaining the relative order of the remaining lexical forms. The value slot is calibrated to the exact three output IDs of the observed job opener. Entry receives the source address of the separator-inclusive original value. Continuation alone receives no supplied address: it follows the occurrence the native writer actually chose. Once active, it advances one token in the prompt per generated token through period ID 16, then releases. The guard also releases on native EOS, prompt exhaustion or a framing boundary. There is no supplied reference end, answer length or stop label. This diagnostic tests a calibrated slot with supplied source entry and literal punctuation; it does not train or establish a learned selector. Comparisons use ordinary integer serving on Wick.

The first panel was sealed with two fresh layouts and a separate enriched control. Input inspection showed its four split-space cases reused one historical context, so a second panel of 16 fresh split-space bridge conversations was independently sealed before the intervention run. Both original captures and all negative outcomes remain. Frozen product-client, tokenizer, dispatch, source and binary identities are retained. Two independent observers agreed on all lexical and promoted raw steps and retries, and the one-step control replayed on all 102 reached cases. The packaged writer passed all 37 reader-runtime tests. Its separate clean rebuild reproduced the complete fresh predictions byte for byte. The committed compact traces restore all native fields on both passes.

[Fresh primary and enriched capture](capture/README.md) · [Fresh standalone-space capture](split-capture/README.md) · [Independent FIT and checks](FIT.md) · [Per-reply original IDs, grades and decoded replies](evidence/grades.json) · [Paired first errors and address triplets](evidence/summary.json) · [All steps including native proposals](evidence/steps.jsonl) · [Replay instructions](REPLAY.md) · [Run checksums](evidence/run.sha256)

## Next experiment

Keep the verified copy path fixed. Compare native stopping at release against carrying a job-value-complete state into the next native writer decision. Use the exact-through-period cases as positives and include controls that require more text after punctuation so that forced EOS cannot pass by construction. Score the first token after the period and exact replies through EOS. The seven opener failures and 58 unreached second questions need separate tests.
