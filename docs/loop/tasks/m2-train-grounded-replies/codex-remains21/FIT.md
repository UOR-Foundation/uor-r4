# [codex] Independent remaining-request form review

**FIT PASS** for the presealed Wick serving diagnostic. The frozen D11 model, tokenized prompt and assistant history, supplied copy entry, combined copy through the actual period, release cursor, retry, ladder and native EOS remain the same across all arms until the registered decision. A native form can answer at that decision only if its exact stored row and a qualifying slot resolve at the existing coordinates. The home arm consults form 1553 for that single decision. The nothing arm excludes non-EOS slots from native ranking, and it leaves the native ladder available if no form answers. Later lookups return to the original promoted list.

The earlier release test reproduced a job answer up to its period and found that cursor clearing did not change any retained reply across its fresh cohort. Substituting EOS improved exact stop replies and removed the possibility of a continuation at that decision. This unit asks whether eligible rows in the frozen artifact can implement conditional stopping and continuation without substituting a token. A positive can localize useful support to those native forms. A null limits this encoding at the decision coordinates tested. M2 still requires a trained native student to pass its registered reply panels and demonstrate the D85 bit-identical train/serve path.

The writer packet carries the reached IDs, ordinary reply IDs, actual prompt, role and calibrated job entry. The presealed manifest carries the expected reply text and the stop/continue mapping. The phase boundary is the token immediately after the first period. Exact scoring includes the expected terminal EOS, with both sentences and EOS required for continuation. The independent grade checks the raw state names and correct/swap mapping and recomputes the first wrong token, boundary, full text, EOS and pair coverage.

## Checked before dispatch

The final writer package verified against `results/preflight-package.sha256` (SHA-256 `139cc90ceb9311584d5ff27e7310f9b57790b49890b2bee4d8bf9d96c09dacc2`). The historical all-arm run and clean build output were byte-identical. The historical baseline matched every original pass and native word on three cohorts.

| Frozen cohort | Reached rows | Baseline passes | Discarded retries |
|---|---:|---:|---:|
| Earlier combined comparison | 65 | 110 | 45 |
| Previous paired comparison | 102 | 160 | 58 |
| Previous release cohort | 128 | 256 | 128 |

The independent audit checked all 110 passes per arm on the first cohort. Each arm reached 90 copied-period decisions. The baseline selected 58 form rows and used the ladder 32 times. In the nothing arm, 54 actual frozen D11 form rows emitted EOS, including 30 under form 9 and 24 under form 1223. The other 36 used the ladder. The home arm used the ladder on all 90, which leaves actual-artifact home selection unobserved in that historical cohort. The 43 passing native runtime tests include finite controls that select EOS and form 1553 at the same non-form coordinates and restore the global form selection on the following step. A separate finite case rejects a below-threshold EOS entry and demonstrates native ladder fallback for screened and absent form rows. The finite controls use constructed rows. They establish that both native paths are reachable given suitable rows.

The primary capture passed its preseal and capture checksums. The manifest SHA-256 is `a5f192c0fd78bfab395913da94aa2e717f77c3dd71d1c49a9a0b6486b531843b`. The writer input SHA-256 is `3446e00d7cb5f73fd4daa36bb9ae09587ef023dac5f565504a1434729292ad30`. The input schema has 128 reached rows and excludes grading fields.

The independent receipts under the Wick run's `audit/` directory are `historical.json` (`49326ac05e5d2133f470c7bc8ec981057606f81febdb043f1fe0f649e41b3844`), `previous-paired-baseline.json` (`0e66a5e65c8f443e9ed6b359922ec8972d179eaca13e0bae1663f630f76e3e1d`) and `release21-baseline.json` (`0c13c8f16f0414b0387f8d333485af9352be92ffef6a303767b47fe7f81d761f`).

## Independent fresh audit

The fresh prediction and clean rebuild prediction were byte-identical (SHA-256 `b233dc5d2e9f09d6c6e90566b106daa09a1506dc3b6202e48548a31c7018d804`). The audit matched every baseline step to the prior release executable and checked 256 passes per state, including 128 discarded retries per state. It verified all 128 captured assistant histories and dispatches directly against the sealed records and matched the numeric grades through EOS. Across 64 reached pairs, no retained reply or pair was exact.

On the familiar endings, the discarded first pass already carried a missed-read flag on arrival at the release lookup. Five frozen rows were present at each of the 64 decisions. The baseline selected form 1223 with token 617, and the nothing state selected EOS from form 1223. The home state fell through to the ladder. None of those 64 cases reached the release decision on their retained retry. On the remaining 64 cases, the discarded and retained passes reached the decision and found zero present rows across their consulted addresses. Each retained decision used ladder token 201 in all three states. For all 32 pairs with retained releases, the exact proposal words, token and concrete source agreed within the pair in each state. The original promoted list lacked form 1553 at all fresh release decisions. That form was absent at every consulted home-arm address.

The audit rejected deliberate corruptions to the lookup cursor, arming flag, candidate eligibility, one-decision home form list and an earlier proposal word in a discarded historical pass. The same unmodified fixture passed.

| Independent receipt in Wick `audit/` | SHA-256 |
|---|---|
| `fresh-causal.json` | `aebf891342fb4a37d09ed0706f795e4cd666de12150841c974c3f51fe6a70fd3` |
| `fresh-graded-with-history.json` | `063a757cba2deb82df7717d298c9ee6c6332e580afa63ef037186e7fcfbe5eb1` |
| `fresh-dispositions.json` | `fb72aa67deaa82461cb6f4a0743aa4a25b83a193e62cd986c77351fb6e01aee5` |
| `native-positive-audit.json` | `d4efd153bdb58e9cebbad9c9987e9f20e83bfde42ce79323b26c2db1348ee53a` |

[Audit commands and field checks](../../../../labs/question-causal-state/remaining-audit/README.md)
