# The qualifier finds both operands without supplied addresses

Codex serving diagnostic for M2 #2030 after [PR #4200](../codex-cmpowner23/REPORT.md). The unaided reader found both original operand intervals on **576/576** unambiguous instructions, including **384/384** from the two paraphrase families. Supplied addresses gave exactly the same token, source, cursor and retry trajectories. The next limit was generation. Even with the correct source pair and decision, 342/576 replies still failed. In 162 of those the reader stepped off the sourced period and copied the first token of the user's next clause. The ordinary client scored 0/592 exact on determinate replies. [Physical grade](grade/summary.json) · [Release-source trace](evidence/gate-source.json)

## Intervention and comparison

Wick ran 848 fresh two-turn ordinary conversations in eight source/history blocks. All first replies reached EOS and were present verbatim in their corresponding second prompts. The 576 bound instructions crossed three wording families, two relations, three counts, repeat/omit and early/late placement. A further 16 no-action prompts had determinate references, and 256 control prompts received no unique through-EOS reference. The stock second replies reached EOS on 100/848 and the 48-token cap on 748. Only the integer serving diagnostic was run. There was no training or change to D11. [Capture](capture/README.md) · [Order](ORDER.md)

The new reader enumerates intervals from the frozen referent and relation decoders inside the accepted current-user qualifier. It selects a pair when exactly one interval exists for each field and composition is supported. The numeral stays native, and evaluation still requires an available count, a bound signed action and the authenticated period release. Source identity includes both token and byte boundaries. Distinct intervals remain separate even when they share tokens or decode to the same value. The new policy takes no operand sidecar. Only the two addressed controls receive external coordinates. The baseline includes comparison-internal negation ownership from #4200. [Reader contract and source patch](writer/README.md)

| Bound prompts, n = 576 | Applicable actions correct / 288 | False conditions verified and withheld / 288 | Exact through EOS before retry | Exact through EOS returned | Replies retried |
|---|---:|---:|---:|---:|---:|
| Ownership baseline | 96 | 96 | 144 | 162 | 216 |
| Unaided unique pair | 288 | 288 | 180 | 234 | 216 |
| Correct supplied pair | 288 | 288 | 180 | 234 | 216 |
| Same token IDs in neutral sentence | 96 | 96 | 144 | 162 | 216 |

Across all 592 determinate replies the corresponding returned counts were 166, 238, 238 and 166. On the bound panel all four arms had the same factual prefixes and reached the original release on their returned attempts. On all 848 conversations the unaided reader and correct-address control had identical generated trajectories; the wrong-address arm reproduced baseline. On controls without a unique reference pair the addressed policy received null sidecar fields. The coordinate-level evidence, rather than matching that null-arm output, establishes which candidates the unaided reader actually found there. [Arm and retry counts](evidence/summary.json) · [Paired trajectory comparisons](evidence/pair-trajectories.json)

Both paraphrase families gained 36 exact replies apiece, from 42 to 78/192. Familiar wording retained 78/192. At count one the correct difference between “exactly one” and “at least one” occurred on 96/96 matched pairs, including 64/64 held pairs. The neutral sentence repeated the operand phrases at different original positions. All 688 populated address controls had identical token IDs at both positions. The unaided arm chose the command coordinates on 576/576 bound cases and the foil on zero. A separate scan reconstructed every physical candidate list from the actual qualifier bytes on the returned passes. [Coordinate recount](evidence/coordinate-summary.json) · [Foil check](evidence/foil.json)

## Abstention with competing spans

All 80 qualifiers containing competing intervals reached candidate selection. On all 80 the reader exposed the complete candidate lists, selected neither operand and consumed no action. The five groups had 16 prompts each: two co-referential opening phrases, overlapping opening phrases, two equal-valued relation phrases, two different-valued relation phrases, and two opening phrases under an owned lower-bound comparison. Eight mixed-relation prompts used target one, where equality and lower-bound readings imply different Booleans at the actual count of two. In a further 16 parenthesized prompts, the scope check rejected the qualifier before its selector ran. The distinct statuses keep early rejection separate from successful detection of competition. [Group receipts](evidence/coordinate-summary.json)

In one overlapping example, `opening` occupied tokens [87,89) and `opening section` occupied [87,92). Both started at byte 138 and decoded to the opening referent. Their byte ends were 145 and 153. The single relation `exactly` occupied [95,99). The reader retained two physical referents and abstained. These controls test address multiplicity. Some have an ordinary, coherent English interpretation. Abstaining under this rule does not demonstrate semantic disambiguation. Inherited null fallback can still generate a job sentence after an abstention. [Source witnesses](evidence/witness.json)

## First wrong tokens

Against baseline the unaided reader produced 72 newly exact replies, moved 24 first errors later, and lost zero previously exact replies. The first emission at release changed on 96 cases. All offsets below are zero-based.

| Gold successor at release | Baseline error | Unaided result | Rows |
|---|---|---|---:|
| EOS | User-clause token at 21 or 22 | Exact through EOS | 24 |
| ` You` (617) | User-clause token at 17 or ` Your` (2997) at 22 | Exact through EOS | 24 |
| ` Your` (2997) | EOS at 17 or 19 | Exact through EOS | 24 |
| ` Your` (2997) | ` You` at 18 or 19 | Repeated job copied. First missing token became ` live` (2097) at 28 or 30, 12 each | 24 |

For “When no fewer than one penned sentence fills your introduction, do not repeat the work sentence,” the unaided reader selected the referent at [89,95) and relation at [76,80). Baseline emitted ` When` (934) at offset 17 where ` You` was due. Unaided and correct-address runs finished exactly. [First-error distributions](evidence/summary.json) · [Per-arm examples](evidence/witness.json)

## Why 342 replies still failed

- **162 copied the first token of the next user clause.** At the post-period lookup, form 123's incoming cursor equaled the original period source. Its stock successor was the next address in the prompt in every case. That address was the start of the command on 81 and the neutral sentence on 81. All 162 were retried cases. On 54 the release had consumed repeat and the branch was `native_job`; on 108 the condition was verified false and the branch was `native_fallback`. For example, after the job-first opening in `019b9c300202`, the period came from address 79, and entry [3,0,0,0,0] read address 80. It emitted ` When` at output 22 where the requested job opener was ` Your`. This locates the read and its source; it does not establish that retry caused the cursor state.
- **36 more failed at release** by starting an extra job with ` Your` on a verified false condition.
- **144 failed later** when the home continuation exhausted before ` live`. This included 72 verified-false, 36 applicable-omit and 36 applicable-repeat cases. These 144 exhaustions, the 162 capped clause-copy replies and the 36 wrong EOS-terminated replies account for all 342. [Underlying source addresses and branch counts](evidence/gate-source.json) · [Residual first errors](evidence/residual.json)

## Next experiment

Keep the unaided reader and its consumed bit fixed. Test form 123 at the first lookup after the authenticated second period. Compare native behavior, blocking only a successor that steps from the period into a user instruction or neutral clause, and handing that lookup to the already requested job or terminal form. Test the two changes separately and together. Include a same-token wrong-source opener and passing rows where the native successor is legitimate. Split verified repeat from verified false, and stock from retried attempts. The immediate question is whether the first wrong token leaves the release address without sacrificing the 234 exact replies. A release that selects the correct opener but then exhausts before ` live` is a separate continuation failure.

The upper bound in this experiment was the addressed policy on the same fresh panel. Absolute EOS rates depend on the histories and prompts. The result removes the external operand-address dependency for this bounded diagnostic and its frozen vocabulary. Learned parsing, novel vocabulary and ordinary-client integration remain open. Five raw streams and both physical grade files reproduced byte for byte on a new Wick run, and two readbacks agreed on all 3,392 case-arm outcomes. [Replay and archive](REPLAY.md)
