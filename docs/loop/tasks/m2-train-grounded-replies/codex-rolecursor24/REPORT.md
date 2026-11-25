# M2 ordinary D11 serving on Wick, 24 November 2026

**Negative for complete fresh replies.** All four arms scored **0/128** on fresh single-role replies, **0/64** on distinct opposite-role pairs and **0/64** on fresh longer replies. Every arm retained the **16/16** earlier exact replies. The two changes recovered different parts of the computation. Selecting a stored opening from the final question recovered 36 home openings. Persisting an authenticated address took the first job copy through the original period in all 64 longer cases. The next errors are visible on the ordinary client, including a correct home candidate that loses to an older assistant address on every longer first attempt. [Order](ORDER.md) · [Registered panels](panel/registration.md)

## What each change did

Each case began with a user greeting and an actual model-generated reply. Every arm reached the second turn on all 208 scripts with the same earlier assistant IDs. The client received the user strings. It derived the message bounds from the tokenizer and loaded the same D11, saved reader and tokenizer in every arm. The writer, retry rule and 48-token cap were fixed. The returned output includes the retry when one occurred. [Artifact and panel identities](panel/receipt.md) · [Pre-run review](evidence/pre-run.md)

| Returned result | Pair agreement from #4252 | Add role reader | Add persistent cursor | Add both |
|---|---:|---:|---:|---:|
| Correct single-role opening, all three tokens | 64/128 | 100/128 | 64/128 | 100/128 |
| Both openings correct and distinct in an opposite-role pair | 0/64 | 36/64 | 0/64 | 36/64 |
| Original single-role value copied through its period with an exposed source address | 16/128 | 16/128 | 32/128 | 32/128 |
| Single-role first error occurred where EOS was required | 32/128 | 64/128 | 48/128 | 80/128 |
| First long job copied through its period from the original addresses | 8/64 | 8/64 | 64/64 | 64/64 |
| Single-role / long replies exact through EOS | 0/128 · 0/64 | 0/128 · 0/64 | 0/128 · 0/64 | 0/128 · 0/64 |
| Both long stop/continue replies exact and distinct | 0/32 | 0/32 | 0/32 | 0/32 |
| Prior passing replies exact through EOS | 16/16 | 16/16 | 16/16 | 16/16 |

### Same facts, opposite questions

The role reader compares the final query with ungapped forms stored in D11. A distinctive query coordinate can select an opening supported by a saved ordered pair. It abstains on conflicting bindings. The continuation writer receives its original form list after the opening. The role changed 36 home openings from ` Your` (2997) to ` You` (617) and preserved all 64 correct returned job openings. The two explicit home wordings recovered 16/16 each, across both fact orders and both assignments. The short “Which residence?” wording recovered 4/16, all four order/assignment combinations of just one value pair. The indirect “Remind me where I am based.” recovered 0/16. The role reader requires a final question mark before scoring any content. Every indirect command ended in a period, and all 32 indirect job/home turns recorded no role acquisition. [Admission condition](../../../../../crates/uor-r4-discrete/src/conjunction/ordinary.rs) The first attempt had 48/128 correct openings at baseline and 84/128 with the role reader. [Source calibration](role/README.md) · [Full single-role counts](evidence/measured/roles-summary.json)

The 32 explicit home replies produced the complete target text through the period. A trace reconstruction of the lower reader's winning branch located every original home address on these 32. The upper reader returned a token without that source address at value entry on all 32, leaving the persistent cursor idle. All 32 then continued past the required EOS, 16 with ` My` and 16 with ` W`. For “Where is my home at present?” after the red willow point fact, the underlying reader used 51 through 56. At output offset 9 it emitted ` W` (534) where EOS (1) was required. Its lower reader proposed the question at 57. The four recovered short openings failed at value entry. The diagnostic credits a physical copy only when the branch decision, token ID and original tape address agree. [64 home address traces](evidence/measured/home-addresses.jsonl) · [Branch reconstruction](panel/ladder-loci.jq)

Compared case by case with pair agreement, role alone moved the first returned error later on 36 singles, cursor alone on 16, and both on 52. The remaining 76 stayed at their original offset in the combined arm. No previously correct opening regressed. On 80/128 combined singles the first error was the token immediately after the correct body. The other 48 failed at the opener (28) or at value entry (20). [All single-role replies and both attempts](evidence/measured/roles-cases.jsonl)

### A correct original copy, then a different failure on retry

All 64 longer baseline replies entered the original job at 37 on the returned attempt. Forty-eight reread 37, eight advanced to 38 and reversed to 37, and eight reached their own period. The cursor resolved the physical successor with `Entry::Next` and released at the original period on all 64, on both attempts. That held across all four instructions, including all 32 same-first-token rivals and all 32 distinct-first-token cases. There were zero same-ID wrong-source reads at the first value entry in any arm. The finite controls independently exercised that refusal. Sixteen downstream same-ID wrong-address comparisons appeared in the combined returned traces at expected third- or fourth-sentence positions, after the output had already diverged and with the cursor idle. [Cursor and controls](cursor/README.md) · [Long replies](evidence/measured/long-cases.jsonl)

| First wrong token in the longer conversations | Pair agreement | Both changes |
|---|---|---|
| First attempt, offsets counted from zero | 4 (24), 5 (16), 6 (16), 10 (8) | 10 (8), 11 (24), 12 (24), 13 (8) |
| Returned attempt | 4 (48), 5 (8), 7 (8) | 7 (8), 8 (24), 9 (24), 10 (8) |
| Decision immediately after the original job period | Eight returned replies got this far | All 64 first attempts emitted the correct three-token home opening. All 64 retries reread the first job token at 37 in place of ` You`. |

On the combined first attempts the lower reader proposed the right **current-user home address and ID in all 64 cases**. The winning named read instead selected ` hurt` (896) from earlier assistant address 16 on all 64. In the gray rope maker / gray spruce shore example, the baseline returned ` gray` from 37 at offset 4, where ` rope` from 38 belonged. With the cursor, the first attempt read the job at 37–42, emitted “You live in”, then chose ` hurt` from 16 at offset 12 while the lower reader proposed the correct ` gray` from 51. Its retry first failed at offset 9, emitting ` gray` from 37 where ` You` (617) belonged. All 64 longer cases retried and reached the cap. Relative to the returned baseline, 56 errors moved later and eight stayed at the same offset. None reached the requested third-sentence branch with an intact prefix. [Decoded first errors and competing addresses for every long case](evidence/measured/long-first-wrong.jsonl)

## Retry and verification

| Set | Baseline retries, first steps + retry steps | Role | Cursor | Both |
|---|---:|---:|---:|---:|
| 128 single-role replies | 128, 3,569 + 4,294 | 92, 3,593 + 2,730 | 128, 3,569 + 4,471 | 92, 3,593 + 2,907 |
| 64 longer replies | 64, 1,160 + 3,072 | 64, 1,160 + 3,072 | 64, 1,376 + 3,072 | 64, 1,376 + 3,072 |
| 16 regression replies | 12, 159 + 127 | 12, 159 + 127 | 12, 159 + 127 | 12, 159 + 127 |

Single-role and longer exact counts were zero on both first and returned attempts. All 16 regression replies were exact on both attempts in all arms. The unchanged pair-agreement behavior matched the prior executable across all 208 scripts, including raw traces. An independent count agreed on all 832 case/arm combinations for tokens, first errors, retries and first-fact source continuity. Plain and traced replies agreed. Fresh process loads reproduced the complete traces. The archive was extracted, every file verified, all three four-arm grades reproduced, and an ordinary combined trace replayed with the restored client and D11. [Regression rows](evidence/measured/regress-cases.jsonl) · [Independent FIT](evidence/fit-review.md) · [Raw data, build and restore instructions](evidence/RESTORE.md)

## Roadmap decision

Keep these two model-side options available for development. The next comparison should test whether an authenticated selected current-user source can cross the reader boundary on both attempts. For the explicit single-home questions, expose the lower reader's actual winning copy address to the existing cursor and test whether the writer can stop at release. For the longer turns, compare the current-user home candidate with the older assistant pointer at the first home value. Test retaining the successful post-period opening on retry separately, with same-token wrong-address and legitimate stop/continue controls. Use new wordings and the inherited exact controls. The 16 period-ended home commands require a way to admit an indirect request. The other 12 missed short home questions passed the punctuation check and still lacked a winning form. [Per-case decisions](evidence/measured/roles-cases.jsonl) · [Longer competing reads](evidence/measured/long-first-wrong.jsonl)

This is a frozen-artifact comparison in the ordinary integer product client on Wick's CPU. It changes inference selection and cursor state. The run trained no parameters. GPU qualification, native optimizer parity, latency and energy remain unmeasured here. M2 is open. Its next qualification requires the same native student to complete at least 256/512 saved questions and both distinct replies in at least 52/128 official fresh pairs. The present outcomes support a targeted reader-to-writer change. They provide no defensible time estimate for open-ended conversation. [M2](https://github.com/UOR-Foundation/uor-r4/issues/2030) · [Acceptance criteria](https://github.com/UOR-Foundation/uor-r4/issues/2853)
