# Ordinary value cursor calibration

Codex froze this cursor on 24 November 2026 at 10:15:46 p.m. Eastern. On the 64 archived ordinary long requests, both the first and returned attempts copied all 64 first values from their original token address through the original period. All 64 returned replies reached the cap. The immediate next step belonged to the normal writer in every trace. The original and returned attempts therefore provide a direct test of the cursor handoff and release, with **0/64 complete replies through EOS** in this calibration. [Calibration counts](summary.json) · [Seal](freeze.sha256)

The client passes the absolute current-user content range from dialogue serialization and the tokenizer IDs for `.`, `?` and `!`. The ordinary D11 reader provides the chosen physical entry, its live pointer, the emitted tail and the previous copied address. `ValueCursor` builds a claim over a unique `role, connector, value…` occurrence in a period-delimited segment before that pointer's live current-user anchor. The signatures are integer IDs from the native proposal and emitted prefix. An organic native first-value pointer can acquire the claim directly. A pair-agreement connector makes a pending claim, which acquires only after the native writer proposes the first value at the address that `Entry::Next` resolves from that connector. A connector can also make a pending claim when the native pointer directly resolves it at the unique original address. [Cursor operator](../../../../../../crates/uor-r4-discrete/src/conjunction/ordinary_cursor.rs)

The active state stores the last authenticated address and original period address. Each step checks the carried address, emitted token, current user range, model window and punctuation, then resolves the next address with the existing `Entry::Next`. Equal token IDs at contradictory physical addresses clear the claim. A native proposal for a different token may represent a stall or reversal, in which case the authenticated successor wins. After emitting the original period, the state returns to idle while the ordinary writer retains its native history. The cursor neither selects the requested role nor grants authority to a literal first-value read. This leaves duplicate signatures, differently tokenized links, cross-turn facts and assertions without an atomic period outside the calibrated path. Sentence recognition here uses tokenized punctuation and an exact structural signature. It does not parse quotations or infer linguistic roles. [Native state contract](../../../../../harness/native-space.json)

## Archived ordinary requests

| Observation | Pair-agreement predecessor | Cursor first attempt | Cursor returned attempt |
|---|---:|---:|---:|
| Original first value through period at each exact address | 0/64 returned | 64/64 | 64/64 |
| First wrong token offset | 4 on 48, 5 on 16 returned | 11 on 24, 12 on 32, 14 on 8 | 8 on 24, 9 on 32, 11 on 8 |
| Emitted decode steps | 1,152 first and 3,072 returned | 1,400 | 3,072 |

The predecessor's returned read stalled at `37 → 37` on 48 scripts and reversed at `37 → 38 → 37` on 16. In one example from each group, pair agreement named the original connector at 36, the first value pointer named 37, and typed `Next` followed 38 through 42. At 42 the actual source token was the period. The next output went back to 37 through the native writer with the cursor idle. The first attempts acquired directly at the native pointer to 37, even though their preceding connector was read from the question. The 64 baseline replays matched the archived traced bytes. The 64 untraced cursor runs matched the corresponding traced transcripts after removing trace fields, and a second traced process reproduced each complete trace byte-for-byte. [Predecessor results](../../codex-home-transfer24/REPORT.md) · [Cursor counts](summary.json)

Six finite cursor tests passed as part of 43 reader runtime tests on Wick. They exercise both acquisition paths, a stall and reversal, the original period, regular writer behavior after release, same-token wrong addresses, missing source evidence, duplicate and cross-turn rejection, and a saved-reader round trip that compares complete token, address, route and release traces. The native-space contract check ran one rule with zero findings. The serving run used the same D11 artifact and tokenizer throughout. No weights or numeric state were converted, and no training or GPU qualification ran. [Native space skill](../../../../../../.agents/skills/native-space-cycle/SKILL.md) · [Seal](freeze.sha256)

## Restore the evidence on Wick

The Wick ZFS directory is `/mnt/plexpool/uor-r4-corpus/runs/20261124-codex-rolecursor/cursor`. `calibration-inputs.sha256` binds the calibration executable, the D11 artifact and tokenizer. `calibration/{raw,grade}.sha256` bind all 256 transcript/stderr pairs and the reduced rows and summary. `calibration/worked.json` contains the paired stall and reversal addresses, proposed tokens, applied entries and release events. The script inputs and references come from the predecessor's `ordinary/panel/long`, verified with its `long.sha256`. The earlier physical source addresses come from the predecessor's `ordinary/traces/long.addresses.json` and were used in scoring after capture. [Calibration seal](freeze.sha256)

```bash
cd /mnt/plexpool/uor-r4-corpus/runs/20261124-codex-rolecursor/cursor
sha256sum -c --strict freeze.sha256 calibration-inputs.sha256
cd calibration
sha256sum -c --strict raw.sha256 grade.sha256
```
