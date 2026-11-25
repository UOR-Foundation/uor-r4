# Window origins and paired score diagnosis

The full ending fit selected an identical integer vector for stop and continue in both role banks. Every locator therefore tied on all 128 fresh ending pairs in label-masked readback, regardless of whether ordinary execution reached the third copy. Fresh ordered entry reversed 20 of 128 role pairs and completed none correctly. Canonical permutation correctly flipped 20 of 128, including eight of the same reversals. Both entry arms completed zero of 128 fresh admission pairs at the score level.

## Fitted TRAIN points

The origin reader loaded the hash-pinned signed joint D11 and its tokenizer, matched all 1,024 TRAIN teacher IDs to the frame-order receipt, and reconstructed the existing instruction slice and Cl(0,6) features at each recorded origin. The decoded token coordinates match the fitted words at all eight origins.

| Target | TRAIN row | Source family and kind | Instruction offsets | Physical prompt offsets | Literal token pieces and IDs | Support |
| --- | ---: | --- | --- | --- | --- | ---: |
| DEFER | 31 | card-edit, single-role | 8, 12 | 64, 68 | ` giving` 3431, ` only` 1370 | 512 |
| TAKE | 27 | card-edit, ordinary | 38, 42 | 94, 98 | `.` 16, ` four` 3049 | 512 |
| Home first | 4 | proof-sheet, contrast-positive | 58, 62 | 114, 118 | ` res` 1673, ` Al` 2849 | 256 |
| Job first | 10 | ledger-note, ordinary | 23, 27 | 79, 83 | ` home` 582, `ep` 612 | 256 |
| Home stop / continue | 4 / 6 | proof-sheet, contrast-positive | 88–90 | 144–146 | ` s` 262, `ent` 380, `ence` 1691 | 128 each |
| Job stop / continue | 0 / 2 | proof-sheet, contrast-positive | 88–90 | 144–146 | ` s` 262, `ent` 380, `ence` 1691 | 128 each |

The DEFER point comes from an out-of-scope single-role instruction. TAKE comes from an ending clause. The first-role points represent `residence` in a binding instruction and `home` in a distractor mention (“ledger mentions my home. Keep…”). The fitted points are consistent with lexical proxies for scope or role. Their identities alone do not establish which words caused event-level errors. The ending window contains the common word “sentence” without the numeral. The identity of the stop and continue words and vectors proves a tie wherever the locator supplies at least one candidate for either bank.

## Matched score vectors

Pair labels joined only after CUDA scoring by the masked input IDs. TRAIN used the bank that excluded the whole case wording family. Fresh used the full frozen bank. Equality of token multisets was checked on TRAIN teacher prompt IDs and fresh captured second-turn prompt IDs. All enrolled pairs in each row below pass that same-bag check. These are reader scores over the available tape. They neither bypass an ordinary gate nor establish a physical writer read. Ordinary replay is the source for takeover, original source and period authentication, and exact replies.

| Split and axis | Pairs | Ordered correct / reversed / same choice / tied | Permuted correct / reversed / same choice / tied | Identical vectors across members, ordered / permuted |
| --- | ---: | --- | --- | --- |
| TRAIN negated admission | 128 | 0 / 0 / 128 / 0 | 0 / 0 / 120 / 8 | 104 / 112 |
| TRAIN quoted admission | 128 | 0 / 0 / 128 / 0 | 0 / 0 / 120 / 8 | 88 / 104 |
| TRAIN first role | 256 | 8 / 8 / 208 / 32 | 0 / 0 / 192 / 64 | 208 / 224 |
| Fresh negated admission | 64 | 0 / 0 / 48 / 16 | 0 / 0 / 64 / 0 | 48 / 48 |
| Fresh quoted admission | 64 | 0 / 0 / 56 / 8 | 0 / 0 / 64 / 0 | 44 / 48 |
| Fresh first role | 128 | 0 / 20 / 96 / 12 | 20 / 0 / 92 / 16 | 48 / 64 |

All 20 ordered first-role reversals came from placard. Canonical permutation corrected eight and gave the same choice on both prompts for the other 12. It also corrected eight additional placard pairs and four noticeboard pairs for which ordered gave the same role twice. Neither arm completed a strict role flip in catalogue or rehearsal. In placard pair `held-1-0-placard-4`, the job-first and home-first rows scored `[32,36]` and `[32,28]` in home/job order under ordered. Under permutation the same rows scored `[44,36]` and `[24,36]`.

All three ending locators produced zero correct and reversed flips on TRAIN's 256 pairs. Right edge, left edge and all starts gave identical score vectors across 96, 256 and 240 pairs respectively. Fresh all starts and left edge gave identical score vectors on all 128 pairs, and right edge on 120. The right edge could change distances between opposing prompts while preserving the equality of stop and continue distances within each prompt.

The next discriminating fit would use the opposing matched TRAIN prompt directly in its medoid objective. An occurrence shared by the two prompts should contribute zero separation. Require distinct stop/continue points and strict two-sided switches on whole-family-excluded TRAIN pairs before freezing another held experiment. This keeps serving on a single prompt and tests whether the fit or support can produce discriminative points before testing another location rule.

## Native support before medoid scoring

A [read-only counter](src/bin/ending-support.rs) joined the archived masked width-three projection words to horizon pairs by ID. All 128 pairs have the same window count on both members. The table counts pairs whose members differ at one or more matching window offsets.

| Family | Opposite horizon pairs | Rightmost 8 | Leftmost 8 | All starts |
| --- | ---: | ---: | ---: | ---: |
| Catalogue | 32 | 32 | 0 | 32 |
| Noticeboard | 32 | 0 | 0 | 32 |
| Placard | 32 | 32 | 0 | 32 |
| Rehearsal | 32 | 32 | 0 | 32 |
| **Total** | **128** | **96** | **0** | **128** |

Every differing pair still differed after sorting its windows and after deduplicating them. A minimum over candidate distances is insensitive to order or duplicate multiplicity. The right-edge support therefore exposes a difference for 96 pairs, but receives identical input on all 32 noticeboard pairs. The full support exposes a difference on every pair. The identical fitted stop and continue points explain why these available differences produced no strict selection. Different window sets alone do not establish that a single pair of distinct medoids will separate the two targets.

## Wick receipts

All paths are relative to `/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-window-pair-ending/diagnosis-v1/`. The [origin utility](src/main.rs) and [pair reduction](ranks.jq) read archived evidence. They perform no model training or writer evaluation.

| Evidence | SHA-256 |
| --- | --- |
| `origins.json` | `a497e2073f3c46dad12dcef6ad50883df49d7353373a061c6a404a81d39eae55` |
| `train-ranks-v3.json` | `dcb2c316f50bbe911b326ff1057e1303df75efce1454f353db477915450cc83f` |
| `held-ranks-v2.json` | `03ee7b5690954ea03c696cbccd10e984042a42d75fdb620401a279ffb1b4019c` |
| `ending-support-v2.json` | `9004b5af16a695e4ac1fd928145c7b32c007e5fef5bf5c406062b220bec05d69` |
