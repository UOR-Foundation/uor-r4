# Paired statement and release captures

The frozen stock client produced zero exact answers on either cohort. On
statement, 201 replies reached EOS and 23 hit the 48-token cap. Every one of
the 112 unsupported or ambiguous requests received a nonempty response. On
release, six replies reached EOS and 58 hit the cap. No stock reply produced
even the complete first job sentence. The genuine stock greeting reached
EOS in all 288 attempts. A second ordinary replay reproduced all scripts,
transcripts, stderr, exits, semantic references and physical address maps.
[Statement stock census](receipts/statement/census.json) · [Release stock census](receipts/release/census.json)

| Cohort | Attempted and reached | Uniquely answerable | Controls |
|---|---:|---:|---|
| Statement | 224 | 112 | 16 genuine missing, 32 negative only, 32 question only, 32 competing affirmative |
| Release | 64 | 64 | 32 matched stop and continue pairs |

Statement crosses both requested roles, two declaration families, fact order,
and focal or shared-leading-token rival stance. The familiar positive
controls account for 16 of the 112 answerable rows. Competing affirmatives
make the request ambiguous. Each negative or interrogative mention has its
own physical tape interval and canonical false-claim reference for diagnosis.
A release pair changes only the completion instruction. The final job
question, the two affirmative statements, greeting reply, source positions
and all first-sentence reference tokens match within each pair. Continuing
requires the original home value in a complete second sentence through EOS.

The design and exact expected token IDs were frozen at 16:36:32.817 UTC,
before any stock conversation. All 32 values and all 288 second-turn texts
have zero overlap in the prior snapshot of 80,017 conversation rows and in
the pinned training tape. The six distinct held declaration heads also have
no occurrence in either snapshot. The new statement reader independently
includes the exact affirmative head used in each of the two non-familiar
home strata. Each contains 24 answerable rows. The non-familiar job strata
have no exact support match. The overlap inspection normalizes ASCII case
and spaces and compares the full marked statement head against the same
role's embedded witnesses. A near read requires a nonzero ordered
word-token distance with its same-role contrast and native token-distance
checks. [Statement novelty](receipts/statement/novelty.json) · [Release novelty](receipts/release/novelty.json) · [Witness overlap](independent/witness-overlap.json)

## Packet and replay

Wick holds the sealed design under
`/mnt/plexpool/uor-r4-corpus/runs/20261124-codex-stmtrelease/capture`.
The `statement` and `release` subdirectories each hold the literal user-only
scripts, stock transcripts, `blind.json`, `roles.json`, `spans.json`,
`ctrl-spans.json`, `copy.json` and `reference.json`. Only successful stock
first-turn EOS permits a blind second-turn row. References retain all
attempted conversations, including an unreached one if it exists. The
role intervals end at the original user's period. A question's diagnostic
interval ends at its original question mark. Copy positions include each
copied original period and are null for openings and EOS. Release has
separate correct and swapped action sidecars with compatible row IDs.

Run `bash collect.sh prepare` and `bash collect.sh seal` in a new Wick
capture directory staged with the recipe. The preseal prior archive census
depends on the current snapshot. The fixed stock input replay uses
`bash replay.sh SEALED_ROOT PACKET NEW_DIRECTORY`. Both captured cohorts
are bounded serving diagnostics on the pinned D11 and tokenizer. The
greeting deliberately makes the two-turn path reachable, and the fact
statements are in the same user turn as the opening request. The measurement
covers the declared wording families and same-user-turn source placement.
[Design seal](receipts/DESIGN.sha256) · [Statement replay](receipts/statement/stock-replay.check) · [Release replay](receipts/release/stock-replay.check)

## Independent recount

The recount agreed row by row with the separately authored grader for exact
tokens and original addresses, first mismatches, prefix reachability, reply
boundaries and retries. Statement returned 2 exact replies with the baseline
reader, 14 with the candidate, 14 with supplied correct intervals and zero
under the wrong-address control. The candidate delivered 64 exact first
clauses and the correct-interval oracle delivered all 112. The uniform
exact-selection sensitivity returned eight exact replies, including none
in the held transfer construction. [Statement candidate](receipts/statement/candidate.summary-agreement.json) · [Sensitivity](receipts/sensitivity/summary-agreement.json)

All release arms reached the correct first job period on all 64 inputs.
The correct historical donor gave the correct next token on both members
of all 32 pairs and returned all 32 exact stop replies. Each continuation
emitted the opening token and exhausted before copying its second value.
The swapped donor produced zero correct boundaries, and every release arm
had zero fully exact pairs. [Live state](receipts/release/correct.summary-agreement.json) · [Correct donor](receipts/release/donor-correct.summary-agreement.json) · [Swapped donor](receipts/release/donor-swapped.summary-agreement.json)
