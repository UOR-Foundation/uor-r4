# The home copy recovers, then form 1223 reads the question ending

**All 160 job-first replies remained exact through EOS. Zero of the 160 home-first replies became exact.** Constraining the original D11 opening to the inferred role and copying the home value from its authenticated address recovered the entire first home sentence in 144 cases. The live second-job lookup missed on every one. Rereading the saved original job row recovered the next token, ` Your`, in all 144. The next form-1223 pointer selected the user's ` now` or ` present` in place of ` job`. Both attempts made that same error. [Outcomes](evidence/outcomes.json) · [Pointer trace](evidence/question-pointer.json)

## Wick results

Each arm decoded the same 320 ordinary two-turn prompts. A physical sentence requires its exact opening and a read of every value token and period from the corresponding consecutive original user addresses. Counts use the returned attempt. Exact through EOS also equaled the number exact with all expected physical spans in each arm.

| Writer policy | Correct opening token | Physical first sentence | Physical first two | Replies retried | Exact before retry | Exact returned |
|---|---:|---:|---:|---:|---:|---:|
| Frozen original D11 competition | 160 | 160 | 160 | 0 | 160 | 160 |
| Restrict opening to inferred role | 304 | 160 | 160 | 0 | 160 | 160 |
| Add home cursor and live release lookup only | 160 | 160 | 160 | 0 | 160 | 160 |
| Combine eligibility, cursor and live lookup | 304 | 304 | 160 | 0 | 160 | 160 |
| Combined, then reread original job key on miss | 304 | 304 | 160 | 144 | 160 | 160 |
| Combined, then offer reciprocal home key | 304 | 304 | 160 | 0 | 160 | 160 |
| Supply home opening to every row, true address | 160 | 160 | 0 | 0 | 0 | 0 |
| Supply home opening to every row, same-token wrong address | 160 | 0 | 0 | 0 | 0 | 0 |

The last two controls deliberately request the home row for both orders. The positive copied 320/320 physical home spans including the period, of which 160 were the requested first sentence. The negative presented 320 alternative addresses with the same entry token. All were rejected before the first copy or period release. The cursor-only arm never reached a sentence-initial home opener. [Handoff receipts](evidence/handoff.json) · [Per-case results](evidence/rows.jsonl)

## First wrong token, zero-based

| Requested home first | Cases | Frozen lookup | Combined live lookup | Saved-job-key lookup |
|---|---:|---|---|---|
| Four held wording families and recognized historical control | 144 | At 0, ` Your` for ` You` | At 7–10 after the addressed home period, EOS (80) or ` In` (64) for ` Your` | At 8–11, ` now` (72) or ` present` (72) for ` job` |
| Ambiguous historical “Put … after …” | 16 | At 0, ` Your` for ` You` | Same at 0 | Same at 0 |

On the 144 recovered openings, the role-only arm still read no verified home spans. Enabling the cursor changed 144 first-sentence source paths, but only 32 visible replies. In those 32 the role-only arm emitted a premature period at offset 4. In the other 112 the address correction preserved the entire visible output. Both members had a physical first sentence on 144/160 matched pairs. No pair completed both sentence orders through EOS. All four held families contributed 32/32 home-first recoveries; the two historical families contributed 16/16 and 0/16. Exact remained 128/256 on fresh wording and 32/64 on historical-control wording. [Matched contrasts](evidence/comparison.json) · [Sentence progress](evidence/progress.json)

## Where the address changes

At each of the 144 real releases, both the own and shared job-form rows were absent at the live post-home key. The original opening key had an own literal job row with token 2997. Rereading that row after the live miss emitted ` Your` on every eligible case. The reciprocal home-form key was rejected in all 144, producing the same replies as the combined live arm. None of the 144 correct-key reads yielded the full ` Your job is` opening or a second-job value entry. [Key identity and actual consumption](evidence/keys.json)

In case `01aef4f2…`, the source job value starts at 11 and the home value at 70. Both begin with token 1765. The combined cursor copied home addresses 70–74, period included, starting at output offset 3. The saved literal row supplied ` Your` at output 8 without a source cursor. At output 9 the next form-1223 entry `[2,7,0,0,0]` read address 122 of the 130-token prompt, yielding ` now` (960). The expected ` job` (1541) was present at address 9 in the original user declaration. Across all 144 returned failures **and** their 144 original attempts, the winning pointer read precisely the final question word, directly before the question mark. The original attempts exhausted the writer after 11–14 emitted tokens and the retries after 10–13. The stock client cap was 48. [Address example and cross-case check](evidence/question-pointer.json) · [Other examples](evidence/examples.json)

## Next experiment

Keep the recovered job key, original role eligibility, home copy, and retry fixed. At the transition following ` Your`, compare the current pointer, vetoing the final-question pointer alone, and continuing from the verified job declaration's relation tokens (` job`, ` is`) into its already available value address. Include a matching-token pointer at a different address where the premise is available, or design the paired prompts to provide it. Record which existing entry wins on each step and whether the full second job reaches its own source period. Keep the passing job-first cases and the ambiguous family as controls and score complete replies through EOS. A veto can expose another miss; the original declaration provides a concrete positive test. This asks whether role and provenance can survive a literal form opening. It does not require retraining or changing stored support.

## Scope

Stock uor-chat on Wick generated the genuine assistant histories and reached EOS on all 320 second turns, with zero complete reference matches. The modified arms free-decoded the same captured integer prompts in the diagnostic writer. Each included both source addresses as inputs. Learned source discovery, ordinary-client integration of these interventions, train/serve parity, open-ended conversation and M2 qualification remain unverified. No training, GPU lease or laptop model execution occurred. The saved-key diagnostic was added before fresh dispatch after a historical positive-control calibration localized the live release miss. The frozen predecessor and candidate baseline outputs matched byte for byte on the fresh packet. [Capture](capture/README.md) · [FIT](FIT.md) · [Independent readback](independent/READBACK.md) · [Replay](REPLAY.md)
