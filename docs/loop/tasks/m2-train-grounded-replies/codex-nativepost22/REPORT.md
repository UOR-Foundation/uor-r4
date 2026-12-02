# Native post-period selection on fresh present/now conversations

Codex, M2 #2030. The native post-period lookup gave the same first token to the stop and continue member of every one of 128 matched pairs. It returned **24/256** exact replies through EOS, all stops. Correct supplied states returned **256/256** and crossed states **0/256**. The frozen direct handoff, both retry evidence checks and the physical prefix up to the repeated-job source period held on every row. No arm retried a reply.

| Post-period policy | Correct token at boundary | Replies retried | First exact through EOS | Returned exact through EOS | Reached EOS / hit cap |
| --- | ---: | ---: | ---: | ---: | ---: |
| Native neutral lookup, inherited form promotion | 112/256 | 0 | 24/256 | 24/256 | 96 / 160 |
| Ordinary user-derived forms only at the lookup | 112/256 | 0 | 24/256 | 24/256 | 96 / 160 |
| Correct supplied state and populated rows | 256/256 | 0 | 256/256 | 256/256 | 256 / 0 |
| Swapped supplied state and populated rows | 0/256 | 0 | 0/256 | 0/256 | 256 / 0 |

Each ending yielded the same split. Among the 64 stops for each ending, 12 had the correct native choice and completed exactly. Among the 64 continuations for each ending, 44 had the correct native choice and zero completed exactly. Only the correct supplied state completed both members of a pair, on all 128 pairs. Both fixed policies ran on all prompts before intent was joined for scoring. Their complete raw results were byte-identical to the #4169 writer in the same supplied states. [Population and first-error counts](evidence/outcomes.json) · [All matched rows](evidence/rows.jsonl)

## Where the wording distinction was lost

The physical short and long input slices differed within all 128 pairs, and the changed instruction intersected both slices on all 256 prompts. The final question was the same within a pair. No kept short token or class form matched any row. The long-turn opening-form reader returned the same six IDs on every prompt: 907, 178, 123, 67, 33 and 9. Frozen promotion prepended job form 1223. Removing that promotion only at the target changed all 256 effective lists and changed zero boundary tokens or returned sequences.

No answer-form row was present at the native query coordinates. All 256 choices came from the fallback ladder. For both members of each pair the packed history, active forms, tail and released cursor agreed. The full ladder window differed, but the probed order-2 key and winner agreed within every pair. Forty-eight replies read EOS (1) from a present ladder row. Of the 208 copies made when the ladder had no output row, 176 emitted the home opener ` You` (617) and 32 emitted the job opener ` Your` (2997). These choices varied across facts but never responded to the paired instruction change. [Wording-to-form readback](evidence/native-wording.json) · [Fallback rows and winners](evidence/native-lookup.json) · [Ordinary-form control](evidence/ordinary-lookup.json)

## First wrong tokens

Offsets below start at zero. The target boundary is the first token following release of the third sentence's job period. Every configuration shared the physical prefix through that period on every prompt.

| Native outcome | Replies | First wrong token |
| --- | ---: | --- |
| Stop completed correctly | 24 | None through EOS |
| Stop continued after period | 104 | Expected EOS. Emitted ` You` on 88, ` Your` on 16 |
| Continue missed the home opener | 40 | Expected ` You`. Emitted EOS on 24, ` Your` on 16 |
| Continue opened correctly and broke inside the home value | 8 | Four tokens after the boundary, emitted period (16) instead of token 3904 in “black museum” |
| Continue opened correctly and wrote past the fourth period | 80 | At expected EOS, emitted ` Your` (2997). Counts at boundary +7, +8, +9 and +10 were 16, 32, 24 and 8 |

All 88 native continuations that opened correctly obtained the token through fallback copy. The inherited fourth-home gate recorded `control_row_did_not_win` on all 88, so the dedicated fourth-home copy path did not enter. Eight failed inside the value and 80 wrote an additional job opener. A control using the populated home row at the same boundary engaged the existing path and completed all 128 continuations. This locates a second dependence on the winning row's provenance.

Giving the correct state eliminated every first error. Swapping it put every first error at the boundary, EOS versus ` You` in opposite directions. The absolute boundary offsets in the crossed control were 18, 20, 22, 23, 24, 25, 26, 28 and 29. The native first mistakes ranged from offset 18 through 38. [Paired traces](evidence/examples.json) · [Absolute first-error distributions](evidence/outcomes.json)

## Scope and interpretation

This is a fixed-artifact Wick serving diagnostic on 256 genuine two-turn conversations across eight new value pairs, both assignments, four instruction families and both question endings. Every first assistant turn reached EOS. The unaided stock second turn reached EOS on 190 rows and the 48-token cap on 66. All 256 rows were kept, independently replayed and graded. Stock scored 0/256 exact. The requested references were 19–39 tokens including EOS. A proposed value with a pinned-repository hit was replaced before any stock or candidate dispatch and its preflight was retained. [Stock capture](capture/README.md) · [Non-author FIT](FIT.md)

The controlled result depends on supplying completion state and populating readable answer rows for that lookup. The direct handoff and both source evidence checks discharge their original obligations even when later wording-driven behavior fails. The next bounded test would carry a native distinction from the changed instruction span to the post-period key, with the output rows kept equally available to stop and continue. Once the native route selects the home opener, the fourth-home entry needs its own check based on the provenance of that native selection. No training or ordinary client change was made. [Writer and physical traces](../../../../labs/question-causal-state/native-post-period/README.md) · [Restore](REPLAY.md)
