# [codex] Full-reply target admission on opened TRAIN

The ordinary protocol-2 tokenizer reproduced all 344 saved user prefixes. For every existing reply, the complete serialization preserved the exact user prefix, assigned the response mask to the entire assistant suffix, appended one terminal EOS, and round-tripped the response bytes to the stored original token IDs. The verifier separately checks whether a target can fit the inherited cap of 32 emitted IDs including EOS.

| Cohort | Rows | Complete reference IDs including EOS | Within cap | Rows with an ID absent from the prompt |
|---|---:|---:|---:|---:|
| Existing role and stance references, licensed | 37 | 37 | 37 | 37 |
| Existing role and stance references, qualified | 13 | 13 | 13 | 13 |
| Natural supported extracts | 234 | 234 | 234 | 0 |
| Natural unsupported requests before new proposals | 60 | 0 | 0 | 0 |
| Newly authored supported proposals | 19 | 19 | 19 | 16 |
| Newly authored unsupported proposals | 19 | 19 | 8 | 19 |

The 50 existing role references take 15–32 IDs each and contain 1,041 target positions, including 50 terminal EOS positions. Each has at least one absent alphanumeric ID. These are authored renderings on five already-opened articles. Ten prompts are unchanged examples and 40 are authored variants. The verifier also matched all 49 supplied physical occurrence spans to the original input IDs, including 12 sites that do not license a direct claim.

The 294 natural prompts are from 39 articles. All 234 supported source intervals matched their stored IDs inside the ordinary current-user range. The stored answer bodies are the original interval on 212 rows and one formatting ID followed by the original interval on 22. They take 2–10 IDs through EOS. The 60 unsupported rows have no existing reference suffix. The eight additional rows on the original opening tape were outside this admitted roster.

The proposed references cover one supported and one unsupported prompt on each of 19 of those articles. They are authored replies to existing prompts. All 38 preserve the ordinary prefix and round-trip through a single terminal EOS. Supported proposals take 8–24 IDs. Unsupported proposals take 28–57 IDs, with 11 over the inherited cap. The verifier preserves those 11 complete replies in its private output. Token admission establishes serialization, and separate semantic review and split checks are required before any training release.

## Reproduce on Wick

Run `bash recount.sh` from this directory on Wick with the locked Cargo cache present. The script checks the exact [input bytes](inputs.sha256) and the four [tokenizer source files](tokenizer-source.sha256) from the 4416 ordinary client closure. It builds the host-only verifier, runs two finite tests and writes a new private stage. The [aggregate](aggregate.json) contains counts and no prompt or response text. The per-proposal original IDs and their length-based admission status stay in the private stage. A second fresh stage reproduced the release binary, aggregate and private target file byte for byte. No model, weight update, accelerator or fresh panel was opened. [Receipt](receipt.json)

## Fixed-question passage edits

All 22 constructed controls preserve the exact original question text while changing the ordinary user prefix IDs. Both questions in each pair have the same edited passage. All 22 references keep the exact edited prefix in the full document encoding, receive the complete response mask, end with a single EOS, and round-trip to their original IDs. Every reference contains an ID absent from its edited prompt. The largest prefix is 171 IDs. The largest reply is 37 IDs including EOS.

| Split | Supported | Unsupported | Within 32 emitted IDs |
|---|---:|---:|---:|
| Fit, nine whole articles | 9 with 11–24 IDs | 9 with 17–37 IDs | 17/18 |
| Internal, two whole articles | 2 with 13–15 IDs | 2 with 17–24 IDs | 4/4 |

Run `bash recount-edits.sh` for this separate admission check. It verifies the pinned proposal roster and original-ID baseline, writes a separate Wick stage, and preserves the full above-cap target. The verifier compares wording, article membership, prefixes and reply tokens. Independent semantic review supplies the separate judgments about changed facts and preserved lack of support. [Edit aggregate](edited-aggregate.json) · [Edit receipt](edited-receipt.json)

## Final writer targets

The final paired packet uses one common authored qualified reply for each unsupported question across its two passage versions. The blind inputs for all 44 rows retain the previously verified original or edited protocol-2 prefix and exact current-user bounds. All 44 complete references preserve that prefix, include a single terminal EOS and round-trip to their original IDs. On the 11 supported comparisons the target IDs change after the passage edit. On the 11 unsupported comparisons they agree exactly through EOS.

| Split | Whole articles | Rows | Reply IDs including EOS | Maximum prefix IDs |
|---|---:|---:|---:|---:|
| Fit | 9 | 36 | 11–28 | 172 |
| Internal | 2 | 8 | 8–20 | 106 |

All 44 fit within 32 emitted IDs and contain at least one ID absent from the prompt, including 42 with an absent alphanumeric ID. The 791 target positions include 44 EOS positions. The blind files contain only an opaque identity, literal messages, prefix IDs and digest, and current-user bounds. The separate target files carry the original-ID reply sequences. Run `bash recount-writer.sh` to reproduce the four private packet files from the pinned final reference input. This is a tokenizer and input-identity receipt. [Final aggregate](writer-aggregate.json) · [Final writer receipt](writer-receipt.json)
