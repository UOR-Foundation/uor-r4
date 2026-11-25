# Which parts of an instruction select a grounded reply?

## What did not work, first

The two-window opening reader failed every two-sided quoted and negated admission comparison on four fresh wording families. Preserving the order of the two windows also reduced complete grounded replies. The full ending fit chose the *same* native width-three vector for stop and continue within each physical role. Both class distances therefore coincide on every possible search region under the frozen fit. This is an identified failure of this trained classifier. It leaves the merit of other ending features open. [Learned points and score distributions](diagnosis/README.md)

## What changed

One signed 376-row source/action writer and one tokenizer served all comparisons. CUDA fitted the native integer banks on 1,024 TRAIN conversations, excluding whole families for transfer diagnostics. The seven new D11s carry identical model words apart from two arm selectors; each is 120,792,394 bytes. Canonical permutation preserves the geometric windows, learned points and candidate count and adds comparisons to order their endpoints. All fresh prompts were generated after the models were sealed. The ordinary client generated the first assistant turn itself and received the next user text through protocol 2. Each arm used the same 48-token cap. [Artifact identities and enrollment](evidence/identities.json) · [Preregistration](../../../../harness/prep/m2-train-grounded-replies-codex-4269.md) · [Dispatch record](DISPATCH.md)

## Measurements

The 512 fresh prompts include 256 grounded commands and 256 expected deferrals. The admission contrasts pair 64 quoted and 64 negated requests with affirmative twins of equal token multiset. Each of the 128 role pairs or ending pairs requires both directions to be correct. Eight different fact pairs and both fact orders are crossed inside each of four fresh wording families. Numbers below describe those families. A signed deferral is a reply that matches the fixed parent's visible result. A strict first-role flip also requires copy from the original physical fact on both members. [Independent grading and raw examples](readback/RESULT.md)

| Entry reader with all ending starts | Valid commands exact through EOS, original copy / 256 | Negatives returned to signed parent / 256 | Strict quote / negation flips, 64 each | Correct role pairs at rank / in served reply, 128 | Retained earlier successes / 16 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Previous signed admission and native routing | 64 | 32 | 0 / 0 | — / 28 | 16 |
| Ordered windows | 48 | 104 | 0 / 0 | 0 / 8 | 3 |
| Canonically permuted windows | 68 | 80 | 0 / 0 | 20 / 20 | 3 |

Among quoted negatives, ordered windows still took over on 56/64. The other eight were ties. All 64 negated negatives triggered takeover. Permutation took over on all 64 quoted and all 64 negated negatives. The signed deferral gain came largely from bare facts and single-role questions. The independent role score and actual first copy can differ because ties retain the original instruction key, and a deferred request reaches the signed parent.

Requiring both role-reversal replies to be complete through EOS gave 0/128 for previous and 4/128 each for ordered and permuted. Both replies in an ending-reversal pair were exact on 0/128 pairs in every arm. The stock writer alone returned 0/256 exact grounded commands. All nine arms scored 0/16 on the additional historical stops. [All nine captures, retries and costs](evidence/ordinary.json)

The ordered reader's eight served role reversals all came from catalogue wording. Permutation lost those eight and recovered 12 noticeboard and eight placard pairs. Neither reader grounded both first roles on a rehearsal pair. Of the net 20 additional exact replies under permutation, 16 came from placard (0 to 16 of 64). Noticeboard and rehearsal gained four apiece, and catalogue lost four. [Counts by wording and paired source](evidence/wording-families.json)

## Where the first error moved

Switching ordered → permuted on the same 256 positive prompts moved the first visible error later on 72, earlier on 32 and kept its position/error unchanged on 152. The 72 include 36 answers that became exact through EOS; the 32 include 16 that lost exactness. The previous signed reader already had 64 exact replies. Relative to it the permuted reader gained 52 exact answers and lost 48, for a net four. The 13 lost historical successes are a separate regression. The row-level file gives zero-based output offset, expected and emitted IDs, and the first copied token with a correct ID at a wrong physical address. For negative commands the comparison stream is the signed parent. [Paired first errors](evidence/first-wrong.tsv)

| First visible error on each grounded command | Previous | Ordered | Permuted |
| --- | ---: | ---: | ---: |
| Wrong first token, offset 0 | 100 | 132 | 108 |
| Emitted EOS when the next sentence was requested | 32 | 52 | 70 |
| Started another sentence when EOS was requested | 52 | 4 | 4 |
| Another token error after offset 0 | 8 | 20 | 6 |
| Exact through EOS | 64 | 48 | 68 |

- In the noticeboard pair, “Start the replacement with my work” requires “ Your” (2997). Ordered emitted “ You” (617) at offset 0. At offset 3 its visible “ clear” (2723) came from the home at address 50 instead of the job at 37. Permutation recovered the job and all three original-source periods. Its first visible error moved to offset 25, where it emitted “ You” rather than EOS (1). The dwelling twin was exact through EOS in both arms.
- In the catalogue pair, “Place my trade in the initial sentence” with a total of three had been exact under ordered. Permutation moved the first error to offset 0 (expected 2997, emitted 617). At offset 3 both addresses held “ young” (2132); permutation read home address 50 in place of job address 37.
- On a four-sentence catalogue request with the right opening, the ordered reader copied job, home and job. It then emitted EOS at offset 25 where the fourth sentence required “ You” (617). The three-sentence twin emitted EOS at that position as requested. The ending classifier abstained on both. [Raw transcript evidence](readback/RESULT.md)

## What the ending window can see

All four full-fit medoids point to the pieces ` s` (262), `ent` (380), `ence` (1691). The evidence on all 128 ending pairs is a tie on all starts, the final eight and the first eight. An independent post-run comparison of the actual masked width-three features found that the ending intervention changed the set of available windows on 128/128 pairs across the full instruction, 96/128 in the right edge and 0/128 in the left edge. Every right-edge miss was in the noticeboard family. Thus 96 right-edge pairs provided some potential discriminating information even though the trained read returned no class. The paired post-run analysis has access to both prompts; each served reader had access to one. [Window diagnosis](diagnosis/README.md)

On fresh ordinary conversations, both members reached the ending lookup in 128/128 pairs for native entry, 96/128 for ordered and 104/128 for permuted. Both members reached it after the three original fact periods in 60, 48 and 52 pairs respectively. All matched zero opposite endings. In a common witness, the third period came from tape address 55 on both prompts. Native continued on both. Ordered and permuted stopped on both. Switching the locator between all starts and the left or right edge changed zero returned payloads or writer steps across all 544 conversations for each entry family tested (native and ordered). The hashes cover both generated turns, stop reason and all source/cursor/retry steps. [Trace comparison](stream-compare-wick.sh) · [Reached-pair grading](readback/RESULT.md)

## Checks run at the head

The Wick build passed all 11 focused role/action tests and all three saved question-reader tests. Both the serving library feature check and the reduced serving feature check completed. Independent grading fixtures reject a wrong selected release rescued by fallback, or a correct action for the wrong physical source group. The 1,024 original TRAIN frames were reprojected on the clean GPU path, both fits were repeated and every D11 was repacked. All seven reproduced the previously frozen bytes. CUDA and the native Rust reader agreed on 49,152 out-of-family pair score words on TRAIN and 24,576 label-masked score words on held, including distances, selected labels, support and offsets. Three ending regions agreed for every TRAIN and every masked held row. [Build and machine-code checks](bridge/BUILD-AND-CHECK.md)

Integration review removed an unused public range selector and added a test that rejects trailing bytes in the window policy. The revised Wick build passed all 12 focused role/action tests. Its executable and machine-code section differed from the measured executable. Replaying all 4,352 original traced invocations for the seven experimental arms and the previous baseline reproduced every byte of stdout and stderr and every exit status. A separate pair replay also matched in plain and traced mode. [Rebuilt client results by arm](evidence/rebuilt-client.json)

The measured integer pair and ending fits took 0.26 and 0.14 seconds on the Wick RTX 4090 after frame projection. The cold CLI capture for the 512 fresh prompts took 299.54 seconds for previous, 293.04 for ordered and 304.34 for permuted, with the plain and traced captures sharing the host with other work. The plain processes peaked at about 897 MiB RSS. Across the 256 valid commands, previous, ordered and permuted used 0, 40 and 24 retries and returned 8,300, 7,328 and 7,168 token steps. Their exact totals were the same before and after retry. Candidate count and model size are controlled. These concurrent cold process measurements cannot rank inference throughput. [Per-arm costs](evidence/ordinary.json)

While Wick's 4090 was occupied by another training job, a separately reviewed Vast RTX 4090 replayed the same seven experimental D11s and exact Wick captures using the pinned SM89 executable with PTX JIT disabled. Across 21 arm/cohort runs and 3,808 two-turn scripts, CUDA reproduced all 93,552 learned steps on 7,608 reached turns, including candidate selection, token IDs and original source/cursor positions. Eight second turns were unissued after unterminated first replies. On 4,492 fallback turns CUDA verified zero learned writer steps. The signed parent's visible reply and retry came from ordinary serving. The downloaded 16,384,506-byte result archive passed every member hash on Wick ZFS before teardown. The pod ledger records 251 seconds at $0.869 per hour (about $0.061 compute). The actual compressed input relay was 66,881,770 bytes, above its 35 MB planning estimate. The 1,343,968-byte compatibility binary went first, and charged bandwidth was quoted at $0.03255/GB in each direction. [Supplemental parity by arm and exact capture](evidence/supplemental-device.json)

At the time the comparison archive was sealed, the additional full trajectory replay on Wick's physical 4090 was queued behind another training job, with 0/21 cohorts complete. The fit, finite controls, masked score comparisons, and ordinary serving had finished on Wick. The full 21-cohort GPU result above came from the rented device. The immutable comparison archive and any later Wick device receipt have separate manifests. [Archive and restoration](RESTORE.md)

## Skills used

The native-space cycle supplied the integer-state and train/serve replay checks. The UOR research architect skill supplied the original-source, project-goal and artifact checks. The scope and exposure decisions are recorded in the ORDER and the two independent FIT reviews.

## Still open

Keep the signed writer and previous default. Fit the two class points jointly on matched TRAIN pairs. For a stop/continue pair, compute the wrong-class distance minus the requested-class distance on each prompt, and take the smaller of those two integer margins. A pair passes only when this minimum is positive. A prototype shared by the two classes scores zero on every pair. Apply the same objective separately to admission and first role. Require two-sided flips on whole wording families excluded from training and retain all 16 historical successes before another ordinary exposure. The fixed right edge has identical inputs on all 32 noticeboard pairs, so test a movable single-prompt locator with a neutral clause independently placed after the request. This is a proposed fit for the next experiment. The present result leaves M2 open.

## Plain summary

A better first word can still copy the wrong fact or end the reply a sentence early. In this experiment, physically correct copies exposed which instruction decision remained unresolved. The surviving research question is how to train a geometric read that distinguishes the action the user asks for from the same words appearing elsewhere in the turn.
