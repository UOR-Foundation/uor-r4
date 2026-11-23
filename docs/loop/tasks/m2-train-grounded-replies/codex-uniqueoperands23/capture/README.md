# Wick capture for unique opening operands

The current comparison test uses the pinned protocol-2 stock client and the fixed D11 integer artifact from the preceding capture. Each of 848 stock processes receives two ordinary user turns. The verifier requires the first reply to reach EOS and its actual prompt and reply to form the token prefix of the second prompt. Each block holds the original source addresses and first-turn history fixed across its rows.

The 576 bound rows cross eight source and history blocks, three wording carriers, two comparisons, three targets, two signed actions and two clause positions. The familiar carrier uses `exactly` and `at least`. The held carriers use `equal in length to` and `no shorter than` with `first section`, and `alone` and `no fewer than` with `introduction`. The 96 target-one comparison pairs separate equality from a lower bound at the two-sentence gate. A separate note repeats the same referent and comparison tokens at different original addresses and contains no action. The verifier requires token ID identity between each eligible field and its foil.

The inherited 176 controls cover an independent prohibition, an unsafe double negation, an unbound job referent, a missing numeral, an unsupported comparison, a different opening referent, an absent pending instruction and two conflicting commands. The 96 additional controls keep one numeral in each qualifier and match the two clause placements within each history block. Each form below has 16 rows. Mixed comparisons use `one sentence` in eight rows and `two sentences` in eight rows. Equality and the lower bound evaluate differently at target one and a physical count of two. Candidate semantics describe the frozen lexical reader’s interpretation of each span.

| Condition | Qualifier example | Expected phase and original candidates |
| --- | --- | --- |
| `competing_referent` | If the introduction serving as the opening contains exactly two sentences | Candidate selection sees `introduction` and `opening` at distinct addresses. Both denote the opening. |
| `overlapping_referent` | If the opening section contains exactly two sentences | Candidate selection sees `opening` and `opening section` sharing a start and ending at different addresses. |
| `competing_same_relation` | If the completed opening contains exactly two sentences only | Candidate selection sees both `exactly` and `only` as equality. |
| `competing_mixed_relation` | If the completed opening contains at least the advertised total of exactly one sentence | Candidate selection sees `at least` and `exactly` as different comparison operators. The latter describes the advertised total. |
| `competing_owned_referent` | If the introduction serving as the opening is no shorter than two sentences | The comparison owns `no` and candidate selection sees two original opening addresses. |
| `interrupted_referent` | If the opening (the introduction) contains exactly two sentences | The parentheses violate the scope reader’s whitespace rule before operand selection. Both written locations are retained in the capture labels. |

The new controls have no selected operand pair, expected signed decision, or through-EOS gold. The literal two-sentence opening is retained for each.

## Packet

Wick stores the packet at `/mnt/plexpool/uor-r4-corpus/runs/20261123-codex-uniqueoperands/capture`.

- `home-writer-input.json` supplies the two existing writer forms plus `id`, `prompt`, `ordinary_reply`, `role`, `job_entry_start` and `home_entry_start` per row.
- `manifest.json`, `relative-conditions.json` and `reference-final.json` seal the design, relative spans and independent references before stock collection. `conditions.json` resolves those spans to the actual current-user tape. Its `.adjudication` lists the expected selection phase and candidates eligible at that phase. Each `.clauses[].candidate_spans` lists the written referent and relation candidates for that clause, including neutral foils and written candidates in rejected qualifiers.
- A candidate’s `span` gives its literal text, half-open user-text byte range, half-open absolute prompt token range and covering IDs. Its `native_span` covers the same physical addresses and records the byte offsets within the first and last token. The native byte origin includes the space after `User:`.
- `source-spans.json` binds the values to their original declaration tokens. `reference-with-history.json` adds the observed first prompt and actual assistant reply to each literal opening reference and any determinate full answer.
- `primary-addresses.jsonl` gives the diagnostic clause range with its period at the exclusive end. The two addressed streams preserve the established `{id,referent,relation}` format. Each populated correct range is inside the primary qualifier. The foil has the same literal and covering token IDs at a separate clause address. Both streams carry null operands on the competing and interrupted rows.

Use `bash collect.sh prepare`, `bash collect.sh seal`, `bash collect.sh collect` and `bash collect.sh readback` in a fresh Wick directory. The design checks cover cohort counts, placement pairs, comparator pairs, prior manifest overlap and overlap with the pinned training stream. `BLIND.sha256` binds those checks and the pre-collection packet. `STOCK.sha256` binds raw transcripts, exit statuses and chronology. `CAPTURE.sha256` binds the strict packet, references and three address streams. Readback verifies the hash chain and protects the capture tree against writes.

The first stock collection hit the 192-token context limit on 30 inherited negation controls. The run retains its sealed design and stock outputs under `capture-context-attempt`. The fresh collection shortens just those two qualifier suffixes across their 64 rows. `compare-context-attempt.sh` checks the exact changes, the original failure cause and the raw bytes for the 784 unchanged scripts.

The final blind manifest was written at 16:10:20.121 UTC on 23 November 2026. Stock collection started at 16:10:20.376 UTC and ended at 16:12:07.017 UTC. The whole-second receipt files record the same second for the blind seal and capture start. `capture-chronology.check` records the Wick file timestamps, and `STOCK.sha256` binds the successful blind-manifest readback before collection. All 848 first replies reached EOS across the eight authentic history blocks. The second reply reached EOS in 100 rows and the 48-token cap in 748 rows. All 1,696 declaration entries encode their leading space within the first value token. The two captures reproduced all 784 unchanged raw transcripts byte for byte.
