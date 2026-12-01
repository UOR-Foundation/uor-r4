# Independent ordinary FIT addendum for client v2 and cases v5

**FIT for local ordinary capture.** This addendum satisfies the manifest condition in [FIT-ORDINARY.md](FIT-ORDINARY.md) for the identities below. The earlier FIT and excluded client and case versions are preserved.

I verified every member of cases-v5 on Wick and checked the v2 client and source hashes against the Wick manifest. The stored v2 host fixture log passed 5/5. I independently compared the typed case rows to v3. Removing the revised coherent-wrong object leaves all 178 old rows identical. All 178 coherent-wrong ranges lie inside their own original source passage and have an emitted first ID different from the original gold first ID. The mismatch arms still contain 131 distinct occurrences and 47 altered bounds at the same occurrence. One distinct occurrence shares the full source ID vector. The schedule covers 1,780 primary observations plus eight censoring checks across both endpoints. The two capped cases are direct row 1 (71 copied IDs) and whole-token-emission row 6 (51 copied IDs), each at copy length and one below.

The updated client captures the active native proposal immediately before each commit and records it in the same order as the committed IDs. A disagreement counts an override on the observed intervened history. Proposals after a supplied commit are conditional on that supplied history. A capped final displayed token has no subsequent feedback transition or free election.

## Verified SHA-256 identities

| File | SHA-256 |
|---|---|
| Wick release `uor-chat` | `ae4d775a2f8ca25a1b71ae86cbd9fd1f778dcb206622e34f826289f078c05835` |
| `uor-chat-butterfly-v3.rs` | `ef437383327c7a7f14a4a59aec9cd59aaca6488d6f312f5ec6c44f6ef7c190e2` |
| `uor-chat-butterfly-v3-source.rs` | `4d5fc95d844a7c5dd57b8ab840e1df0b8273d18160034a37feeadf2da9c885b7` |
| cases-v5 `members.sha256` | `d1ef1ff29a08c4b77831017c17268c8ee0e80931cb0e23514a2a8ed73d08fae7` |
| cases-v5 `cases.jsonl` | `c62d6aa3fc9f0943a31d59a8389f46aa4b40c0dde1af81f4753d8e3b13c17d81` |
| `ordinary/dispatch.sh` | `dc3848d954903d4ff14f8d03f804f687f904c1a25f1e4534cc72581ef0af95ef` |
| `ordinary/prepare.rs` | `a6b0c24716f8fde63e19dfb82e62a6cd1ece8700c1535624abe722cadbc4d519` |
| `ordinary/prepare.sh` | `768e1a17829f530f7b45684d565ca20d464f39d2736913855b31d02a06ad24ff` |
| Reviewed `ordinary/grade.rs` | `b114c4d07a1f50516e67a35c3d207dc659b0bc0724e3e1b362a646bee22f0af2` |

## First-wrong offsets and device agreement

Grade full original IDs, including appended EOS/BOS markers in the trace. Report the zero-based position of a real differing ID, keeping early EOS, invalid BOS and ordinary non-EOS at expected EOS distinct. A matching observed prefix that ends at cap has a null actual ID at the grader's length-mismatch offset. Treat that position as the first unobserved ID and censor the row for actual first-error distributions, including both dedicated cap controls. Preserve an earlier observed wrong ID in a capped rollout. Score full content with terminal native EOS and `stop=eos` as exact. Use both sides of each original pair for paired exactness.

The true-source prefix is correct by construction when independently reconstructed. An offset shift through that copied region measures intervention coverage. Report the actual native decision at the first unrestricted index separately as EOS, ordinary ID, invalid BOS or unobserved. Compare common-final-ID genuine controls separately from duplicated-history shams. Wrong-source rows test occurrence authority and forced divergence. They have no CUDA release counterpart in this tape.

The independent CUDA archive supplies raw before/after carry, shift and token count. The ordinary trace supplies canonical digests of those same fields, the first unrestricted ID, and final stop. Rehash the raw words and compare both boundary digests and the elected original ID on the true-source join. CUDA's cap for an ordinary first ID is a one-step observation limit. The ordinary decoder can continue after that same ID. CUDA hidden words, routes and PKM addresses have no corresponding ordinary trace. Agreement of the scoped fields has its own denominator and is independent of exact EOS success.

Signed, Codex FIT reviewer `fit_release`, 2026-11-28. Reviewed existing artifacts without launching a model.
