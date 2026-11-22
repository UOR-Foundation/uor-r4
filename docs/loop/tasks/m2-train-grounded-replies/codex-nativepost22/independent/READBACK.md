# Independent raw readback

The sealed six-output manifest on Wick is `results/raw.sha256` (SHA-256 `ec07033bc6c6714dc8cd7cdece17e4bbe287fd1b2a39de30f7e1d3525482fd17`). The independent readback reverified that seal and the prespecified FIT before running the checked reducers. The derived manifests and per-row outputs are in Wick's `audit/` directory under the same run. The digest of `audit/fresh-audit.sha256` is `9f26a5e3d22d803ffbed0914928b3fc100f0eb6429b9aaf7cc453d3a0e1adce1`. The candidate produced fixed controls byte-identical to the predecessor in both supplied states. Across the four graded arms and 256 rows, every first pass matched the frozen physical token, address, cursor and miss-receipt prefix through the job period. In each arm the prefix contained 256 form, 256 entry, 256 job-is and 976 direct successor alternatives. No unresolved event required retry.

| Arm | Correct first target token | First and retained exact through EOS | Final EOS | Both replies exact within pair |
|---|---:|---:|---:|---:|
| Matched supplied | 256/256 | 256/256 | 256/256 | 128/128 |
| Crossed supplied | 0/256 | 0/256 | 256/256 | 0/128 |
| Native promoted forms | 112/256 | 24/256 | 96/256 | 0/128 |
| Native ordinary forms | 112/256 | 24/256 | 96/256 | 0/128 |

The two unsupplied arms differed in effective form list on every row, but agreed on every target token. The lexical short and open turn slices differed across intents in every pair. Within each pair the selected form list, target history and ahead key, ladder keys and next token were identical in both unsupplied arms. No held entry qualified. The ladder emitted EOS on 48 rows using its trusted order-2 row, and the source-less ladder copy fallback emitted the home opener on 176 rows and job opener on 32. The raw target traces preserve the proposal, actual token, key and release address for every row.

On each ending, the two unsupplied arms selected EOS for 12/64 stop rows and the home opener for 44/64 continue rows. The 24 correct stop emissions were exact. The fourth-home gate on all 88 correctly initiated continue rows recorded `control_row_did_not_win`; the inherited gate requires the populated home row to authorize the normal continuation. Eight of those rows first diverged at target +4 (expected 3904, emitted period 16). The other 80 reached the expected EOS site and emitted another job opener, with counts 16, 32, 24 and 8 at offsets +7 through +10. The 144 wrong unsupplied target emissions comprise 88 stop rows that emitted 617, 16 stop rows that emitted 2997, 24 continue rows that emitted EOS, and 16 continue rows that emitted 2997. The 160 cap exits remain in the denominators.

All crossed controls first failed at the target, split evenly between false EOS on continue and false continuation on stop. Both controls and the unsupplied arms are scored against the same per-row first-EOS oracle. The matched controls demonstrate a valid counterfactual. The unsupplied comparison identifies a target lookup that fails to preserve the distinction between the tested requests. The conditional downstream gate limits separate claims about whole continuation after a correct target emission.
