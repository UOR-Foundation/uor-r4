# The first job connector under the two declaration orders

Codex independent raw trace, 24 November 2026. The signed #4255 client emitted the
wrong connector on **64/64 home-first cases on both attempts** of the new panel.
The matching job-first cases emitted the correct token on all 64 cases on both
attempts. The first effective difference was at offset 1, when the identical
emitted token ` job` carried a different source address. Every home-first winning
row already contained a usable read of the original declaration's ` is`.

The comparison matches action, wording family and job/home tuple across the two
declaration orders. The terminal question, previously generated assistant IDs,
assistant framing IDs `[201,35,560,652,714,28]`, opening marker, acquired form
1223 and selected form list `[907,178,123,67,33,9]` agreed in all 64 matches.
The table shows the two ordered
home-stop cases for pink velvet upholsterer and pink cedar terrace. Addresses
are absolute token positions in each real second-turn tape.

| Offset | Job declaration first | Home declaration first |
|---:|---|---|
| 0 | Both attempts emit literal ` Your` (2997) with no source. Own form 178 on first and empty own form 9 on retry. Cursor unset. | Same |
| 1 | Own form 9 emits literal ` job` (1541). The best copying match for that same ID attaches question ` job` at 139, from pointer `(back 7, ahead 0)` on both attempts. | Own form 9 emits the same literal. The higher-ranked equal-ID copying match attaches declaration ` job` at 51, from pointer `(back 8, ahead 1)` on both attempts. |
| 2, first | History is unchanged across order, but cursor 139 supplies the question-mark tail 33. Own form 33 selects `Pointer(back 13, ahead 0)` to question ` is` (435) at 133. A wide pointer to original ` is` at 36 is also available. | Cursor 51 supplies the ` is` tail 435. Own form 33 selects the narrow `Pointer(back 7, ahead 1, before 1541)` to token 259, the first piece of ` title` in “The label reads: Your job title goes here,” at 89. |
| 2, retry | With the question cursor still at 139, empty own form 33 holds the same narrow proposal to 259 at 89. Pair agreement retargets that proposal to original ` is` (435) at 36 and the ordinary cursor becomes pending at that connector. | Empty own form 33 holds the same narrow proposal to 259 at 89. Pair agreement requires the carried cursor at the terminal question's job anchor and cannot retarget cursor 51. The emitted pointer remains at 89. |

In the home-first own row, the narrow pointer at slot 1, the wide pointer at
slot 2 and `Next` at slot 3 each have 623 right and zero wrong. Both the wide
pointer and `Next` resolve to original ` is` at 52. The earlier narrow slot wins
the exact standing tie and its physical occurrence is accepted by the ordinary
cursor as a connector. A literal 435 and the lower table's 435 are additional
candidates. The lower copy also proposes 259 at the label address. None of
those lower proposals selects the emitted address here.

The order changed the live address attached to an already correct ` job`. That
changed the own-row tail and whether pair agreement could retarget the next
pointer. The observed failure comes from the selection among available
candidates and the current retargeting condition. No read override was used in
this trace.

## Cross-arm readback

All four candidate arms matched the signed anchor on the first three steps of
both attempts for every one of the 128 fresh scripts. The comparison includes
the actual earlier assistant IDs, held forms, row slot candidates and their
addresses, selected route and source, emitted IDs, and cursor transition.
Each arm has 64/64 home-first cases with the original ` is` still available in
the winning row and the narrow pointer selecting the later label address.
The action studied after home release did not change the first job connector.

## Archived comparison

On the #4255 independent opening study, all 48 matched declaration-order
comparisons first diverged in the same address attachment at offset 1, on each
attempt. Original ` is` was available in the winning row in every home-first case.
Narrow slot 1 read an instruction continuation for every home-first reply. The
actual IDs were 16 (`.`) in 4, 315 (` in`) in 4, 356 (` on`) in 4, 527
(` would`) in 16, 602 (` again`) in 8 and 3451 (` question`) in 12, identically
distributed across both attempts. On the new panel, the shared competing label
supplies the later eligible occurrence on every home-first case. The wrong
address follows the live prompt; the corpus does not imply a single universal
wrong token.

## Trace provenance

The read-only extractor and grouper are [trace.jq](trace.jq) and
[summarize.jq](summarize.jq). Per-case records and summaries are retained on Wick
under `/mnt/plexpool/uor-r4-corpus/runs/20261124-codex-homereleaseaction/connector`.
The archived run used `20261124-codex-homeentryretry-independent/raw/fresh-both`,
with signed raw manifest `17797b4c71555430c0050ba85e28d771c6f278faea2b6af9ef7cb9e58d439106`
and raw JSONL `91d48a7dbac6b7c3f9dbb92dccc6e07b41a3914ffd78c5a195a9061f3cc432cc`.
The new signed anchor used `panel/anchor-fresh`, with verified raw manifest
`d3538eaefa515784105e3c5bc9d338b23db8f1d82b7609d1fba75347cedd376e`
and raw JSONL `fd3a263bfbbbc92883f557121bcb1bc67a580e29f5bc6bc81bb14ac64c5da0e3`.
The representative IDs are `bfa63a6b3846da98f34c0c98ac5f937d576b706da5a2dc7d8e420bb94f7e63d6`
and `a54721f9afeff95aaa03388148beb6d07b02b173c837a7647aed078bcfc00144`.
The word IDs, saved ranking and layout come from the signed ordinary client's
[row selection](../../../../../../crates/uor-r4-discrete/src/conjunction.rs),
[trace and agreement code](../../../../../../crates/uor-r4-discrete/src/conjunction/ordinary.rs)
and [cursor](../../../../../../crates/uor-r4-discrete/src/conjunction/ordinary_cursor.rs).
