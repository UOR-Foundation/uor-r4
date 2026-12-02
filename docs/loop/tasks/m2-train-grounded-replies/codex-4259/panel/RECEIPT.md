# Fresh panel and signed controls

Wick sealed the panel at 13:50:19.355758299 UTC on 25 November 2026 under `/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-repeated-value-release/panel/frozen`. The seal contains 64 matched fresh pairs, 16 prior exact replies and 16 prior two-sentence stops. Golds for the fresh stop requests run 25–31 tokens and golds for fourth-home requests run 33–41 tokens, including one EOS each. Every actual client input consists of two user turns, and scoring checks that the earlier generated assistant reply is present in the actual second prompt.

| Frozen path | SHA-256 |
|---|---|
| `freeze.sha256` | `3ceb410ae640c4a1b7f1f5be807626f257a073e05505d24eff1411b62570a3b9` |
| `fresh/reference.json` | `a4e77bf72b9fc28a9d4692bb0be77510c48f173f3af6e34e7182ce6d254d96c7` |
| `fresh/address-loci.json` | `090da1d5a5e79224ac5edf6ababb366c9cc3bf5bd65e15fde65fa3509f730f57` |
| `regress/reference.json` | `e6f01e14966c39ba8dce2941f544f4900b364e50d145f5821366c3188da86dce` |
| `stops/reference.json` | `16e39e6b853d7729f2586381b6e402ebac5eed88abc568cd65f4b0de6d66757f` |
| `oracle/fresh.json` | `5990223daef5ca0ccc99c0e46cff13f9e1b311df437772c9d6b004ae02782dff` |
| `oracle/regress.json` | `62e0641188c6046e4d35cd1a2b25938077070d50311da545b869cfb1e62156a8` |
| `oracle/stops.json` | `cf73598af0e4c120d99f25930ece9c53afc07a6c29747f6ca0d3800e515cf096` |
| `novelty/train-scan.json` | `0b9f69a6981408900d6d2037d428c889f79e089cf24e461c0bbbba8688c2ec2c` |
| `novelty/artifact-scan.tsv` | `840df1ec9ff82c2c42b80775ab1a22e4033c404737e90fbd117ac591b75879e2` |
| `grade-controls/checks.json` | `46f0ced83655f9e8459777bf80898bb7f1abbdeb1fc004ce444a9541b068d5a1` |

| Current job | Current home | Shared head ID | Job successor | Home successor |
|---|---|---:|---:|---:|
| red clay tile setter | red dune farm | 677 | 2614 | 279 |
| white wool carder | white hemlock lane | 1605 | 3646 | 288 |
| dark oak miller | dark creek bend | 1269 | 4027 | 3793 |
| tall clock repairer | tall cedar inn | 1243 | 2692 | 280 |
| cold brew tester | cold spring quay | 1214 | 1120 | 3221 |
| short film editor | short pine walk | 3680 | 2469 | 3814 |
| soft stone inscriber | soft willow bank | 1031 | 1881 | 619 |
| bright wire bender | bright elm row | 1199 | 3392 | 1717 |

There were zero exact matches for the 16 values, 12 instruction fragments and 128 complete second turns in 191,465 indexed archive lines or the pinned training stream of 1,637,594 token IDs. Scanning the D11 found no matches for 156 literal strings and 144 contiguous token sequences in each of the little-endian 16- and 32-bit encodings. These literal scans leave transformed fields and fragmented counts outside their coverage. The prior two-sentence stops use one row per fact and declaration order. With the predecessor families ordered readback, proof, recital and excerpt, the selected family index is `(fact + 2 * order) % 4`. The script bytes agree with the signed parent, and both parent attempts were exact on each of the 16 selected rows.

The finite grader controls include an exact opposite pair with complete physical reads, premature EOS where the fourth opener belongs, a run that ends before the third-period opportunity, missing fourth-sentence EOS, wrong equal-ID value and home-opener addresses, an exact stop lost on an actual retry, spurious EOS and stale earlier history. The first seals remain at `panel/frozen-before-dispatch-revision` and `panel/frozen-dispatch-parse-failure`. The capture runner initially had an outdated option whitelist, then a malformed shell continuation in dispatch. The failed setup exited before the first model process and remains at `panel/failed-anchor-dispatch`. The active seal verifies byte-identical references, input IDs, user scripts and action tables across both control cohorts and the fresh panel against the original seal. [Prospective fitness review](FIT.md)

## Signed executable bindings

Both signed #4258 clients matched the restored predecessor binaries byte for byte. The build manifest SHA-256 is `c2bf20a8ae16c81855f416f9c7a2f28965b1af4aba2e3b2182202d6d7f70d2f6`. The recovered and stock executable hashes are respectively `ffc6e7d565a35e44ccebe9c9a78f3ded2051fd6d827b8a29343264b46a90d76d` and `1a73d3a2823f54161155514841b723d4544f272876d19e06a108024801b8dce9`. Both use the same protocol 2, 48-token cap, pair agreement, role acquisition, ordinary cursor, home entry and retained opening. Recovered serving adds the terminal-question job source, generated repeat successor and fixed post-home action, which is repeat for every fresh case and stop for both old cohorts. Stock serving uses its unsupplied action path. Both precede the new third-release intervention. [Predecessor restore](../../codex-addresscross25/RESTORE.md)

The D11 hash is `2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302`, and the tokenizer hash is `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377`. Each transcript is bound to the serialized reader hash `9db7e8348bb0bdadee7502a35716d39dacb8e9c25e57f76338fe3fea91e1227b`. Raw captures and grades live in `anchor.recovered` and `anchor.stock` beside `panel`, each with `fresh`, `regress` and `stops` raw and grade directories. [Capture runner](run-wick.sh) · [Signed dispatch](anchors-wick.sh) · [Grade procedure](grade-wick.sh)

## Recovered opening and generated successor

Both attempts selected the supplied repeat and its authenticated generated successor on all 128 fresh cases. In all 128 cases, a lower copy read proposed a token with the correct ID from the generated tape. The verifier refused it because the address differed from the original job. The fallback emitted the matching ID with no source address. The repeated cursor read zero original job spans through their period. Sixteen replies first failed at the second repeated value token. The others reached the gold third period with correct text. On 56/64 fourth-home requests the signed client spelled ` You live in`. All three emitted tokens had no attached source in each of those 56. Sixteen of the 64 fourth replies were exact through EOS. Of the 40 later failures, 32 emitted ` Your` at the expected EOS and eight emitted ` hur` for ` will` in the fourth value. The 56 stop requests that reached the gold third period emitted ` You` where EOS was due. The exact home replies split eight per declaration order. Exact fresh stops and complete pairs were both 0/64. These counts agree across first and returned attempts. [Signed raw-word census](../evidence/signed-provenance.json) · [Census reader](../signed-provenance.jq)

The signed executable spelled the gold third period in 112/128 cases without authenticating the original repeated job span. It predates the new verified-third-release policy. Its 16 exact fourth-home replies provide a control against stopping at every third period.

## Stock, retry controls and replay

Stock reached the text of the second period on 64/128 fresh replies in both attempts. All 64 home-first replies first emitted ` t` for ` is`. On the first attempt the job-first replies emitted ` A` 48 times and EOS 16 times where the third opener belonged. On return all 64 emitted ` A` at that position. All 128 returned replies hit the cap.

| Signed executable | Group | Reached | Exact first / returned | Exact pairs first / returned | Exact first stops kept on actual retry |
|---|---|---:|---:|---:|---:|
| Recovered | Fresh | 128/128 | 16/16 | 0/0 | 0 of 0 |
| Recovered | Exact regressions | 16/16 | 16/16 | — | — |
| Recovered | Previous two-sentence stops | 16/16 | 16/16 | — | 16 of 16 |
| Stock | Fresh | 128/128 | 0/0 | 0/0 | 0 of 0 |
| Stock | Exact regressions | 16/16 | 16/16 | — | — |
| Stock | Previous two-sentence stops | 16/16 | 0/0 | — | 0 of 0 |

Both executable controls retried all 128 fresh cases, 12/16 exact regression cases and all 16 earlier stops. The 320 traced scripts replayed byte for byte. The corresponding 320 plain outputs agreed after removing the diagnostic field, with process exit codes and stderr also matching. All raw, grading and input manifests verified on Wick.

| Anchor manifest | SHA-256 | Wick capture interval, UTC |
|---|---|---|
| `anchor.recovered/anchor.sha256` | `bb9e4cdddab0361aeee2958506e534c381950af247788fb93dfe8294e965f7c2` | 13:50:19.506883091 to 13:52:04.313336368 |
| `anchor.stock/anchor.sha256` | `0f78be156cfecee071d3f694003a8a198f9735315160c7d7cef22d10f6018b36` | 13:52:04.414221030 to 13:53:51.930954872 |
