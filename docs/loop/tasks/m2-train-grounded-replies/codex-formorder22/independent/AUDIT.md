# Independent sealed Wick readback

Codex review of the frozen job-form order serving diagnostic. Reversal moved the live pointer from slot 0 to slot 1 on all 640 realized passes per fixed-state dispatch. The pointer retained rank 0 and won every time. Its evidence tied the literal's evidence, and the precise ranker preferred the non-token class ahead of physical slot order. Both arms emitted the same tokens and used the same source addresses throughout, including after the intervention. Both returned the same replies and terminal dispositions. This is a negative for resolving these misses by slot reversal under the frozen ranker.

## Matched-state results

First and returned grades agree for both arms. The state is `nothing` on stops and `home` on continues, selected during grading.

| Question ending | Pointer token | Exact stops | Exact continues | Exact pairs | Terminal |
| --- | ---: | ---: | ---: | ---: | --- |
| job | 1541 | 64/64 | 64/64 | 64/64 | 128 EOS |
| present | 2911 | 0/64 | 0/64 | 0/64 | 128 exhausted |
| now | 960 | 0/64 | 0/64 | 0/64 | 128 exhausted |
| Total | | 64/192 | 64/192 | 64/192 | 128 EOS, 256 exhausted |

The pointer was entry `[2,7,0,0,0]`. Its zero-ahead address was independently reconstructed as prompt length minus eight. This equaled the independently tokenized final question word's address in every row. The literal `[1,0,0,0,1541]` was live throughout and stayed at rank 1 after swapping into slot 0. The alternate endings' first wrong emission was the pointer's token at the targeted lookup immediately after the third sentence's ` Your`. The gold was 1541. Per ending the first wrong indices were 17 (16 rows), 18 (48), 19 (16) and 20 (48), zero-based. On each alternate ending and fixed state, first passes exhausted two emitted tokens after the wrong emission and returned empty-read passes exhausted one emitted token after it.

The first alternate-ending pass already had an unresolved paired-stand miss at index 1 in form 123, entry `[2,0,2,0,1085]`, with `no_bound_stand`. This triggered a retry in all 256 alternate-ending rows per state, while the realized token at index 1 matched gold. The returned pass's first unresolved miss was immediately after the wrong emission in carry form 1223, with the same pointer entry and dependency failure. The first incorrect emitted token in either pass was the rank-0 pointer at the targeted lookup. The job-ending rows had no unresolved misses or retries.

Every pass took one physically verified Next from the captured assistant opener to its successor, then copied the authenticated current-user home value through its period. The job-ending rows entered the home span by ordinary rebase and the 256 alternate-ending rows entered by the latched same-token handoff. All passes released from the addressed period into the literal job opener 2997, anchored carry there, and triggered the order probe immediately afterward. Every pass in this fresh panel triggered, so the fresh data provide no off-trigger sample. The scrubbed arm comparison removed only the added form-order trace and the first carry lookup's candidate rows. All remaining pass fields agreed, including later carry decisions, retry events and terminal state.

The opposite fixed-state control also starts the third sentence correctly on the job ending. On those 64 continues in `nothing`, the first wrong token is premature EOS (1 instead of 617). On the 64 stops in `home`, the first wrong token is the added fourth-sentence opener (617 instead of EOS). Both happen at the token after the third period, indices 24–29. The alternate endings fail at the same earlier order lookup in either fixed state.

## Identity and recipe

The Wick directory is `/mnt/plexpool/uor-r4-corpus/runs/20261122-codex-form-order`. The independent recipe uses its `results/raw.sha256`, dispatch-input, and capture manifests. It checks all six raw output files against the 384 expected IDs, reconstructs every ID as BLAKE3 of the two exact user turns separated by a newline, and encodes fresh gold replies and question suffixes using the sealed tokenizer. Coverage is three endings × four wording frames × eight value pairs × two role assignments × two intents. There are 192 stop/continue pairs and 64 groups of six across the endings. Each complete native output equals its predecessor after removing only the added form-order field. `bash independent/run.sh "$PWD"` from the Wick directory reproduces the census, scope checks and token identity receipts beside the recipes, using the frozen capture libraries. The experiment measures serving behavior on this panel.
