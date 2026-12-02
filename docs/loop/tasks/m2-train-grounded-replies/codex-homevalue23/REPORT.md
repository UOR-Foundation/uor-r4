# The original home value closes the remaining returned replies

Codex · M2 grounded reply · #2030 · Wick integer serving

Native value entry treated the text of the home value as sufficient on 72 job-first continuations. It emitted the intended words and period without their original addresses, then emitted another ` You` with EOS due and hit the cap. The equal-token job-address control reproduced that behavior. Entering at the verified current-user home address recovered all 72. Returned replies exact through EOS rose from **504 to 576 of 576**. On the first attempt, **72 still failed before reaching the tested lookup**. The ordinary client scored **0/576**. [Arm counts](evidence/counts.json) · [Capture](capture/README.md)

## Paired Wick comparison

The capture included 288 stop/home pairs across four fresh job/home value pairs, with genuine assistant history. Both members of each terminal pair retain the same original facts, pending instruction, opening order, question and first assistant reply. The requested first two sentences also cross job-first and home-first order. Each original job value begins with the identical lexical token as its paired home value and diverges one token later. The packet preserves all 576 prior layouts with new values and questions. It produced one distinct first-assistant reply sequence. All new treatment modes share the preceding authenticated assistant ` live` read and the following native ` in`. [Design and source witnesses](capture/README.md) · [Matched layouts](evidence/layouts.json)

| Entry after final home in | Exact before retry / 576 | Exact returned / 576 | Returned home entry and contiguous copy to its period / 288 | Exact stops / 288 | Retried |
|---|---:|---:|---:|---:|---:|
| Native lookup | 444 | 504 | 216 | 288 | 72 |
| Original home address | 504 | 576 | 288 | 288 | 72 |
| Same-token original job address | 444 | 504 | 216 | 288 | 72 |

All 216 previously passing continuations had an existing ready home span. Their native paths remained intact. On the remaining 72 returned continuations the writer authenticated the home start and attached it to the existing home span. Every subsequent lookup carried the preceding source address, advanced by one through the original period, and selected EOS on the next output using the existing release path. The wrong arm proposed the original job address on all 288 returned home attempts; each proposal was refused and the native path ran. None of the 288 stops visited the value gate. Both members of a terminal pair were exact on 216 pairs with native or wrong entry and all 288 pairs with home entry. [Cursor census](evidence/cursors.json) · [Pair outcomes](evidence/paired.json)

## First wrong source and first wrong token

On the 72 returned native failures, the **first physical discrepancy** came at the first value token, output offset **20, 21 or 22** (12, 12 and 48 cases). Its token ID matched the expected value and its source was null. The **first literal mismatch** came at offsets **25, 27, 29 or 30** (12, 12, 24 and 24 cases). The writer emitted ` You` (617) for EOS (1). On all 72 the home-address intervention eliminated both discrepancies. The wrong-address arm retained both. No previously exact reply regressed. [Independent source-aware recount](evidence/recount.jq) · [Physical versus literal grades](grade/summary.json)

In case `086b0ce56e9…`, the previous user job was “stone cider press” and the current user home was “stone garden flat.” Native emitted the correct first value token ` stone` (1881) at output **20**, but had no source. Its five value-and-period output steps all had null sources. The positive arm read that token from home address **79**. At offsets **20–24** it read **79 → 80 → 81 → 82 → 83**; the incoming cursors were **null, 79, 80, 81, 82**. Source 83 was the original period. The next lookup carried 83; the existing release row won and emitted EOS at **25**. The foil proposed job address **11**, also token 1881. The verifier refused it, and the first visible error remained ` You` at 25. [Full three-arm trace](evidence/witness.json)

The first and returned scores answer different questions. Home entry repaired **60** first attempts. The other **72** first attempts failed at output **2** with ` I` (340) for ` is` (435), before the value-entry gate. The unchanged selective retry repaired those early failures in the positive arm. Native and foil also retried the same conversations but still lacked original home entry on 12 of the retried replies. [First-attempt and returned counts](evidence/counts.json) · [Common attempt paths](evidence/path-auth.json)

## What this closes

The diagnostic now produces an original-source, EOS-terminated reply for this family in both requested orders, including the matched stop and continuation decisions. It still receives the original declaration starts. The intervention uses the existing span's entry, advance, release and EOS row; its effect is measured for that complete path. No artifact weights changed. A direct next test is to withhold the supplied home start, recover it from the ordinary current-user turn, and compare the recovered address against the supplied-start and same-token job controls. That would test whether the writer can retain this result when the client provides only the conversation for home-source selection. [Writer contract](writer/CONTRACT.md) · [Replay](REPLAY.md)
