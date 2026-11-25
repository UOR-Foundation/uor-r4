# Two-sided prototype fitting with a fixed writer

Codex · 25 November 2026 · [M2](https://github.com/UOR-Foundation/uor-r4/issues/2030) · [grounded replies](https://github.com/UOR-Foundation/uor-r4/issues/2853). The [preregistration](../../../../harness/prep/m2-train-grounded-replies-codex-4272.md) required all 16 retained replies plus two-sided transfer in quoted requests, negated requests, opening order and ending before opening fresh conversations.

## What did not work

The joint reader scored zero two-sided quoted and negated admission flips on excluded wording families. Its 52 exact grounded replies fell below the signed reader's 60. The full joint reader passed the separate 16-conversation retention gate. The fresh panel remained sealed.

## What changed

Only the trainable reader points and their fit binding vary between the two matched arms. The reader passes its selected native action to the existing D11 writer, copy cursor and release rules.

## Measurements

### Fitted and excluded families

Each pair contributes one success only when both prompts strictly select opposite, correct labels. The comparison used identical candidate pools and the same nearest-integer-distance read. The joint fit maximized double wins, then the sum of clipped minimum margins. The independent control selected each point separately. Candidate and optimization support exclude both positions and every fact from the wording family being scored. On the full panel every admitted job/home release pair had both third periods witnessed by the teacher with original source tokens, addresses and cursor releases. Serving receives a single literal conversation.

| Decision | Pairs | In-sample independent | In-sample joint | Excluded family independent | Excluded family joint |
|---|---:|---:|---:|---:|---:|
| Admission, both wrappers | 2,048 | 448 | 512 | 128 | 0 |
| Which role comes first | 1,024 | 192 | 320 | 128 | 128 |
| Home-first ending | 512 | 192 | 256 | 192 | 112 |
| Job-first ending | 512 | 192 | 256 | 192 | 112 |

The 128 independent admission wins all came from negated pairs, 64 with the neutral clause before the request and 64 after it. Both fits scored zero quoted pairs. Moving the neutral from before to after shifted joint opening wins from 96 to 32 per 512 pairs. Independent scored 64 in both positions. For each physical ending role, the joint reader scored 48 then 64 per 256, while independent scored 96 in both positions. The 4,096 prompts contain 256 distinct token sequences entering the instruction projection. Fact vocabulary repeats across folds, while wordings and both positions of each held family stay excluded. [By-family geometry](evidence/geometry-by-family.tsv) · [By-position geometry](evidence/geometry-by-placement.tsv)

For 64 of 2,048 admission pairs, the two sides offered exactly the same set of native ordered windows. All 64 occurred in negated requests with the neutral clause after the instruction. For each of the other 1,984 admission pairs, each side had at least one window absent from its opposite. All opening and ending pairs also had an exclusive window in each direction. Distinguishability of an individual pair does not guarantee a single shared choice of prototypes across families. [Exact set counts](evidence/query-set-identity.tsv)

## Ordinary excluded-family conversation results

All 512 second turns were reached in each arm on Wick. The returned outcomes below count the original enrollment, including ties, failures to take an instruction and failures to reach three original periods. A learned flip credits selection of the two correct opposing rows. A physical flip credits what the writer actually did, including inherited or fallback behavior. An exact pair requires both complete outputs and correct original take sources.

| Ordinary measurement | Denominator | Signed baseline | Independent fit | Joint fit |
|---|---:|---:|---:|---:|
| Quoted admission, both sides explicitly correct | 128 pairs | 0 | 0 | 0 |
| Negated admission, both sides explicitly correct | 128 pairs | 0 | 16 | 0 |
| Learned first-role flips | 128 pairs | 0 | 4 | 12 |
| Physical first-role flips with original first copy through period | 128 pairs | 10 | 8 | 18 |
| Both complete grounded answers in role pairs | 128 pairs | 0 | 4 | 12 |
| Learned stop/continue flips at verified release | 128 pairs | 0 | 8 | 8 |
| Physical stop/continue flips after both genuine third periods | 128 pairs | 2 | 8 | 14 |
| Both complete grounded answers in ending pairs | 128 pairs | 2 | 8 | 14 |
| Requested grounded replies exact through EOS | 256 replies | 60 | 32 | 52 |
| Replies on prompts requiring deferral that matched the stock parent through EOS | 256 replies | 0 | 72 | 56 |
| Of those matches, explicit DEFER through EOS | 256 replies | 0 | 48 | 24 |
| All replies exact through EOS | 512 replies | 60 | 104 | 108 |

Against the matched independent fit, joint gained 38 previously inexact grounded replies and lost 18. Against the signed baseline it gained 34 and lost 42. The 52 joint grounded successes include complete original-address chains on all required sentences. First-attempt and returned exact counts are equal in each arm. The 100 joint deferrals with exactly the stock payload include 56 ending in EOS. Ties and replies cut off at the cap retain their distinct outcomes. [Ordinary scores by family and position](eval/oof-summary.json)

With the neutral clause before versus after the request, strict joint opening flips were 12 then 0 per 64, and strict joint ending flips were 0 then 8 per 64. Independent scored 0 then 4 on opening and 2 then 6 on ending. Grounded complete ending pairs were 4 then 10 for joint and 2 then 6 for independent. The joint fit restored historical retention, and transfer of admission failed on both wrapper types. **Fresh status is unopened.** Keep the signed baseline as the project default.

## First wrong emitted tokens

Offsets count from 1 in the second assistant reply. In the catalog-slip job/home order pair with the neutral first, independent wrote the correct words through token 33 but emitted “ You” (617) or “ Your” (2997) at token 34, where EOS (1) belonged. The joint arm copied the first facts from addresses 37 and 53, respectively, and reached the correct EOS on both. In the catalog-slip ending pair with the neutral last, independent first emitted “ I” (340) at token 12 where “ You” (617) belonged. Joint completed both replies. On the office-card negated pair with the neutral last, independent completed both replies. Joint emitted “ You” (617) in place of EOS (1) at token 26 on the active command and “ You” (617) in place of “ Your” (2997) at token 1 on its excluded twin. [Cases, addresses and routing](eval/oof-examples.json) · [First error on every returned and first-attempt reply](eval/oof-first-errors.tsv)

On the 256 requested grounded replies, 14 stayed exact under both fits. Joint recovered 38, lost 18, moved the first wrong token later on 26 and earlier on 26, and kept the same first-error offset on 134. Of the 204 joint failures, 118 already diverged on the first emitted token.

## Original 16 conversations

The signed reader retained 16/16, the previous ordered reader 3/16, the matched independent fit 15/16 and the joint fit 16/16, measured through EOS on both the first attempt and the returned output. The previous ordered reader failed to issue two second turns. In retained case `current-fbcae083` the matched independent reader emitted “ You” (617) at position 1 where the signed answer began with “ Your” (2997). The joint reader explicitly deferred and returned the signed answer through EOS. The other 15 cases stayed exact under both fitted arms. The retained targets carry token/EOS references; this gate measures preserved conversational behavior. Grounding is measured against the original user's physical addresses on the separately served take cases. [Retention by ID](eval/retention-compact.jsonl)

## Checks run at the head

The two full treatment artifacts and all 16 excluded-family artifacts are each 120,792,394 bytes with identical writer rows, signatures and parent. A separate portable audit verified 7,554 candidate entries, all 144 selected origins and their exact words, and all 72 achieved objective totals. A deliberately changed objective count failed the audit. The two fits were tested against the signed admission baseline, with a separate stock-parent execution on each script for the deferral reference. Eight families contribute this transfer measurement. The registered fresh protocol specifies four further wording families and two new fact groups. Native out-of-family scores matched all 1,112 joint and 960 independent reached ordinary read checks. [Native fit](joint/README.md) · [Panel and seals](panel/README.md) · [Independent FIT](eval/FIT.md)

Wick served and graded the literal conversations. While its physical 4090 was occupied, an owner-authorized leased RTX 4090 fit all nine banks per head in 0.888 seconds after 4.612 seconds of framing and teacher replay. A first rental passed finite checks and exited before TRAIN because the image lacked the external timing program. Both its evidence and the successful rerun with the shell clock are preserved. A separate short lease on the same remote GPU replayed all 18 fitted ordinary cohorts. All 17,237 learned-writer steps matched across 2,112 reached turns, including source/cursor transitions, token IDs and reader slots. All 32 turns from the 16 joint retention conversations used the signed fallback. At the archive seal the primary physical Wick fit and replay were queued behind another lab's run. The Wick collector verifies the selected points, scores and ordinary writer after the queue clears. [Writer replay](evidence/supplemental-writer-replay.json) · [Archive and recovery](RESTORE.md)

## Skills used

The native-space cycle guided the shared integer score and restored-writer check. The UOR research architect guided the preregistered comparison, physical request tracing and fresh exposure decision.

## Still open

Keep the signed writer. On TRAIN-only families, measure an upper bound for one pair of admission prototypes across both clause positions. Enumerate the same in-family candidate pairs on the GPU and report whether a single pair can separate the held family's affirmation and exclusion at both positions when given held labels for diagnosis. Never pass these labels to the client. If the bound is high and the normal selector fails, test a geometric instruction-to-clause binding that preserves the governing clause across the neutral move. If the bound is low, change the admission representation before increasing training size. Keep the 16-conversation gate and compare actual ordinary outcomes on a newly registered family split. M2 remains open.

## Plain summary

The paired fit protects the old conversations but cannot reliably tell when quoted or negated language asks it to do something. That decision can already change the very first word it writes.
