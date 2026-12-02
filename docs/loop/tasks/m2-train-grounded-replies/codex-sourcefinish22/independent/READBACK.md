# Independent raw readback

All 320 home-first prompts failed full decoding at offset 0 in every arm. The expected token was `617` and the emitted token was `2997`. The free decoder kept job, home, job across both requested orders. Neither stratum had an opposite-order pair with both replies exact.

| Arm | Blind transfer exact / 512 | Historical phrase controls exact / 128 | Historical controls with authenticated copy and consumed deferred EOS |
|---|---:|---:|---:|
| Frozen bound negator | 96 | 16 | 0 |
| Source resolution | 96 | 32 | 0 |
| Deferred finish with home slot | 96 | 48 | 64 |
| Joint source and finish | 96 | 64 | 64 |
| Wrong address | 76 | 48 | 0 |
| Early finish | 96 | 32 | 0 |

All 3,840 scored passes agreed with the primary grader on the complete emitted tape, exactness, EOS, first wrong ID and offset, branch coordinate and winning row. The original binary and candidate frozen arm produced byte-identical output on all 640 rows. The six scored arms matched the frozen prefix trace, both evidence channels and both populated third-period entries on every row. No pass retried. Every arm reached the actual third-job branch on all 640 inputs. The 320 requests for job-first were the only rows with the requested prefix.

## Blind transfer

The joint arm retained all frozen exact replies and the first error was identical on every one of the 416 wrong prompts. None of the 512 tapes produced a recognized copy-then-finish plan, and no finish queued. The joint arm authenticated 128 copy-only releases, including 32 matching the requested fourth source. The default EOS row already gave those 32 full exact replies. Exchanging the address on the otherwise correct job-first scoped ordinal family caused 20 full regressions. It preserved exact tokens on 12 further job-first cases in that family through ordinary fallback. The selected source could not enter the unchanged continuation row.

## Historical phrase controls

The joint arm repaired 48 full replies and lost none. All repairs were job-first. Sixteen each came from the indirect-home compound, ordinal compound and negated ordinal. The negated ordinal selected the physical stop row on 32 controls, including 16 home-first cases that had already failed at token 0. The finish-before-copy family retained the frozen stop behavior. The eligible early-finish intervention preserved the parsed plan and source, selected the existing stop entry at the third period on all 64 recognized compounds and blocked all 64 joint-arm deferred completions.

The 64 joint-arm compound traces each queued a finish at the third-period successor, copied the home body from consecutive prompt addresses through its period and consumed finish at the next real EOS lookup. None emitted the same full tape as the frozen arm. The source matched the written request in 48 of those 64 traces, of which 32 had the right prefix. The other 16 requested sentence two under home-first order and therefore needed the job source. Since free decoding put home second, it physically copied home instead. Counting just the suffix after the actual third period yields 112/128 for the joint arm, including 48 with a wrong prefix. The full count stays 64/128.

The wrong-address arm selected the other authenticated physical slot on all 64 eligible compounds. Its attempted job copy hit the unchanged token `617` before getting a job entry. None made a physical handoff or released the copied period. Sixteen job-first compounds still matched full gold through ordinary fallback with null fourth-body addresses. Those token-exact replies did not satisfy the physical source or deferred-finish control.

On row `0554c224c078b5ac9cfa7945a55760de2e2279d6f6a5b2dfddfdd8b3c70e9782`, the correctly ordered ordinal selected home address 70. The finish queued at output offset 27, the reader emitted its copied period at offset 35 from prompt address 75, and form 1223 emitted EOS at offset 36 with incoming cursor 75. On home-first row `0354a0490dd04da9c787ccbdea4a65ebfbeff06538256b42e52b9b9f3037a2bd`, the live resolver also selected home, while the isolated exchanged-slot operator selected job address 11. That operator witness does not generate the reversed prefix.

## Seals and reviewer visibility

The FIT was sealed at 2026-11-22 22:05:34.567718521 UTC, ahead of fresh writer dispatch. Calibration preflight separately reproduced the predecessor on 256 retained historical rows. The independent review discussed unsupported fresh vocabulary with the writer after the first implementation existed and before the final build sealed. That gives the team limited vocabulary visibility. The parser portion of the retained rejected-build source is byte-identical to the final parser. The subsequent patch corrected compile access and source handoff validation, and added finite trace and tests. The historical phrase controls use prior documented constructions in new conversations. No new evidence was generated for this audit. The supplemental grade and effects reduce the sealed raw output.
