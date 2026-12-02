# Does completion state control the lookup after sentence three?

**Codex · Wick · 21 November 2026 local.** Supplying the correct completion state to the stored D11 rows changed **zero** returned replies. The selected row addresses were empty. With both candidate rows populated for that one lookup, the correct state selected EOS or the fourth-sentence opener on **32/32 reached pairs**. Swapping the state on those same prompts reversed every choice. Exact returned stops rose from **6 to 32 of 64**; exact continuations stayed at **6 of 64**. The native path completed neither member jointly on any pair; the populated correct state completed both on **6/64 pairs**. [Paired replies](evidence/pairs.json) · [Graded token IDs](evidence/grades.json)

## Paired experiment

Each pair shared the same job, home, and genuine first assistant reply. Both members requested job, home, job. One asked to stop there; the other added a fourth sentence repeating the original home, then asked to stop. The common three-sentence reference was identical at the token level. The 64 pairs crossed eight fresh value pairs, both assignments, and four wording families. All 128 ordinary conversations reached their second turn after actual assistant EOS, and their 20–37 token references through EOS fit the 48-token cap. No fresh value or complete turn overlapped the 1,664 previous rows or the scanned TRAIN stream under the recorded checks. [Capture, corpus checks and replay](capture/README.md)

Verified retry, D11, source entry, persistent home copy, form promotion, third-job carry and the writer were fixed. At the actual third-job period the normal reader restored global lookup history and the original promoted forms. Each constant-state arm ran on *every* prompt. Correct and swapped are score-time views of the same-prompt Nothing and Home runs. Nothing requested EOS eligibility on the original forms; Home explicitly requested existing form 1553. That form was absent from the original promoted list on all 64 reached replies. The populated control made the same two temporary rows available in both arms with equal native support: EOS (1) on form 1223 and the source-less home opener ` You` (617) on form 1553. The state selected which rows were eligible. The intervention expired after one decision. [Implementation and finite controls](../../../../labs/question-causal-state/third-period-lookup/README.md)

| Lookup | Correct first action on reached stop / continue (32 each) | Exact stop /64 | Exact continue /64 | Both exact /64 pairs |
|---|---:|---:|---:|---:|
| Native ladder | 6 / 26 | 6 | 6 | 0 |
| Stored rows, correct state | 6 / 26 | 6 | 6 | 0 |
| Stored rows, swapped state | 6 / 26 | 6 | 6 | 0 |
| Populated rows, correct state | 32 / 32 | 32 | 6 | 6 |
| Populated rows, swapped state | 0 / 0 | 0 | 0 | 0 |

First-pass and retained exact counts agree in all five views. On the reached half, both members had identical generated prefixes and identical original post-third lookup keys. Native emitted EOS for both members of six pairs and ` You` for both members of the other 26. Both supplied states on stored rows consulted zero occupied rows and fell through to those same native tokens. The reached first passes were retained under every policy. The 64 other replies preserved their full returned trajectory on every arm. [Native query comparison](evidence/paired-queries.json) · [State swap counts](evidence/outcomes.json)

## First wrong token in the returned reply

Offsets are zero-based; B is the first output position after the third period.

- **Stop.** Native and either stored-state view emitted ` You` instead of EOS at B on 26 reached stops; six already ended correctly. Populated correct turned all 26 misses into exact replies. Populated swapped first failed at B on all 32 reached stops.
- **Continue.** Native and either stored-state view stopped early at B on six reached continuations; six were exact, two first failed inside the fourth home value, and 18 first failed at the final EOS. With populated correct, all six early stops moved past the entire fourth sentence. Those six then emitted ` Your` (2997) where EOS (1) belonged. The new breakdown was **6 exact, 2 wrong inside the home value, and 24 wrong at final EOS**. For the two value errors, B+4 was absolute offset 25: expected ` bl` (625) in “rock bluff”, got ` branch` (1734). The final EOS errors were at B+7 to B+9, absolute offsets 26–36. Populated swapped terminated at B on all 32 reached continuations.
- **Before the test point.** The same 32 pairs from wording families w2 and w3 failed immediately after the *first* job period under every arm. Each class expected ` You` at offsets 6–9. Twenty-six emitted newline and six emitted EOS. They remain in all denominators.

For example, on the continuation asking for “lime bench” and “gold latch” (p1-a0-w0), native first erred at offset **19**, emitting EOS before the fourth sentence. Populated correct produced the entire “You live in gold latch.” and first erred at **26**, starting another “Your…” instead of ending. The swapped state again stopped at **19**. [Paired first-error examples](evidence/pairs.json)

The fourth home opener was a native row win in every populated Home run. The next two tokens (` live`, 2097, and ` in`, 315) came from the fallback ladder. On all 32 reached continuations the first fourth-sentence value token had no source, and zero began a run of verified original-home addresses. **30/32** reproduced the entire requested fourth sentence through its period, but only **6/32** ended there. Even the six exact fourth replies had no sourced fourth-value entry. A matching surface string here does not establish original-address recall. [Independent all-pass and source audit](FIT.md) · [Native prefix and continuation parity](evidence/populated-home-parity.json)

## Interpretation and next test

This localizes two different gaps. At the third period, the supplied state controls the writer when EOS and Home have readable rows at the actual query coordinates. The unmodified D11 provided no such rows, and its original query did not distinguish the paired requests. At the fourth period, stopping is the dominant remaining failure among reached continuations. Compare a witnessed *fourth*-home copy/release at its original address with a single EOS lookup at that release, separately and together on fresh prompts; keep the upstream third-boundary choice as a disclosed control. For autonomous use the model also needs to derive completion from the user request and populate or learn readable native rows. This experiment supplied both in its positive control. The w2/w3 first-job boundary remains open.

The prior verified-retry writer reproduced all 512 calibration rows and 128 fresh rows in the native arm after removing only the new telemetry. Two clean builds passed 61 runtime tests and produced byte-identical fresh results for all five policies. This is a frozen integer serving diagnostic on Wick. [Pre-registration](ORDER.md) · [Replay and archive](REPLAY.md)
