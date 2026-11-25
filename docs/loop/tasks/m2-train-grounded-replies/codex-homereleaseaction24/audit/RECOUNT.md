# Independent recount from ordinary client records

Codex, 25 November 2026. The [recount](recount.jq) reads the sealed targets and
ordinary client JSONL directly. It reconstructs first-pass IDs from the emitted
step words and checks the returned IDs and final EOS against the actual result.
It verifies the first generated reply in the second prompt and grades the two
attempts independently. The [physical source trace](../connector/TRACE.md)
uses the same raw data and keeps candidate addresses separate from selected
addresses.

The signed anchor and native candidate match in both raw replay modes and in
plain serving for all 148 issued scripts. The signed arm's 64 fresh stops
contained zero exact first stops to preserve. The separate historical
denominator supplies four known exact first stops with real retries.

## Fresh replies

All 128 conversations reached the second user turn and retried in every arm.
The home period was physically read under a correct text prefix on 64 of the
128 replies in each attempt of every arm. All 64 releases were job-first.
The table counts exact first stops over 64 requested stops, and reports
survival only among those exact first stops that actually retried.

| Arm | First / returned exact stops | First exact stops kept on real retry | First / returned EOS | Complete opposite pairs, both phases | First + retry steps |
|---|---:|---:|---:|---:|---:|
| Native | 0 / 0 | 0 of 0 | 9 / 0 | 0 of 64 | 6,073 + 6,144 |
| Wording | 8 / 8 | 8 of 8 | 17 / 8 | 0 of 64 | 5,645 + 5,716 |
| Correct supplied action | 32 / 32 | 32 of 32 | 40 / 32 | 0 of 64 | 4,376 + 4,432 |
| Swapped supplied action | 0 / 0 | 0 of 0 | 40 / 32 | 0 of 64 | 4,376 + 4,432 |

The wording policy selected the intended action at all 16 releases in the
ordered family on each attempt. It abstained on each of the 48 releases in
the three other families. The correct supplied control selected and emitted
32 EOS tokens and 32 authenticated job openers at each attempt's releases.
All 32 of those continuations exhausted the reader at the first step after
the opener and omitted ` job` ID 1541 in both attempts.
The swapped control selected the opposite action on all 64 eligible cases
on both attempts. Its 32 requested repeats with verified release ended on
the other member's exact stop through EOS. Its 32 corresponding requested
stops emitted the repeated job opener instead.

## Historical stops and regressions

The historical cohort's four lime stops actually retried in each arm. Native
kept zero of four exact first stops. Wording kept two of four and abstained on
the other two. Correct supplied action kept all four. The swapped arm replaced
all four first stops with an opening, yielding zero first exact stops and
zero returned exact stops. All 16 regression conversations stayed exact
first and returned in all four arms, with 12 actual retries per arm.

## Example at the physical release

In the ordered-prompt pair for pink velvet upholsterer and pink cedar terrace,
both members copied home from addresses 56 through 63 on both attempts. The
native read at offset 25 emitted ID 439, ` A` from the following note at 64.
The first-pass ladder chose that address, while the retry selected typed
`Next` to 64. The wording stop selected and emitted EOS ID 1 at 25. The paired
wording repeat selected and emitted ID 2997 (` Your`) at 25, using generated
job opener address 152. At offset 26 it lacked the expected ID 1541 (` job`)
and exhausted the ordinary reader. The recorded sequence has neither an
emitted ID nor a selected address at 26. These outcomes held in both attempts.
The case IDs are
`bfa63a6b3846da98f34c0c98ac5f937d576b706da5a2dc7d8e420bb94f7e63d6` and
`3c48a1fdb2b5579351927b543f392ae6c5ba004b48fac4577b12d73e5043548a`.

## Provenance

The independent [arm wrapper](recount-arm.sh) verifies the panel, raw stream,
runtime and replay manifests before scoring. Wick retains arm-level counts
and compact per-case records under
`/mnt/plexpool/uor-r4-corpus/runs/20261124-codex-homereleaseaction/review`.
The wrapper and [summary rules](summarize.jq) also passed the supplied finite
replay fixtures. The equal-ID wrong opener leaves the text exact while the
independent generated-source count drops from one to zero. An EOS-terminated
reply equal to the other member's expected output counts as that wrong opposite
reply and does not complete the pair.

The finite executable control uses the actual ordinary reader with a small
saved image. It produces a complete stop and repeat pair through EOS in both
attempts and checks the reload and plain/trace replay. [Finite control](../../../../../../crates/uor-r4-discrete/src/conjunction/ordinary_handoff.rs)
