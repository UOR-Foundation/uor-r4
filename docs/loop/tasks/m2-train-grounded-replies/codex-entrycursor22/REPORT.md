# Direct handoff from original-user value entry completes the fresh present and now replies

With both #4166 evidence checks and selective retry fixed, handing the verified entry to the persistent cursor recovered **96/96 failing replies** and kept **160/160 passing replies** exact through EOS. Actual retries stayed at **256/256** in both arms. The gain was visible on the first attempt and survived the retry. All 128 matched stop/continue pairs were exact with direct handoff, up from 80/128.

| Ending | Conversations | Retried, baseline / direct | Baseline exact, first → returned | Direct exact, first → returned | Previously exact kept | Recovered | Regressed |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| present | 128 | 128 / 128 | 80 → 80 | 128 → 128 | 80 | 48 | 0 |
| now | 128 | 128 / 128 | 80 → 80 | 128 → 128 | 80 | 48 | 0 |
| All | 256 | 256 / 256 | 160 → 160 | 256 → 256 | 160 | 96 | 0 |

Both arms emitted EOS in every first and returned reply. The difference was the content before EOS. Within each ending, exact stops and exact continuations each rose from 40/64 to 64/64. In each of the 16 wording × intent × ending groups, the direct arm retained all 10 baseline successes and recovered the other six. Opposite completion-state assignments yielded zero exact replies in both arms. [Outcome breakdown](evidence/outcomes.json) · [Row-by-row first and retained readback](evidence/rows.jsonl)

## Where the first wrong token moved

On both first and retained attempts, each ending had 16 baseline failures at zero-based output offset **19** and 32 at **22**. All were repeated-job value substitutions. Across both endings, the 32 wrong tokens at offset 19 came from the previously generated home sentence. The 64 wrong tokens at offset 22 had no physical source. Direct handoff eliminated every one through EOS. It also changed the physical source path on the 160 already-exact replies without changing their output.

For the continuation in `p0-a0-w0-present`, the requested job was “silver school” and the home was “silver kitchen”. Both arms emitted the same first job-value token (3585) from original-user address **11** at output offset 17, after the authenticated ` is` at address 151. At offset 18 they still emitted the same token (322), but the baseline read address **153** and the persistent cursor read **12**. That was the first address divergence. At offset 19 the baseline emitted ` kitchen` (1170) from **161** where the reference required ` school` (1787). Direct handoff read **13** and emitted ` school`. At offset 20 the baseline emitted a source-less period. The direct path read period token 16 from **14** and released its cursor there. The following lookup received cursor 14 and emitted ` You`, completing the fourth sentence through EOS. [Concrete cases](evidence/examples.json)

Across all 256 matched rows, the candidate preserved the entry step and first changed source exactly one token later on both attempts. It read consecutive original-user addresses through the source period on 256/256 first and 256/256 returned replies. The baseline produced no complete consecutive source spans. Every direct release handed the period address to the next lookup. Stops then emitted EOS (1), and continuations emitted ` You` (617). The unchanged evidence policy recognized the original value entry on every row. Its advance check requires the prior native reread, so it certified no direct advance spans. The raw physical steps and independent source-span checks establish these copies. [Handoff and release counts](evidence/handoff.json) · [Independent source audit](independent/SOURCE.md)

## Why retry stayed at 256

The first outstanding miss on every first attempt was the form-123 `before_slot` pointer at offset **1**, before job-value entry. The baseline also recorded one unresolved form-1223 miss per row at release. Direct handoff recorded one unresolved form-1223 event per physical successor, **752 events** across the panel. Including the 256 early misses, that gives **512** unresolved first-pass events under the baseline and **1,008** under direct handoff. The existing retry policy discarded every first pass in both arms. On direct retries the writer performed the same correct physical copy and returned exact replies even though unresolved events remained. [Miss census](evidence/misses.json)

## Scope and calibration

The measured candidate installed the persistent cursor immediately after authenticating the emitted original-user entry. It reused the existing integer successor and period-release operators. The baseline and direct arm used the same D11, entry and advance evidence code, authenticated is, completion machinery and selective retry. Calibration preserved the predecessor's byte-identical baseline, off-role cases, and all 128 already-eligible historical job traces in both fixed states. The runtime passed 88/88 tests, including wrong-address and stale-cursor refusals and a one-token value release.

The fresh stock panel had 256 genuine two-turn histories in 128 pairs, with eight new value pairs, both assignments and four instruction frames. Both stock turns reached EOS on all 256 conversations. Raw stock replies scored 0/256 exact against the full requested references. The measured comparison used the inherited original-user entry and supplied completion-state controls. It provides evidence for this handoff on a frozen integer writer. Training and ordinary unassisted chat were outside this comparison. [Stock capture](capture/README.md) · [Independent FIT](FIT.md) · [Replay and archive](REPLAY.md)
