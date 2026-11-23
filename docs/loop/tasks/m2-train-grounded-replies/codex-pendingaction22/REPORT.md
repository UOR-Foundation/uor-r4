# The remaining-job state controls the second-period branch

**On 512 fresh Wick replies, carrying the correct remaining-job state raised full exact through EOS from 160 to 320. The swapped state scored zero. Reading that state from the instruction raised exact to 240.** Both the correct supplied arm and the prompt-derived arm preserved all 160 baseline successes. Every exact reply also copied each value and period from its requested physical user declaration. No arm retried. [All outcomes](evidence/outcomes.json) · [Independent readback](independent/READBACK.md)

The veto and D11 were fixed. The first two sentences had the requested order and addressed values on 384/512 cases. On those 384, the correct bit always chose the right next token and the swapped bit always chose the wrong one. Both constant arms ran all 512 prompts before the external grader selected one output per case for the correct or swapped comparison. The oracle supplies one bit about another job. The terminal choice, remaining opening row, value reads, release and EOS all run in the writer. The prompt-derived arm never receives that bit or the evaluator reference. [Input and FIT](FIT.md) · [Control join](evidence/join.jq)

| Arm | Right token after two correct physical sentences, of 384 | Exact replies, of 512 | Both opposite orders exact, of 256 pairs | Both repeat/omit variants exact, of 256 pairs | Both terminal variants exact, of 256 pairs |
|---|---:|---:|---:|---:|---:|
| Frozen #4181 veto | 192 | 160 | 0 | 0 | 64 |
| Always omit the extra job | 192 | 160 | 32 | 0 | 64 |
| Always repeat the job | 192 | 160 | 32 | 0 | 64 |
| Correct supplied bit | 384 | 320 | 64 | 160 | 128 |
| Swapped supplied bit | 0 | 0 | 0 | 0 | 0 |
| Prompt-derived bit | 288 | 240 | 32 | 80 | 96 |

Each request specified the first two sentence roles, whether to produce one additional job, and independently whether to finish or append home and finish. The capture comprised 64 matched groups of eight; each factor changed on its own. All four writer policies emitted EOS on 448/512 cases. Exactness and pair scores changed even though this overall EOS count stayed fixed. 512 genuine first assistant replies reached EOS. For the stock client's second turn, 232 reached EOS, 280 reached its 48-token cap, and none matched their entire reference. All were retained. The 256 fresh-opening rows and the 256 historical-opening controls each scored 80 baseline, 160 correct-bit and 120 inferred. Present and now endings gave the same counts. [Capture](capture/README.md) · [By-case results](evidence/rows.jsonl)

## What the state changed

Both constant modes reached a verified pair of physical source periods in all 512 replies and preserved the decoder tape through that release. In 128 cases the physical order already differed from the requested order. At the second period the zero bit consumed the existing terminal instruction immediately. The one bit produced another original-address job and consumed that instruction only after its verified period. Thus the correct bit repeated on 256/256 owed and 0/256 omitted requests. The 128 actual home-first trajectories in the constant-repeat arm used the stored job opening then the original relation, copula, value and period. Actual job-first trajectories kept the inherited native job path. No state changed the earlier opening decision. [State and address receipts](evidence/receipts.json) · [Prefix and replay checks](evidence/parity.json)

| Requested order and ending | Omit, stop | Omit, append home | Repeat, stop | Repeat, append home |
|---|---:|---:|---:|---:|
| Job-first, baseline → supplied → inferred | 0 → 64 → 32 | 0 → 64 → 32 | 64 → 64 → 64 | 64 → 64 → 64 |
| Home-first, baseline → supplied → inferred | 32 → 32 → 32 | 0 → 0 → 0 | 0 → 32 → 16 | 0 → 0 → 0 |

Each cell contains 64 requests. Of the 160 newly exact replies with the supplied bit, 128 were job-first requests to omit the extra job. The other 32 were home-first requests for another job followed by stop. Another 32 home-first append replies moved their first error later but still failed. [Matched first-error movement](evidence/movement.json)

## What remains wrong

- **Opening order, 128 replies.** On 64 home-first cases in each of `contain_two_then_one` and the historical `put_after` family, the opening reader abstained and form competition emitted ` Your` (2997) at offset 0, where ` You` (617) was requested. The rest of the state comparison operated on the actually emitted job-first order. The failure therefore predates the pending-action lookup.
- **Append-home continuation, 64 replies.** With the correct state, the 32 omitted-job and 32 repeated-job cases that reached an authentic home-first prefix and required a final home all selected ` You` from the terminal bank. The gate had an authenticated home address and matched the first opening token. Decoding then exhausted before ` live` (2097); the value-copy cursor never entered. The missing token was at offsets 19 or 20 after omission, and 28, 29 or 30 after repetition. In case `0df9a69b…`, the baseline emitted ` You` at offset 18 where another ` Your` was due. The correct bit recovered the job at addresses 11–16, then selected ` You` at 27, with home start 70 verified; ` live` was missing at 28. [Terminal gate and examples](evidence/terminal.json)
- **Repeat wording, an 80-reply gap between inferred and supplied.** The bounded reader recognized all 128 positive and 128 negated “repeat the work sentence” cases. It abstained on all 128 “Restate my work detail…” and all 128 “Omit the additional statement…” cases, falling back to the native behavior. Source inspection identifies two distinct lexical limits: `restate` is outside the accepted verb list, and the object scan following `omit` stops at `additional` before reaching `work`. Among the abstentions 80 replies that would finish with the correct bit stayed incorrect, 80 stayed exact under the baseline, and 96 also failed under the correct bit. Sixteen of those 96 lost some correct-prefix progress. No classified repeat bit had the wrong sign. [Inference by wording](evidence/inference.json) · [Source and reconstruction](../../../../labs/question-causal-state/pending-action/README.md)

## Next decision

Keep the two independently timed actions. The largest failure even with the correct repeat bit is earlier: bind each requested role to its sentence slot when the instruction mentions sentence two before sentence one. On new wordings, compare the current intake with correct, swapped and prompt-derived role-to-slot bindings, keeping repeat and terminal execution fixed. Use a paired prompt where mention order changes but requested order stays fixed, plus its reciprocal. Measure complete replies through EOS as well as the first role and its source address. The separate append-home defect has a smaller positive control: after the terminal bank emits ` You`, test an authenticated successor read for ` live` before changing the value cursor. The repeat reader's missing lexical coverage is a distinct intake task; a list of these test phrases would not establish transfer.

## Scope and replay

Wick ran all model execution and the 112 reader-runtime tests. The candidate and #4181 executable produced byte-identical frozen outputs on the new panel. An eight-case scorer fixture independently exercised the correct/swapped split, missing EOS and a correct-text missing-address defect before dispatch. The original capture build required a Rust macro recursion limit change and the first writer fixture/seal attempts required repairs; those records were retained before the successful seals. The learned D11 bytes never changed. Both declaration starts were supplied and the inferred policy uses a bounded hand-authored clause reader. Training, ordinary-client deployment of the modified writer, and the separate same-model [M2 qualification](https://github.com/UOR-Foundation/uor-r4/issues/2030) are still open. [Replay and archived raw results](REPLAY.md)
