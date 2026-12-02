# Ordinary whole-family replay on Wick

The joint reader kept all 16 retained replies and returned zero strict two-sided admission flips on 128 quoted and 128 negated comparisons. The same-pool independent reader recovered 16 negated flips, including four complete pairs through EOS. The joint reader recovered more grounded positive replies than that independent fit, with 52 versus 32 of 256. The signed baseline returned 60. The registered fresh gate fails on both admission types. No fresh prompts were materialized or served.

## Sealed inputs and observations

Wick served all four artifacts on every one of the 512 DEV scripts. Each ordinary first turn went through EOS, and the client used its generated history for all second turns. Each fitted arm used the fold artifact that excluded the whole wording family and both neutral placements. The fourth arm was the frozen stock parent, used as the literal comparator for negative prompts. The qualified client served the same user-only scripts in plain and traced mode. Four traced cases per family and artifact were also repeated byte for byte. All counts below use the full registered denominator. [Families, placements and outcomes](oof-summary.json)

| Outcome | Issued | Signed baseline | Same-pool independent | Joint |
| --- | ---: | ---: | ---: | ---: |
| Positive replies exact through EOS with original-source cursors | 256 | 60 | 32 | 52 |
| Negative replies identical to the stock payload | 256 | 0 | 144 | 100 |
| Explicit stock-matching DEFER | 256 | 0 | 112 | 60 |
| Strict quoted admission flips | 128 | 0 | 0 | 0 |
| Strict negated admission flips | 128 | 0 | 16 | 0 |
| Negated pairs complete through EOS, with original cursors on TAKE | 128 | 0 | 4 | 0 |
| Strict learned first-role flips with the original opening cursor | 128 | 0 | 4 | 12 |
| Served first-role flips with the original opening cursor | 128 | 10 | 8 | 18 |
| First-role pairs complete through EOS with original cursors | 128 | 0 | 4 | 12 |
| Both members reached an authenticated third period | 128 | 44 | 28 | 40 |
| Strict learned stop/continue flips after authentic third periods | 128 | 0 | 8 | 8 |
| Served stop/continue flips after authentic third periods | 128 | 2 | 8 | 14 |
| Stop/continue pairs complete through EOS with original cursors | 128 | 2 | 8 | 14 |

A strict admission flip requires a positive TAKE and an explicit zero-token negative DEFER whose entire returned payload matches stock. Ties and missing matches were counted separately. A strict first-role flip requires the learned opening selection and the physically correct first copy on both members. A strict release flip requires the selected route to agree with the first-attempt action after the three original-source periods. On a continuation it also requires the correct fourth opener and acquisition of the original fourth source. The signed baseline's observed actions enter the served metrics. A negative stock reply may use the full cap, so stock equivalence and exact through EOS also have separate counts.

## Effect of moving the neutral clause

The same clause was placed before or after the full instruction inside the same user turn. All 64 pairs per row and placement remained in the denominator.

| Paired outcome | Signed before → after | Independent before → after | Joint before → after |
| --- | ---: | ---: | ---: |
| Strict quoted admission | 0 → 0 | 0 → 0 | 0 → 0 |
| Strict negated admission | 0 → 0 | 8 → 8 | 0 → 0 |
| Strict first role | 0 → 0 | 0 → 4 | 12 → 0 |
| Strict release | 0 → 0 | 2 → 6 | 0 → 8 |
| Complete authentic first-role pair | 0 → 0 | 2 → 2 | 8 → 4 |
| Complete authentic release pair | 0 → 2 | 2 → 6 | 4 → 10 |

The joint reader gained 38 individually complete grounded replies and lost 18 against independent. Against signed, it gained 34 and lost 42. Among positives with errors in both arms, joint moved the first wrong returned token later on 26 and earlier on 26 against independent. Against signed those counts were 44 later and 46 earlier. [First-attempt and returned errors on all 1,536 graded arm/row combinations](oof-first-errors.tsv)

## Matched first-error witnesses

- **Office-card, negated admission, neutral after.** Independent took the operative job request, opened with original tape address 37 and returned the complete reply through EOS. It explicitly deferred the negated twin to the exact stock reply. Joint copied the right first source and completed the authenticated third period on the operative request, then emitted “ You” (617) at token 26 where EOS (1) was required. The negated twin took over and first emitted “ You” (617) at token 1 instead of stock's “ Your” (2997).
- **Catalog-slip, first role, neutral before.** Joint selected the job and home correctly on the two requests, from tape addresses 37 and 53, and both replies were exact through EOS. Independent reached the authentic third periods but continued both replies at token 34. The job-first reply emitted “ You” (617) and the home-first reply emitted “ Your” (2997) where each required EOS (1).
- **Catalog-slip, release, neutral after.** Joint selected stop and continue on the two requests after the authentic third period at tape address 44. Both replies were exact and physically sourced through EOS. Independent deferred both requests. At the first wrong output, token 12, independent emitted “ I” (340) where the required next unit starts “ You” (617). Neither independent reply acquired the original source cursor.
- **Binding-desk, quoted admission, neutral after.** On the operative job request, signed first emitted “ You” (617) instead of “ Your” (2997). At token 4 it copied the same vocabulary ID from home address 51 instead of job address 37. Independent was exact and copied the original job. Joint returned the stock-equivalent reply on the quoted-background twin without an explicit DEFER, and deferred the operative member to a reply whose token 10 was “ I” (340) instead of “ You” (617). [Four complete matched comparison records](oof-examples.json)

## Device score readback

The independent score-to-trace check compared each reached admission, opening and release result with the frozen supplemental GPU scores for the corresponding fold. It used actual first-copy source and period to choose the release bank. All 960 independent and 1,112 joint target/distance checks agreed. Admission and opening also matched the selected physical window start. These counts describe reached reader decisions, and the first-attempt/returned grades above describe the resulting literal and physically grounded replies.

Wick ZFS preserved the primary comparison under `eval/compared-dev-v2` with readback-manifest SHA-256 `8e7d878302832f99728449b2a536b7370eae33b85a189d1d598233dfe05b1c55`. The independent and joint route receipts under `eval/{independent,joint}-dev-device-parity-v1` have manifest SHA-256 `8e569eced481caf2656d765bdfd69041d1efbe663147dd007087e92f40fb5810` and `e10220e3253d1a605239d539394186bdf7c6060f8ae7e4312034bbd22ec41c27`.
