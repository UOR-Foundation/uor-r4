# Can the geometric reader tell when to take over and which fact to say next?

## What did not work, first

Learned admission restored all 16 historical parent replies and prevented 72/256 unwanted fresh takeovers. It kept executing the multisentence instruction in every quoted and negated case. It did not change a single fresh positive answer, first wrong token or source address. Complete opposite-ending and opposite-role pairs stayed at 4/128 each. No student qualified for promotion. [Independent raw output](readback/RESULT.md)

The phase-specific instruction reader failed before fresh exposure. It made no strict switch on 256 matched TRAIN pairs in which only the requested first role changed. Whole-instruction geometry switched correctly on 16 pairs. In 232 pairs the phase reader's two opening distances were identical across the opposite requests. The third-period comparison also regressed, from 76 to eight pairs with both endings strictly correct. [Fold measurements and two token-level traces](diagnosis/FINDINGS.md)

## What changed

The signed 376-row action reader, its original fact and period addresses, persistent cursor, token writer, tokenizer and stock fallback stayed fixed. An optional integer admission bank learned when to return control to the parent before emitting a token. Separate candidate geometries read the requested first copy and the remaining action at actual release. Each used Cl(0,6) token coordinates, integer L1 distance and observed TRAIN medoids. The whole and phase comparators shared the same physically witnessed training support. Scoring excluded each of eight wording families from all supervised decisions, including window width. The fitter saw 1,024 conversations and 184 distinct instruction tapes, including 96 distinct eligible tapes. [Decision rules](../../../../harness/prep/m2-train-grounded-replies-codex-4267.md) · [Learner and native replay](learner/README.md)

## Measurements

The 512 eligible TRAIN rows crossed both requested roles, declaration orders, eight fact pairs, eight wording families and both answer lengths. A separate 512 ineligible rows included bare facts, one-role questions, quoted instructions and negated instructions. The original-key teacher authenticated all three original period releases in 448/512. In the other 64, a second “job is” in the user's directive made the frozen job declaration ambiguous. The same duplication affected 32 ineligible requests. All stayed enrolled. [Source census](evidence/source-ambiguity.json)

| Out-of-family TRAIN decision | Whole instruction | Phase-specific |
| --- | ---: | ---: |
| Strict requested first role, out of 512 | 209 | 204 |
| Strict remaining action, out of 512 including 64 unavailable | 284 | 200 |
| Both sides strict on requested role, out of 256 pairs | 16 | 0 |
| Both sides strict on requested ending, out of 256 pairs | 76 | 8 |
| Correctly selected release after three actual authenticated copies | 108 | 96 |
| Exact returned device stream through EOS, out of 512 | 124 | 136 |

In the *reading* job-first example, the phase reader emitted token 617 (“ You”) at offset 0 where 2997 (“ Your”) was due. It then emitted the shared value token 1728 from home address 51. The requested job begins at 37. In the *leaves* fourth-sentence example, the same reader correctly copied job 37–43, home 52–57 and job 37–43, then emitted EOS (1) at offset 29 where 617 should open home. Forty phase-exact streams had no selected release and followed the saved route at that point. The independent first-role and release checks therefore matter even when the visible reply happens to be exact. [Physical trajectories](diagnosis/FINDINGS.md)

Admission passed the registered gate with 328/512 strict TAKE and 264/512 strict DEFER, but both answers were strict on just 24/256 paired admission reversals. This released only the admission switch on the original routing. The signed model, the original joint and two equal-byte wrappers served independently. Each wrapper is 120,791,830 bytes, including a 35,968-byte learned reader. Admission-off and admission-on differ in the mode flag inside the same learned banks. Adding those banks costs 1,340 bytes over the original joint. Wick's fit and all family replays took 9.78 seconds wall time on its RTX 4090, with 1,832,780 KiB peak host RSS. [TRAIN counts and artifact identities](evidence/train-gates.json) · [Exposure decision](DISPATCH.md)

### Fresh ordinary conversations

Four new wording families supplied 48 distinct eligible instruction tapes across 256 eligible conversations. The 256 ineligible conversations each contained two original facts. The four arms used the same 512 literal scripts and 32 historical controls, including 16 previous passing replies. Plain clients generated their own first assistant reply before the second turn. The stored parent was run independently on each script.

| Measured ordinary outcome | Signed parent | Original joint | Padded joint, admission off | Padded joint, admission on |
| --- | ---: | ---: | ---: | ---: |
| Exact eligible replies through EOS / 256 | 0 | 72 | 72 | 72 |
| Both endings exact / 128 matched pairs | 0 | 4 | 4 | 4 |
| Both requested orders exact / 128 matched pairs | 0 | 4 | 4 | 4 |
| Four original copies through EOS / 128 fourth requests | 0 | 36 | 36 | 36 |
| Grounded reader took over an ineligible turn / 256 | 0 | 256 | 256 | 184 |
| Eligible exact reply plus faithful deferral on its opposite / 128 | 0 | 0 | 0 | 0 |
| Reproduced earlier passing replies / 16 | 16 | 0 | 0 | 16 |
| Exact on the separate historical stop controls / 16 | 0 | 0 | 0 | 0 |

Of the 72 signed-parent returns on ineligible fresh turns, 56 were explicit DEFER votes and 16 were ties with zero learned emissions. Bare facts accounted for 48/64 and one-role questions for 24/64. The reader still took over on all 64 quotations and all 64 negations. In each matched qualifier pair both members chose TAKE. The deployed one-token prototypes coincided with token 265 (“ the”) for TAKE and token 960 (“ now”) for DEFER. Every qualifier pair contained “ the” on both sides, giving TAKE distance zero. An independent read of the D11 bytes and the 4,096-token codebook reproduced the returned votes. Its initial diagnostic had used an excluded-family bank with 448 votes. The corrected read used the two deployed 512-vote prototypes and verified their TRAIN origins. [Bank identity and ordinary example](readback/RESULT.md)

The 72 correct eligible replies remained exact through EOS before and after retry. Both padded arms took zero retries and executed 9,405 answer steps on those 256 requests. All 184 misses kept the same first wrong token. At zero-based offset 0, 72 job-first requests emitted “ You” (617) for “ Your” (2997), and 68 home-first requests made the reverse mistake. Those same 140 cases sourced the shared first value ID from the wrong original address. The other 44 reached offsets 25–36. Twenty emitted EOS early and 24 continued when EOS was required. On the 16 historical retention cases, switching admission on restored four previously unreachable second turns and twelve wrong replies. All 16 now matched the signed parent, with 12 parent retries and zero learned emissions across their 32 turns. [First-error counts and cost](evidence/ordinary-arms.json)

## Checks run at the head

On the finished TRAIN folds, a separate GPU reduction reproduced all 1,024 unrestricted two-class distance vectors. It then held the medoids and widths fixed and admitted only windows intersecting the words changed between two instructions. On 224 fully matched ending pairs, strict correct pairs moved from 8 to 64. An equal-count sample from shared text scored zero. All 56 recoveries were prior ties on one side of the pair, and all 32 reversed pairs in the leaves family stayed reversed. Opening order remained at 0/208 under each of the three restrictions. The changed interval was computed using both prompts, so this readback diagnoses where the saved geometry contains evidence. A single ordinary conversation still needs its own locator. [Paired interval reduction](diagnosis/ranges/RESULT.md)

Before fitting, an independent reviewer tested source/authentication corruption, wrong-role exact-looking replies, genuine assistant histories, actual EOS accounting, and an exhausted first turn followed by an unreachable second turn. The original input validator rejected a correct labelled fact when the reader saw “job is” twice. The repaired validator checks the literal declaration and both physical origins independently, and the unchanged reader must still find them. The finite case on Wick selected token 6 at address 7, rejected the forged token at 2, and exercised same-role and different-role ties. Seven action checks, three carrier checks and the separate origin test passed. The signed-parent executable and common executable also agreed byte for byte on all 16 historical passing conversations. [Independent FIT](audit/FIT.md) · [Origin repair](audit/FIT-origin.md) · [Stock client comparison](evidence/stock-client-check.json)

The ordinary campaign completed in 1,036.41 seconds on Wick. The cold 512-script capture, including plain, traced and four repeated executions, took 220.89 seconds for stock, 240.54 for the original joint, 241.82 for padded admission-off and 245.76 for admission-on. These single ordered runs measure cold-client campaign cost. The device replay took 9.62 seconds and reproduced 37,203 learned steps across all 2,172 reached turns from 1,088 policy conversations, with four genuinely unreached turns. For the 1,172 fallbacks it verified zero learned emissions and used the signed parent's ordinary output as history. After removing only the differing artifact IDs and added routing diagnostics, the full ordinary traces of original and padded-off agreed on every one of the 544 scripts. An independent grader agreed on all 2,176 arm-case rows. No rented GPU was used. [Replay receipt](evidence/ordinary-device.json) · [Reproduction and restore](RESTORE.md)

## Skills used

The native-space-cycle skill guided exact coordinate, policy, cursor and emitted-token replay. The UOR research architect skill guided the matched opposite decisions, prospective thresholds, source-rival controls and separation of the forced TRAIN witness from ordinary service.

## Still open

The M2 milestone requires the same native student to reach its registered 512-conversation completion and 128-pair grounded-response bars. This bounded grammar uses two explicit user facts, six possible opening token IDs, a greeting-led history, and narrow answer lengths. The signed parent supplies the completion when admission defers. Open-ended prose, reasoning, coding, general fact acquisition and end-to-end deployment efficiency require their own measurements. [Milestone criteria](../../../../roadmap/items/m2-train-grounded-replies.md)

## Plain summary

The model learned enough about which requests to decline to preserve earlier working replies. It still treats an instruction and its quotation alike. On fresh eligible text every copy and error followed the previous joint. Keep the source writer and the signed parent as controls. The next TRAIN test should bind a command or quotation to its action and first-mentioned role using ordered token-window pairs. Compare a matched permutation of those same windows and require both sides of quotation/negation and role reversals to flip. For ending selection, a single-prompt geometric clause locator can now be tested against the measured edited-interval upper control. Use new wording for any subsequent ordinary measurement.
