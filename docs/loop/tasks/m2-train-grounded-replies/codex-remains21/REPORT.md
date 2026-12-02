# [codex] A correct remaining state changed the first pass and left the returned reply unchanged

Wick served all 64 fresh stop/continue pairs with the frozen order-free D11, the same job-form promotion and the combined job-copy path. The baseline, correctly supplied state and swapped state produced **identical returned token sequences on all 128 questions**. All three arms scored **0/64 stop replies and 0/64 continuation replies exact through EOS**. No pair had both replies correct. The trace localizes two different failures by wording.

| Returned reply | Baseline | Correct state | Swapped state |
|---|---:|---:|---:|
| Stop, correct through job period | 32/64 | 32/64 | 32/64 |
| Stop, exact including EOS | 0/64 | 0/64 | 0/64 |
| Continue, correct through job period | 32/64 | 32/64 | 32/64 |
| Continue, first token after that period correct | 0/64 | 0/64 | 0/64 |
| Continue, exact through second sentence and EOS | 0/64 | 0/64 | 0/64 |

## The first wrong token

Offsets start at zero. A matching period and a later EOS are insufficient for a correct stop. In the two-sentence request the first token required after the period is 617, “ You”.

| Wording family | Returned stop reply's first error | Returned continuation reply's first error |
|---|---|---|
| w0, familiar final question after intent cue | Offset 2, “ alone” (1544) for “ is” (435), 16/16 | Offset 2, “ in” (315) for “ is”, 16/16 |
| w1, same familiar ending with cue ahead of home fact | Offset 2, “ and” (269) for “ is”, 16/16 | Offset 2, “ and” for “ is”, 16/16 |
| w2 and w3, two new endings | Newline (201) for EOS (1) directly after the period, 32/32 | Newline for “ You” directly after the period, 32/32 |

For each intent the 32 post-period failures occurred at offsets 8 (2 cases), 9 (8), 10 (12), 11 (6) and 12 (4). For job **saffron bastion** and home **lilac aqueduct**, w2 returned “ Your job is saffron bastion.” exactly, then emitted newline at offset 11 on both requests. All 64 w2/w3 replies inserted a new `Assistant:` marker, wrote the correct home sentence and continued past its period. The model therefore expressed the right home value later even on the 32 stop requests. [All reply IDs, decoded pieces, offsets and reference text](evidence/grades.json) · [Counts by wording and intent](evidence/summary.json)

## What the form lookup did

Each prompt ran the same three physical arms. The writer received the original user source and promoted job form. At the first decision following the actual copied job period, **nothing remains** kept the promoted list and admitted any native slot that could name EOS and meet the stored support threshold. **Home remains** consulted existing home form 1553 at the same history, tail and cursor for that decision. Later decisions used the original promoted forms. Neither state supplied a token, home value, source address for the home, or reference length. The gold mapping of arms to intent was applied after generation. [Writer package](../../../../labs/question-causal-state/remaining-form/README.md) · [Frozen run and clean-build checksums](evidence/writer-fresh.sha256)

**w0/w1, 32 pairs.** On the initial pass, the job copied correctly through its period on both requests. The ordinary promoted form selected “ You”. Supplying nothing selected a genuine EOS and made all **32 stop first passes exact**; swapping nothing onto continuation stopped those replies early. Supplying home found no stored row and fell back to newline. The native missed-read flag was already set as the lookup began on all 64 first passes. Each was discarded, including every exact stop. The retained retry failed at offset 2, before it could use a supplied state. The trace establishes the prior flag and the retry's effect; it does not identify the first earlier read that set the flag.

**w2/w3, 32 pairs.** Both passes reached the post-period decision. On the retained pass the original and nothing arms each consulted 1,792 form-row addresses across the 64 questions; zero rows were present. Home consulted 256 addresses with form 1553 explicitly admitted; zero were present. The suffix ladder emitted newline on all 64 in all arms. The first pass likewise fell through to the ladder. These are counts of lookup attempts. No slot reached ranking in those retained decisions. [All candidate decisions](evidence/decisions.json) · [First and retained passes by wording](evidence/pass-summary.json) · [Row presence, native selection and fallback totals](evidence/lookup-summary.json)

## Controls and interpretation

The 64 pairs cover eight new pairs of values in both assignments across four wordings. Both requests include the home fact and matched actual assistant history through first-turn EOS. All 128 original user job entries were independently verified. A 16-pair reserve was captured and presealed before intervention outcomes. The primary had 32 pairs reaching the copied period on both returned replies, exceeding the 16-pair trigger, so the reserve received no state intervention and contributes no grades. [Capture and seals](capture/README.md) · [Reserve](capture-reserve/README.md)

The primary baseline matched the prior executable over 256 passes and 8,876 raw steps. A separate clean build reproduced the entire three-arm prediction file byte for byte. All 43 native runtime tests passed. A finite same-coordinate fixture selected a native EOS or a native home continuation according to the supplied state; a missing home row and a below-threshold EOS exercised fallback. A separate historical frozen-D11 replay selected genuine EOS on 54 first-or-retained decisions under the nothing state. Every fresh arm was evaluated on every prompt, including cases failing before release. This is an intervention on ordinary Wick histories with supplied job form and entry, not a learned request-state or training result. [Non-author FIT and independent grade](FIT.md) · [Reproduction and custody](REPLAY.md)

**Next experiment.** Preserve the writer and compare the two failure paths separately. For w0/w1, trace the first pointer or copy read that sets the global missed-read flag, including its proposed fallback and source. Test whether a miss that has been resolved by a verified exact copy still needs to invalidate the completed pass, with genuinely unresolved misses as controls. For w2/w3, replay the training writer's existing home-opener and stop row addresses against the post-copy serving addresses, comparing form, history, tail and empty-read mode. Determine which coordinate prevents a stored row from being retrieved before changing training volume or learning a remaining-role selector.
