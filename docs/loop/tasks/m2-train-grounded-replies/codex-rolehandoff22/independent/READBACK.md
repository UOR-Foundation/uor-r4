# Independent readback of the Wick handoff diagnostic

The independent grader checked every raw row from all nine executions. It reconstructed the reply from the two physical source spans and the prompt instructions. It matched every emitted token to the decoder steps and checked 2,880 returned replies plus 144 discarded attempts. The two first-stored files are byte-identical. Across eight arms the independent and primary graders agree on all 2,704 attempts for full reply, first visible error, EOS, first and second physical spans, third-job text and physical span, and exact prefix through sentence three. The underlying seals are audit/READBACK.sha256 and audit/primary-comparison.sha256.

| Arm | Correct first token | First sentence from requested source | First two from requested sources | Full exact through EOS |
| --- | ---: | ---: | ---: | ---: |
| First-stored | 160/320 | 160/320 | 160/320 | 160/320 |
| Eligibility alone | 304/320 | 160/320 | 160/320 | 160/320 |
| Handoff alone | 160/320 | 160/320 | 160/320 | 160/320 |
| Eligibility and handoff | 304/320 | 304/320 | 160/320 | 160/320 |
| Supplied home | 160/320 | 160/320 | 0/320 | 0/320 |
| Same-token wrong address | 160/320 | 0/320 | 0/320 | 0/320 |
| Saved job key | 304/320 | 304/320 | 160/320 | 160/320 |
| Reciprocal home key | 304/320 | 304/320 | 160/320 | 160/320 |

The handoff-only arm had 0/320 activation opportunities after the stored job opener and replayed the old returned tape for every row. In the combined arm, 144/160 home-first cases copied the exact current-user home span through its physical period. All four fresh families reached home release on 32/32 home-first rows, and the recognized historical family reached it on 16/16. The other historical family supplied the remaining 16 first-token misses. The two question endings and two terminal policies each yielded 36/40 releases per crossed home-first cell. Every standard live job query at release missed, including 144 combined and 320 supplied-home opportunities. None of the 320 matched wrong-address attempts started an addressed read or scheduled release. Each proposed the separate job address with the same initial value token.

In the saved-key arm the original literal job entry was reread and emitted on the 144 eligible home-first rows in each of the initial and retry phases. In each matched initial phase, the authentic home reads, the live release query and its fallback candidate matched the combined arm. Recovery retained the live cursor at the physical home period while addressing the stored original job key. The retry came from the changed downstream decode, and the main combined arm supplied no matching retry-state observation. The retry reads the normal home opening row after missing in its empty bank, and the saved job key resolves to the appropriate original empty-bank job row. The reciprocal real home key was rejected on all 144 opportunities and produced the same returned tape as the combined arm.

The saved-key intervention corrected the first token of sentence two in all 144 cases. It then emitted 960 on 72 or 2911 on 72 where the second token of the job opener requires 1541. No such row entered the second job address or reached a third physical job. Each affected reply exhausted decoding with an unresolved miss on both attempts. The 144 discarded attempts emitted 11–14 tokens and the 144 returned attempts emitted 10–13. The [phase-wise trace](../evidence/question-pointer.json) corrects the discarded-attempt length range in the archived readback note. Every other arm reached EOS on all 320 returned replies. The saved-key arm reached EOS on 176/320 and left the full exact score at 160/320, all on job-first requests. The evidence isolates original-key reuse as a way to retrieve the first literal token of the pending job under this artifact. The later job opener, second physical job, third handoff and terminal action remain unqualified on home-first replies.
