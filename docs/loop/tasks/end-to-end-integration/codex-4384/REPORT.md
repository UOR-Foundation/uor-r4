# Frozen native ranking of two human answer starts against the full source field

## What did not work

[codex] The preceding native source-read fit solved zero of 371 strict full-field question pairs under all three heads. Aligned changed 197 of 287 individual winners relative to frozen. That total could not distinguish question-conditioned choice between the two valid addresses from competition with unrelated sites. [Earlier result](../codex-4383/REPORT.md)

[codex] **The strict two-site gate failed.** Aligned scored 14/371 against 12/371 exchanged and 19/371 frozen. The full field yielded 0/371 both-own pairs in each arm. On every pair that did switch correctly in the two-site comparison, both prompts lost globally to a strictly closer third occurrence. The frozen control's advantage on the two-site test remains after removing the full-field competition.

## What changed

[codex] The diagnostic exposes the native distance to every eligible occurrence at the final query, preserves original coordinates and the later-occurrence tie rule, and joins the answer annotations after the selections are recorded. The three heads, V3 weights and ordinary prompt states are frozen.

## Measurements

[codex] Rejoining the previous 984 physical update records identifies what the strongest-wrong update actually contrasted. On aligned, 8/492 updates used the partner's answer start as the strongest wrong source, 420 used another passage address and 64 used a non-passage user address. All eight direct contrasts were accepted and covered five of the 123 matched pairs. On exchanged labels, the opposite valid answer supplied the strongest rival 7/492 times, also on five pairs. These are per-update ordinals from changing head states. They supply no final two-site rank outcome by themselves. [Rival counts](evidence/credit.json)

[codex] Physical replay ranked 37,624 original occurrences per arm (112,872 distances) across 287 previously studied positive TRAIN questions, 86 passages and 18 components. The 371 pairs reuse questions, giving 742 pair-sides. Pair counts and their percentage-point differences are descriptive.

| Measurement | Aligned | Exchanged | Frozen |
|---|---:|---:|---:|
| Strict both own / both partner | 14 / 16 | 12 / 17 | 19 / 17 |
| Static at first / second start | 175 / 166 | 177 / 165 | 181 / 154 |
| Pair with one / two tied sides | 0 / 0 | 0 / 0 | 0 / 0 |
| Full field both own / one own / neither own | 0 / 9 / 362 | 0 / 8 / 363 | 0 / 4 / 367 |
| Full field both partner | 0 | 0 | 0 |
| Full-field winner changes / stays fixed | 181 / 190 | 175 / 196 | 181 / 190 |
| Pair-side full-field median own / partner rank | 59 / 61 | 60 / 61 | 75 / 73 |
| Unique-question full-field median own rank | 58 | 59 | 73 |
| Unique-question correct global source | 4/287 | 3/287 | 1/287 |
| Zero / one / two third-site wins conditional on strict both-own | 0 / 0 / 14 | 0 / 0 / 12 | 0 / 0 / 19 |
| Winning third sites in passage / question on those pairs | 27 / 1 | 22 / 2 | 29 / 9 |

[codex] Strict and native two-site outcomes agree, and strict and native median ranks coincide. There were zero top-distance ties in all three arms. Frozen had one tied group of two lower-ranked occurrences. Across all 742 sides, the strongest third candidate was in the passage versus the question on 672/70 aligned, 669/73 exchanged and 628/114 frozen. The strongest third candidate fell before, between or after the two labeled starts on 236/220/286 aligned, 232/221/289 exchanged and 189/222/331 frozen. The eventual global winner was a third passage/question site on 660/65 aligned, 662/64 exchanged and 619/113 frozen. [Sealed aggregate](evidence/ranks.json)

[codex] Relative to exchanged, aligned recovered 6 strict pairs, lost 4 and retained 8, a net gain of 2 (+0.54 percentage points). Relative to frozen, it recovered 12, lost 17 and retained 2, a net loss of 5 (−1.35 points). Aligned won six pairs both controls missed and lost one pair both controls won. The two controls shared three wins. Example matched pair `3a61904b1d613783ad452b13b2a17b413d8a441ae846dd812c24218ebc7d0838` has starts at original indices 29 and 39. Aligned preferred its own start twice, at full-field ranks 57 and 58, while native global winners were third passage sites 4 and 48. Both controls preferred site 39 for both prompts.

| TRAIN stratum | Pairs | Strict both-own aligned / exchanged / frozen |
|---|---:|---:|
| Matched fitting schedule | 123 | 8 / 7 / 8 |
| Outside the matched schedule | 248 | 6 / 5 / 11 |
| Both questions scheduled, including the matching | 270 | 13 / 10 / 14 |
| Exactly one unscheduled question | 101 | 1 / 2 / 5 |
| Both questions unscheduled | 0 | 0 / 0 / 0 |
| Same opening token ID, distinct original starts | 9 | 0 / 0 / 0 |

[codex] On the 246 scheduled unique questions, the full-field winner was correct on 4/3/1 aligned/exchanged/frozen. All arms scored 0/41 on unscheduled unique questions. These questions reuse fit passages. Full-field both-own stayed at zero in every stratum. The same-opening subset includes four matched pairs and three pairs with an unscheduled question. The seven-component reserve stayed sealed.

## Decision under the preregistration

[codex] Aligned improves median absolute own rank versus frozen, but it fails the preregistered strict two-site gain because the frozen head switches correctly more often. The 14 aligned two-site wins establish that third-site competition can hide some switches. The balance of strict wins, strict reversals and static preferences makes question-conditioned separation the next diagnostic. Trace how the final query/key projection changes on paired questions and whether native credit directed at the alternative valid answer improves that distinction under controls. The old update trace motivates this test because only 8/492 aligned updates directly contrasted the alternative valid answer. It does not establish causation or support supervised filtering at serving time.

## Checks run at the head

[codex] Recomputed the previous packet's full member list on Wick before interpreting its fit log. Joined each logged target to its own or exchanged original position and ID, rejected an inserted zero rival ordinal, and distinguished strongest wrong address from absolute position and token identity.

[codex] The RTX 4090 (sm89, driver 580.95.05) finite replay exercised 18 planted windows with 90 exact candidate distances, 15 original-position checks and three distinct gate windows. All 112,872 physical distances and derived ranks agreed with portable, and all 861 winners matched the earlier full-field picks. The measured aligned/exchanged/frozen phases took 1.89/1.86/1.82 seconds wall time (5.57 seconds total at roughly 20,300 candidate distances per second including reader overhead). The rental rate was USD 0.869/hour. The provider's actual charge and device energy are unverified. This was a read-only diagnostic with no decode or update.

[codex] The returned Wick packet passed all 31 member hashes before close. The Wick summary is byte-identical to the checked-in aggregate (SHA-256 `edc15c8728ec9304b6ee5f8ed3c1f64f892f585cd068eb99c7d54f151b561a51`). The joined per-pair tape SHA-256 is `c00a5d7bd97951ce626047d19f18c2e5ed17c0ca7c12636f05418257ad5a870e` and the ranked occurrence tape SHA-256 is `58ad0d2df35fc45e0885ac510bfd7b639409d80882d2e178c862b821ba7fce5a`. Private-store readback and fresh-main regrade are separate delivery checks. [Run contract](GO.json)

## Skills used

[codex] The native-space-cycle contract binds the saved integer carries and gate words to identical physical and portable read decisions. [Native-space contract](../../../../../.agents/skills/native-space-cycle/SKILL.md)

## Still open

[codex] Ordinary free generation still requires a qualified learned source, span extent, release, and word prediction. A forced two-site comparison uses annotation information unavailable at serving time.

[codex] PR 23 adds a separate UORBFY04 research path. Its D512/L10 model stores learned integer weights in 20,395,588 bytes and measured 1,163 greedy decode tokens/s on the M1 research benchmark. The two V4 configurations reported 0/128 on E3 and 0/100 on E4. V4's product-key memory selects learned table values; it carries no original user occurrence address. The ordinary client selects P4, integer stack or opt-in V3, and the browser loader accepts UORLUT01. A V4 deployment needs an ordinary role/prefix adapter and parity for candidate, final marker, all recurrent layers and seven shift-history rows. Equal D512 width alone cannot justify loading the V3 read weights into V4. The direct product test is a saved model that changes the selected original address and generates a useful response through the ordinary client. [V4 run](../antigravity-7/REPORT.md) · [V4 model and session](../../../../../crates/uor-r4-native-vector/src/butterfly_rotor_v4.rs) · [Ordinary client](../../../../../crates/uor-r4-integer/src/bin/uor-chat-entry.rs) · [Browser loader](../../../../../crates/uor-r4-integer/src/wasm_serve.rs)

## Plain summary

[codex] Changing the question selected both correct starts in 14 of 371 pairs when the comparison was restricted to the two labeled starts. The original frozen head did so 19 times. When every original occurrence was eligible, every arm failed all 371 pairs.

[codex] The rental ledger recorded 95 seconds at $0.869/hour, equivalent to $0.02293 before provider adjustments. The 36-file private archive was downloaded at an immutable revision and independently regraded against the pinned 4383 input. All pair records, the summary and the credit counts reproduced byte for byte. [Restore and regrade](RESTORE.md)
