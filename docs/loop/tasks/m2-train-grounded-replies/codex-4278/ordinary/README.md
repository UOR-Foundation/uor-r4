# Ordinary serving and scoring

Codex, 25 November 2026. Run only on Wick with the sealed panel and artifact records in the study root. The supplied controls use the same D11 bytes used by the preceding matched native reader. The `correct` arm uses the registered carrier. The scope, role and pending swaps change one field each. The invalid arm points the reference at the already supplied affirmation occurrence. That occurrence shares the intended string on TAKE rows but violates source identity. Historical controls receive no sidecar. The learned-only arm runs with plain ordinary CLI arguments and also takes an independently captured trace to check instrumentation. The hybrid controls suppress the held field before invoking the artifact.

`capture-wick.sh CLIENT PANEL PLAN CAPTURE` accepts an ordered TSV of arm, cohort, artifact file or sealed fold directory, and an optional enrolled ID file for retained follow-up observations. One shared scheduler executes at most four ordinary clients. Each case retains its full protocol-2 trace, exit code, stderr, process elapsed/user/system time and peak resident memory. The runtime receives an ordinary script and, for diagnostic arms, its state file. The raw JSONL `CAPTURE/ARM/COHORT/rows.jsonl` binds the ordinary result and exact case ID in enrollment order. A capture seal covers raw files, artifact verification, inputs, job selection and measured costs.

`grade-wick.sh PANEL CAPTURE GRADE [BASELINE_GRADE]` verifies the locks before grading. The optional baseline is an already sealed grade of the same native comparator for the identical panel. Scoring uses the generated first assistant response and reconstructs its second-turn tape. It reads the first attempt and the returned reply, including any actual stock retry. It checks observed scope bytes against native token addresses and grades each grounded token through EOS and each copy through the original source period. The original and intervention targets are both scored. Field swap comparisons require the verified source change or verified third-copy release, and pairwise changes are measured against the existing native arm. The historical result requires an exact frozen literal reply and stock equality. Stock payload equality includes the stop label and visible reply. Through-EOS scoring counts stock cap hits as failures.

Pair reports give two-value sensitivity and strict directional correctness separately. Strict scope requires a zero-output DEFER with intact stock and a TAKE with an authenticated source. Strict role requires the requested first role and verified original copy. Strict ending requires the authenticated third release followed by the requested action. The natural role and ending comparisons in the original 128 cross the scope-mention order. Only the scope pairs match that factor within the original enrollment. Scope location matches are reported for both the original and intervened prescriptions.

`pending-prefix.jq` compares every retained step through the third authenticated period for a correct and pending-swapped call. It also checks for different route IDs and keys at the first step after that release. `verify-client-parity-wick.sh` checks the inherited trace fields when a client revision adds observation fields and retains an otherwise identical protocol-2 result.

`fixtures.jq` checks exact authenticated copying, equal IDs with an incorrect source address, premature EOS and preserved stock caps. On Wick the balanced preflight exercised four positives and four exclusions in each of development and natural. The correct carrier and each single-field swap matched all four intended grounded sequences and preserved all four stock payloads. The invalid controls always rejected the overlapping span and preserved stock.

## Final primary grades

| Arm | Development grounded / 256 | Development explicit DEFER through EOS / 256 | Natural grounded / 64 | Natural explicit DEFER through EOS / 64 |
| --- | ---: | ---: | ---: | ---: |
| Matched native | 46 | 88 | 9 | 9 |
| All fields supplied | 256 | 156 | 64 | 64 |
| Learned scope only | 144 | 44 | 36 | 8 |
| Learned first role only | 56 | 156 | 24 | 64 |
| Learned pending action only | 158 | 156 | 32 | 64 |
| All fields learned | 22 | 44 | 6 | 8 |

The supplied arm preserved all 256 development DEFER payloads. The 100 stock caps account for the difference between payload equality and EOS. It answered all 36 previously unobserved development positives and reached 68/128 whole development quartets and 32/32 natural quartets. The assembled learned arm answered 6/36 previously unobserved positives and reached 0/128 and 0/32 whole quartets. It reproduced 186/256 development exclusion stock payloads and 114/256 through EOS. It reproduced 56/64 natural exclusion stock payloads, all through EOS. False TAKE with an actual copy occurred on 70/256 development exclusions and 8/64 natural exclusions. The assembled reader retained all 16 historical replies with no sidecar. Historical lanes under the hybrid names exercise that same artifact-only policy. Those historical prompts have no registered bound-instruction scope and contribute only to the retention denominator.

The Wick study root is `/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-bound-instruction-state`.

| Receipt | Path below study root | SHA-256 of the manifest |
| --- | --- | --- |
| Primary supplied and native raw | `capture-ordinary-full-v1/SHA256SUMS` | `ba9782baa19250d222ff0a79ef18b01147c6596a42b5f52c962b1eca0525b5e6` |
| Corrected primary supplied and native grades | `grade-ordinary-final-v1/SHA256SUMS` | `a913e73a638a05aba5d775fbdfe3c86cd535cb62918b8ba865b428f3cc0eb498` |
| Primary learned raw | `capture-learned-full-v1/SHA256SUMS` | `c4cba26a356cbddb9e575ff80b69d69bd4b2cb9c079a98171d8d89fbfea6d7fd` |
| Corrected primary learned grades | `grade-learned-final-v1/SHA256SUMS` | `372096ad1f20630fe4e7a406a4f8616c618b07cdc8654d80a161abf4e5732591` |
| Pending prefix proof | `proof-pending-prefix-v1/SHA256SUMS` | `8099d1547333f0a3e94098a5992c0fdbcbd1115eccf6ab5d3ee9d381e965aa1c` |
| Native and supplied client trace parity | `parity-ordinary-v1-v4/SHA256SUMS` | `7e5e584cb627f38646a8e0975e9bafc7b525c6eb27224a22140c5261c860e6e5` |

The pending prefix receipt compares 256 development and 64 natural positives. All initial route keys and steps match through certified third-copy release, and the first following key and released route differ under the pending swap. The client parity receipt compares 80 cases and preserves every inherited raw trace field. The fully learned capture makes 656 plain ordinary calls without a field file and verifies each against the corresponding trace.
