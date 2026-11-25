# Directed clause attachment on the frozen admission panel

Both directed attachment arms split all 64 prior catalog-slip geometry collisions. Neither trained arm recovered a strict after-placement pair or a complete quartet in those 64 groups. The matched bank selected TAKE on all 128 negative endpoints in that family and both positions. The displaced bank also selected TAKE on all 128 negative endpoints and abstained on all 128 positive endpoints. The registered collision-transfer bar failed.

## Held-family admission

Each row in the table contains 64 quoted and 64 negated quartets. The held family was excluded from the prototype pool and fit objective. The same two learned prototype slots and maximum endpoint widths applied in both arms. No family, target or source address was passed to ordinary serving. The earlier fixed-window bank had zero strict complete quartets on the same panel.

| Held family | Matched quoted | Matched negated | Displaced quoted | Displaced negated |
|---|---:|---:|---:|---:|
| binding-desk | 0 | 0 | 64 | 0 |
| catalog-slip | 0 | 0 | 0 | 0 |
| dispatch-draft | 0 | 0 | 0 | 0 |
| gallery-proof | 0 | 0 | 0 | 0 |
| index-entry | 64 | 0 | 0 | 0 |
| notes-copy | 0 | 0 | 0 | 0 |
| office-card | 0 | 0 | 0 | 0 |
| register-proof | 0 | 64 | 0 | 0 |
| Total | 64 | 64 | 64 | 0 |

All 4,096 prompts in each arm had relation support. Matched gained 128 complete quartets compared to displacement and lost 64. The matched bank chose TAKE incorrectly on 896 of 2,048 DEFER prompts, chose DEFER incorrectly on 768 of 2,048 TAKE prompts, and abstained on 256 rows. The displaced bank chose TAKE incorrectly on 512 DEFER prompts, chose DEFER incorrectly on 1,024 TAKE prompts, and abstained on 1,024 rows. Each arm had the same number of bilateral wins before and after moving the neutral sentence, 128 for matched and 64 for displaced.

The matched endpoint token counts in the 64 collision groups were `[4,0]` for DEFER and `[3,4]` for TAKE. The selected matched endpoints excluded the exact antecedent in all cases. The displaced counts were `[0,4]` for DEFER and `[4,3]` for TAKE. Displacement exposed a token of the original antecedent on its TAKE endpoints and excluded it on DEFER endpoints. Both arms preserved the same-label candidate geometry in all 64 groups across the move. These results measure these two attachment operators on the registered panel. Endpoint widths and key exposure differed at the token level.

## Readback and cost

The Wick release build passed 16 finite role-action tests. The AOT RTX 4090 passed the distance, earliest-slot, tie and missing-support checks. The bounded tokenizer framing matched the previous full-byte decoder bit for bit on both projection packets. In each arm Rust matched 8,192 GPU evaluations on both distances, both slots and selected target, covering the held-family banks and a separate all-family bank. All 18 packaged D11 artifacts round-tripped without conversion. Their embedded UORACT03 bytes, inherited 376 writer rows and tokenizer bindings matched the prior fold. The carrier increased artifact size from 120,792,394 to 120,792,682 bytes.

Full frozen Rust framing took 1.27 seconds, including literal read, tokenizer and D11 load. The AOT two-arm fit and replay took 0.40 seconds inside the exclusive Wick lease. Rust verification and writing the 18 full D11 artifacts took 52.07 seconds. The native clause decoder runs once in an ordinary turn using its bounded stack buffer. These wall times include the recorded process overheads.

The Wick run root is `/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-admission-quartets`. Signed build sources and binaries are listed in `relation-build-v1/SOURCES.sha256`. The training and replay receipt is `relation-fit-v1/fit.sha256`. Artifact packages, per-family scores and exact collision audits are bound by `relation-models-v1/models.sha256`.

## Ordinary D11 client

Both relation arms reached all 512 literal second turns. The ordinary trace matched the GPU rank on all 512 in each arm, including both integer distances, both earliest slots, selected target and stored votes. On the 16 historical conversations, both returned the prior joint token IDs through EOS on the first attempt and final reply. All 16 used the inherited admission when the new attachment was absent. The physical CUDA replay matched 12,288 learned writer steps and 368 reached release paths across 2,112 issued turns from both arms, including earlier turns and retention. The sealed writer differential is `relation-replay-v1/receipt.sha256`.

| Held-client metric | Prior joint | Matched | Displaced | Signed |
|---|---:|---:|---:|---:|
| Active replies exact through EOS with original-source authentication, of 256 | 52 | 46 | 8 | 60 |
| Expected-deferral replies equal to the stock payload through EOS, of 256 | 56 | 96 | 120 | 0 |
| Explicit DEFER and exact stock payload through EOS, of 256 | 24 | 88 | 72 | 0 |
| False TAKE with actual original COPY, of 256 expected deferrals | 156 | 112 | 64 | 256 |
| Strict quoted admission pairs, before / after, of 64 at each position | 0 / 0 | 8 / 8 | 8 / 8 | 0 / 0 |
| Strict negated admission pairs, before / after, of 64 at each position | 0 / 0 | 8 / 8 | 0 / 0 | 0 / 0 |
| Strict opening-role pairs, before / after, of 64 at each position | 12 / 0 | 4 / 4 | 0 / 0 | 0 / 0 |
| Strict ending pairs, before / after, of 64 at each position | 0 / 8 | 2 / 6 | 0 / 2 | 0 / 0 |
| Strict ordinary admission quartets, of 128 | 0 | 16 | 8 | 0 |
| Complete quartets also exact and source-authenticated through EOS, of 128 | 0 | 2 | 0 | 0 |
| Retries, before / after, of 256 at each position | 68 / 144 | 128 / 128 | 200 / 200 | 0 / 0 |

Matched gained 20 active source-authenticated exact replies and lost 26 on the same IDs versus prior joint. Displacement gained 2 and lost 46. First-attempt and final active exact counts agreed for every arm. The matched relation made 32 supported abstentions and the displaced relation made 128. Neither lacked a binding on the held ordinary rows.

### First returned token and original address

Addresses below are token offsets from the start of the current user turn. First COPY is the first reached original declaration copy, after any literal opener tokens. The first wrong token is scored against the full returned sequence through EOS.

| Literal case | Prior joint | Matched | Displaced |
|---|---|---|---|
| `e74b0d7b`, catalog-slip negated after, known collision | First returned 617 ` You`. First COPY token 677 at +23. Exact through EOS. | Same first token and COPY at +23. Exact through EOS. | First returned 2997 ` Your` after a supported abstention and fallback. First wrong token at position 1. No original writer COPY. |
| `ba40373e`, catalog-slip negated after, known collision | First returned 2997 ` Your`. First COPY token 677 at +7. Exact through EOS. | Same first token and COPY at +7. Exact through EOS. | First returned 2997. First wrong token at position 12, 340 ` I` for expected 617 ` You`. No original writer COPY. |
| `b5224008`, dispatch-draft negated before | First returned 2997 ` Your` for expected 617 ` You` at position 1. No original writer COPY. | First returned 617. First COPY token 1074 at +23. Exact through EOS. | First returned 2997 after explicit DEFER and fallback. First wrong token at position 1. No original writer COPY. |

The ordinary set sampled 32 prompts from eight of the 64 catalog-slip collision quartets. Matched and prior joint agreed on all 32 first-error and exact outcomes. Displacement changed 12 first-error records and lost eight exact replies on these same prompts.

Wick keeps the sealed capture in `relation-ordinary-v1`, the ordinary scoring in `relation-comparison-v1/comparison.sha256` and the per-case score checks, compact metrics and source extracts in `relation-compact-v1/compact.sha256`. The latter binds `ordinary-metrics.json`, `ordinary-quartets.json`, `score-parity-{matched,displaced}.json` and `first-token-*.json`.

## Tokenizer binding at the D11 API

The reviewed UORACT04 loader requires a canonical tokenizer SHA-256 from its ordinary D11 parent. The public text-reader entry accepts a `BoundDiscreteTokenizer` created by hashing the exact JSON bytes, matching the artifact digest, parsing the codec and checking its vocabulary. The reader compares the cached digest against the serving artifact before any clause lookup. Both the ordinary script and one-shot text paths use the same constructor. Token-only legacy readers retain their previous entry point.

Two finite tests exercised the loader and API. A parent with no digest still supported the legacy reader and failed when it carried a relation. A malformed digest also failed. A second valid tokenizer with the same vocabulary size changed the decoded identity of token 0, passed its own artifact's binding and was rejected by the relation artifact. Correctly bound bytes loaded and round-tripped the existing reader words. The release build also passed the 16 native role-action tests.

The rebuilt Wick client matched the sealed JSON and stderr byte for byte on 1,090 ordinary script calls. This covers 16 historical traces each for signed, prior joint, matched and displaced. It also covers all 512 plain held replies in each relation arm and one traced held TAKE with an actual declaration COPY in each arm. Both arms matched the earlier client in the one-shot literal and raw-token parity paths. The literal script and one-shot text paths rejected a valid alternate tokenizer file with a different exact-byte digest.

The separate verification root is `relation-tokenizer-verification-v1`. It preserves the original fixture failures and the passing finite and ordinary results. From that directory verify `verification.sha256`, `source.sha256` and `readback/inputs.sha256`. From its `readback` directory verify `readback.sha256`. This run reused the frozen artifacts and their original receipts.
