# Opening comparison at the second sourced period

Codex M2 research, #2030. Native comparison recovered all three source-addressed fields on **192/192 familiar prompts and 0/384 held paraphrases**. The first failure on half the paraphrases precedes the comparison itself. Even a correctly evaluated false condition can release an extra job sentence. These two failures put separate limits on end-to-end gains. The ordinary D11 client scored **0/592** exact through EOS. [Independent grade](grade/summary.json)

## Fresh panel and interventions

Wick ran 688 ordinary two-turn conversations using eight history and source blocks. The 576 bound rows crossed three wordings, two relations, three target counts, repeat/omit and early/late placement. Another 16 no-action controls had determinate answers. The remaining 96 had diagnostics and no unique reference reply. All 688 final diagnostic attempts reached their second original-source period. The physical grader checked both copied value spans and the period addresses before comparing output against the reference, including EOS. The stock client's second replies ended at EOS on 359/688 and at the 48-token limit on 329/688. [Design](capture/README.md) · [FIT](grade/FIT.md)

The candidate operates on the same D11, original value addresses, clause locator, signed job binding, retry and writer used by the installed diagnostic. At release it compares the actual completed count with an opening referent, relation and target. Six additional modes each supply one fixed tuple to every row. An independent evaluator joins the correct or swapped relation after dispatch. No supplied arm receives a case label. Native tuple extraction uses implemented lexical and structural rules. This serving experiment involved no training. [Writer contract and patch](writer/README.md) · [Order](ORDER.md)

| Mode on 576 bound rows | Correct repeat/omit on 288 applicable | False conditions positively identified and withheld, of 288 | Exact through EOS | Replies retried |
|---|---:|---:|---:|---:|
| Installed diagnostic | 0 | 0 | 180 | 72 |
| Native comparison | 96 | 96 | 216 | 66 |
| Correct supplied tuple | 160 | 224 | 240 | 62 |
| Swapped relation, same target | 128 | 128 | 240 | 58 |

The correct and swapped controls each had **24 exclusive exact replies**. Swapping caused a signed instruction to operate on 96 false conditions. Correct supply had 32 more correct signed decisions on applicable requests. A single aggregate exact count hides both effects. On all 592 determinate prompts, the installed and native diagnostics scored 184 and 220 respectively. [Joined arm scores](grade/summary.json) · [Independent recount](evidence/summary.json)

## Where wording first fails

At the observed count of two, “exactly one” is false and “at least one” is true. Both comparisons are true at target two and false at target three. At target one the native reader changed from verified false and no consumed action to verified true and the requested signed action on **32/32 familiar pairs**, **0/32** of the first held wording and **0/32** of the second. Swapping the relation at target two or three produced identical physical trajectories on all 688 conversations. [Matched pairs](evidence/paired.json)

| Wording on 192 bound rows per family | First failed step | Exact EOS, installed → native → correct supply |
|---|---|---:|
| “the completed opening has exactly / at least …” | All 192 addressed triples verified | 60 → 96 → 96 |
| “the initial section is equal in length to / no shorter than …” | Equality retains the count only. Lower-bound scope rejected | 60 → 60 → 72 |
| “… sentences alone make up the introduction” / “no fewer than … sentences make up the introduction” | Equality retains the count only. Lower-bound scope rejected | 60 → 60 → 72 |

On the 192 held equality rows the qualifier reached the predicate with its signed job command intact. The native extractor recovered the numeral but failed to bind either the opening referent or the equality relation. Correct supply repaired the 64 applicable held equality decisions. On the 192 held lower-bound rows the candidate marked the qualifier structure ambiguous. The inherited scope check rejects a negator anywhere in the qualifier, and its negator list includes “no”. This rejects “no shorter than” and “no fewer than” before the reader binds the command body. Even correct supplied operands could not select those actions. [Candidate origins and typed receipts in the pinned raw archive](https://huggingface.co/datasets/caseyallard/uor-r4-store/tree/65f96c00205161a95baf7f3f26efc4bf398f8296/results/codex/predtuple-20261123) · [Source base and replay](REPLAY.md)

## First wrong token and fallback

Native changed the first wrong token on 48 bound rows. It made 36 replies exact, moved the first error later on 12, and lost zero previously exact replies. In the other 528 the first error or exact status stayed the same. All offsets are zero-based.

| Installed emission → native emission at the second period's successor | First-error movement | Rows |
|---|---|---:|
| ` Your` → EOS | 17 or 18 → exact | 12 |
| ` Your` → ` You` | 15 or 17 → exact | 12 |
| EOS → ` Your` | 17 or 19 → exact | 12 |
| ` You` → ` Your` | 17 → 26 on six replies, 18 → 28 on six. The job repeated and the final home continuation ran out before ` live` (2097) | 12 |

Compared with native, correct supply gained another 24 exact replies and moved eight first errors to 26 or 28. One familiar pair used “do not repeat the work sentence.” With “at least one” the action applied, consumed omit, and stopped exactly at 17. With “exactly one” the reader correctly withheld the action, but fallback emitted ` Your` (2997) at 17 where EOS (1) was due. Across all 288 false conditions native copied an extra source-backed job on 144 and scored 72 exact. Among the 96 cases that native positively verified false, those figures were 48 and 24. A null action is sufficient to block application of the conditional instruction; the independent fallback can still repeat the job. [Matched wording and token traces](evidence/wording.json) · [First errors](evidence/summary.json)

Native consumed no bit on the 32 unbound, 16 conflicting and 48 malformed/unsupported/other-referent prompts. Ten of 16 conflicts were positively identified. On the other six, abstention alone establishes no conflict detection. All supplied arms preserved abstention on unbound and conflicting commands. Supplying operands could activate the signed command on malformed or other-referent inputs, since the action body there was still bound. Those controls have no unique reference answer. [Control states](grade/summary.json)

## Next experiment

Keep the comparison and writer fixed. Isolate the earlier failure with a two-by-two intervention on fresh held wording: (1) let a lower-bound relation own its internal “no” while preserving genuine command negation, (2) supply the source-addressed referent and relation after the qualifier has been accepted, and (3) combine them. Compare each to the current reader. Cross qualifier negation with repeat/omit independently, include actual prohibitions and wrong-span supplies, and require the original-source lower-bound decision to flip at target one. Score clause acceptance, all three operand spans and exact EOS separately. This determines whether the structural fix opens the path on which grounded operands can act. The 48 already-verified false cases with an extra job give a separate follow-up for testing explicit “no extra job due” at fallback.

This result applies to fixed two-sentence openings, eight conversation blocks and a source-addressed diagnostic. Open-ended dialogue, learning this mapping, variable physical opening lengths, compute scaling and ordinary-client integration remain outside the measurement. The candidate's installed mode replayed its predecessor byte for byte. A second Wick run reproduced all nine raw streams and independent physical grades. Two graders agreed on 5,504 row-arm results. [Replay and archive](REPLAY.md)
